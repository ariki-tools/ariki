//! All process-wide changes live in disposable subprocesses.
#![cfg(any(target_os = "linux", target_os = "macos"))]
use ariki::resources::{
    Queue,
    policy::Policy,
    runner::{self, Error},
};
use rusqlite::Connection;
use std::{
    fs,
    io::Write,
    os::unix::{
        fs::PermissionsExt,
        process::{CommandExt, ExitStatusExt},
    },
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(10);

fn fixture(root: &Path, args: &[&str]) -> Command {
    let mut cmd = base_fixture(root, args);
    // SAFETY: isolate all terminal operations from the developer session.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    cmd
}

fn base_fixture(root: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.arg0("resource-fixture")
        .args(["--exact", "fixture_entry", "--nocapture"])
        .current_dir(root)
        .env_clear()
        .envs([
            ("PATH", "/usr/bin:/bin"),
            ("HOME", root.to_str().unwrap()),
            ("INPUT", &serde_json::to_string(args).unwrap()),
            ("VALUE", "synthetic-marker"),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    cmd
}

#[test]
fn fixture_entry() {
    if std::env::args().next().as_deref() != Some("resource-fixture") {
        return;
    }
    if std::env::var_os("NESTED_PARENT").is_some() {
        let status = Command::new(std::env::current_exe().unwrap())
            .arg0("resource-fixture")
            .args(["--exact", "fixture_entry", "--nocapture"])
            .env_remove("NESTED_PARENT")
            .status()
            .unwrap();
        std::process::exit(status.code().unwrap());
    }
    let args: Vec<String> = serde_json::from_str(&std::env::var("INPUT").unwrap()).unwrap();
    let mut queue = Queue::open(
        Connection::open("queue.db").unwrap(),
        Duration::from_secs(1),
    )
    .unwrap();
    let policy = || {
        let table = fs::read_to_string("policy")
            .unwrap_or_else(|_| "max_concurrent=1\nmin_idle_percent=0\nmax_wait_seconds=5".into());
        Policy::read(toml::from_str(&table).map_err(|_| "invalid")?)
    };
    let record = |event| {
        if matches!(
            event,
            runner::Observation::Admission(ariki::resources::feedback::Event::Reserved)
        ) && Path::new("cancel-on-reservation").exists()
        {
            // SAFETY: interrupt only this synthetic wrapper, before its grant.
            unsafe { libc::raise(libc::SIGTERM) };
        }
        let mut log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("events")
            .unwrap();
        writeln!(log, "{}", serde_json::to_string(&event).unwrap()).unwrap();
    };
    let result = runner::run(
        &mut queue,
        args.into_iter().map(Into::into).collect(),
        policy,
        record,
    );
    // SAFETY: descriptor zero is inherited from the disposable fixture.
    if unsafe { libc::isatty(0) } == 1 {
        assert_eq!(unsafe { libc::tcgetpgrp(0) }, unsafe { libc::getpgrp() });
    }
    let code = match result {
        Ok(status) => status
            .code()
            .unwrap_or_else(|| 128 + status.signal().unwrap()),
        Err(Error::Cancelled { signal }) => 128 + signal,
        Err(Error::Missing) => 127,
        Err(Error::CannotExecute) => 126,
        Err(Error::Expired) => 124,
        Err(_) => 125,
    };
    std::process::exit(code)
}

fn wait_until(mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + LIMIT;
    while !ready() {
        assert!(Instant::now() < deadline, "fixture timeout");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn finish(mut child: Child, code: i32) {
    wait_until(|| child.try_wait().unwrap().is_some());
    let result = child.wait_with_output().unwrap();
    assert_eq!(
        result.status.code(),
        Some(code),
        "{:?}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn signal(child: &mut Child, number: i32) {
    assert!(child.try_wait().unwrap().is_none());
    // SAFETY: only signal this test's own unreaped wrapper.
    assert_eq!(unsafe { libc::kill(child.id() as i32, number) }, 0);
}

fn count(dir: &Path) -> i64 {
    Connection::open(dir.join("queue.db"))
        .unwrap()
        .query_row("SELECT count(*) FROM tickets", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn literal_argv_streams_and_exit_are_preserved_without_logging_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut child = fixture(
        root,
        &[
            "sh",
            "-c",
            r#"read -r line; printf '%s|%s|%s' "$line" "$VALUE" "$1"; printf 'err' >&2; exit 23"#,
            "fixture",
            "$(touch surprise); *",
        ],
    )
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();
    child.stdin.take().unwrap().write_all(b"data\n").unwrap();
    wait_until(|| child.try_wait().unwrap().is_some());
    let result = child.wait_with_output().unwrap();
    assert_eq!(result.status.code(), Some(23));
    assert!(
        result
            .stdout
            .ends_with(b"data|synthetic-marker|$(touch surprise); *")
    );
    assert_eq!(result.stderr, b"err");
    assert!(!root.join("surprise").exists());
    assert_eq!(count(root), 0);
    for path in ["events", "queue.db"] {
        let data = fs::read(root.join(path)).unwrap();
        let text = String::from_utf8_lossy(&data);
        assert!(!text.contains("synthetic-marker") && !text.contains("surprise"));
    }
    let events = fs::read_to_string(root.join("events")).unwrap();
    assert_eq!(
        events.lines().last(),
        Some(r#"{"status":"exited","code":23}"#)
    );
}

#[test]
fn missing_program_and_unrecognized_format_never_start_a_shell() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let plain = root.join("plain");
    fs::write(&plain, "touch unintended").unwrap();
    fs::set_permissions(&plain, fs::Permissions::from_mode(0o700)).unwrap();
    for (name, code) in [("./plain", 126), ("./absent", 127)] {
        finish(fixture(root, &[name]).spawn().unwrap(), code);
        assert_eq!(count(root), 0);
    }
    assert!(!root.join("unintended").exists());
}

fn holder(root: &Path) -> Child {
    let child = fixture(root, &["sh", "-c", "touch active; exec sleep 8"])
        .spawn()
        .unwrap();
    wait_until(|| root.join("active").exists());
    child
}

#[test]
fn cancelling_a_waiter_or_terminating_a_running_job_releases_once() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut first = holder(root);
    let mut second = fixture(root, &["touch", "unexpected"]).spawn().unwrap();
    wait_until(|| count(root) == 2);
    signal(&mut second, libc::SIGINT);
    finish(second, 130);
    assert_eq!(count(root), 1);
    signal(&mut first, libc::SIGTERM);
    finish(first, 143);
    assert_eq!(count(root), 0);
    assert!(!root.join("unexpected").exists());
    assert!(
        fs::read_to_string(root.join("events"))
            .unwrap()
            .contains(r#"{"status":"signaled","signal":15}"#)
    );
}

#[test]
fn suspended_waiter_never_launches_after_its_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut first = holder(root);
    fs::write(
        root.join("policy"),
        "max_concurrent=1\nmin_idle_percent=0\nmax_wait_seconds=1",
    )
    .unwrap();
    let mut second = fixture(root, &["touch", "unexpected"]).spawn().unwrap();
    wait_until(|| count(root) == 2);
    signal(&mut second, libc::SIGSTOP);
    std::thread::sleep(Duration::from_millis(1100));
    signal(&mut first, libc::SIGTERM);
    finish(first, 143);
    finish(fixture(root, &["touch", "next"]).spawn().unwrap(), 0);
    signal(&mut second, libc::SIGCONT);
    finish(second, 124);
    assert!(root.join("next").exists());
    assert!(!root.join("unexpected").exists());
    assert_eq!(count(root), 0);
}

#[test]
fn parser_requires_a_known_resource_separator_and_program() {
    let dir = tempfile::tempdir().unwrap();
    for args in [
        "run --resource tests",
        "run --resource tests true",
        "run --resource other -- true",
        "run -- true",
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_ariki"))
            .env_clear()
            .envs([("HOME", dir.path())])
            .current_dir(dir.path())
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{args}");
    }
}

#[test]
fn foreground_terminal_is_returned_after_stop_resume_and_input() {
    terminal_fixture(TerminalCase::Interactive);
}

#[test]
fn piped_terminal_reader_does_not_suspend_its_wrapper() {
    terminal_fixture(TerminalCase::Pager);
}

#[test]
fn upstream_terminal_reader_keeps_foreground_ownership() {
    terminal_fixture(TerminalCase::Producer);
}

#[test]
fn nested_wrapper_leaves_foreground_with_its_parent() {
    terminal_fixture(TerminalCase::Nested);
}

enum TerminalCase {
    Interactive,
    Pager,
    Producer,
    Nested,
}

fn terminal_fixture(case: TerminalCase) {
    let upstream = matches!(case, TerminalCase::Producer);
    let piped = matches!(case, TerminalCase::Pager);
    let nested = matches!(case, TerminalCase::Nested);
    use std::os::fd::FromRawFd;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let (mut master, mut slave) = (-1, -1);
    // SAFETY: openpty initializes both descriptors. Only the fixture gets
    // the slave as its controlling terminal after creating its own session.
    let result = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(result, 0);
    // The parent alone owns the master. Do not inherit either original descriptor.
    for fd in [master, slave] {
        assert_eq!(
            unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) },
            0
        );
    }
    // This test writes to the master without reading it. Pending echo can
    // block the session leader on exit while macOS drains the terminal.
    let mut mode = unsafe { std::mem::zeroed() };
    assert_eq!(unsafe { libc::tcgetattr(slave, &mut mode) }, 0);
    mode.c_lflag &= !libc::ECHO;
    assert_eq!(unsafe { libc::tcsetattr(slave, libc::TCSANOW, &mode) }, 0);
    let mut input = unsafe { fs::File::from_raw_fd(master) };
    let tty = unsafe { fs::File::from_raw_fd(slave) };
    let script = if upstream {
        "read -r response </dev/tty"
    } else if piped || nested {
        "read -r response"
    } else {
        "test -t 0 || exit 1; kill -STOP $$; read -r response; test \"$response\" = hello || exit 2; exit 29"
    };
    let mut cmd = fixture(root, &["sh", "-c", script]);
    if nested {
        cmd.env("NESTED_PARENT", "yes");
    }
    if piped {
        cmd.stdout(Stdio::piped());
    }
    if upstream {
        cmd.stdin(Stdio::piped()).stdout(tty);
    } else {
        cmd.stdin(tty);
    }
    let control = if upstream { 1 } else { 0 };
    // SAFETY: the selected descriptor is the test's new PTY. ioctl is confined to the child.
    unsafe {
        cmd.pre_exec(move || {
            if libc::ioctl(control, libc::TIOCSCTTY as _, 0) != 0
                || libc::tcsetpgrp(control, libc::getpgrp()) != 0
            {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().unwrap();
    if upstream {
        // macOS waits for the PTY master to drain output at session exit.
        use std::io::Read;
        drop(cmd);
        let reader = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = input.read_to_end(&mut bytes);
            bytes.len()
        });
        finish(child, 128 + libc::SIGKILL);
        reader.join().unwrap();
        assert_eq!(count(root), 0);
        return;
    }
    if piped || nested {
        finish(child, 128 + libc::SIGKILL);
        assert_eq!(count(root), 0);
        return;
    }
    wait_for_stop(&child);
    signal(&mut child, libc::SIGCONT);
    input.write_all(b"hello\n").unwrap();
    finish(child, 29);
    assert_eq!(count(root), 0);
}

fn wait_for_stop(child: &Child) {
    let pid = child.id() as i32;
    let mut raw = 0;
    wait_until(|| {
        // SAFETY: observe only our own unreaped process.
        let result = unsafe { libc::waitpid(pid, &mut raw, libc::WUNTRACED | libc::WNOHANG) };
        assert!(result >= 0);
        result == pid
    });
    assert!(libc::WIFSTOPPED(raw));
}

#[test]
fn cancellation_after_admission_preserves_the_signal_and_denies_the_grant() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("cancel-on-reservation"), []).unwrap();
    finish(
        fixture(root, &["touch", "unexpected"]).spawn().unwrap(),
        143,
    );
    assert_eq!(count(root), 0);
    assert!(!root.join("unexpected").exists());
}

#[test]
fn a_new_limit_can_admit_a_waiter_without_restarting_the_first_job() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut first = holder(root);
    let second = fixture(root, &["touch", "second"]).spawn().unwrap();
    wait_until(|| count(root) == 2);
    fs::write(
        root.join("next-policy"),
        "max_concurrent=2\nmin_idle_percent=0\nmax_wait_seconds=780",
    )
    .unwrap();
    fs::rename(root.join("next-policy"), root.join("policy")).unwrap();
    finish(second, 0);
    assert!(root.join("second").exists());
    assert_eq!(count(root), 1);
    signal(&mut first, libc::SIGTERM);
    finish(first, 143);
    assert_eq!(count(root), 0);
}

#[test]
fn cancellation_after_leader_exit_retains_capacity() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut wrapper = fixture(
        root,
        &["sh", "-c", "sleep 3 </dev/null >/dev/null 2>&1 & exit 0"],
    )
    .spawn()
    .unwrap();
    wait_until(|| {
        fs::read_to_string(root.join("events")).is_ok_and(|s| s.contains("waiting_for_workers"))
    });
    signal(&mut wrapper, libc::SIGTERM);
    finish(wrapper, 143);
    assert_eq!(count(root), 1);
}

#[test]
fn failed_cleanup_preserves_a_completed_test_result() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let child = fixture(
        root,
        &[
            "sh",
            "-c",
            "touch started; while test ! -e finish; do sleep 0.05; done; exit 23",
        ],
    )
    .spawn()
    .unwrap();
    wait_until(|| root.join("started").exists());
    let db = Connection::open(root.join("queue.db")).unwrap();
    db.execute_batch("CREATE TRIGGER reject_cleanup BEFORE DELETE ON tickets BEGIN SELECT RAISE(ABORT, 'fixture'); END;").unwrap();
    fs::write(root.join("finish"), []).unwrap();
    finish(child, 23);
    assert_eq!(count(root), 1);
}

#[test]
fn waiter_survives_transient_write_contention() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut first = holder(root);
    let second = fixture(root, &["touch", "admitted"]).spawn().unwrap();
    wait_until(|| count(root) == 2);
    let db = Connection::open(root.join("queue.db")).unwrap();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    std::thread::sleep(Duration::from_millis(1800));
    db.execute_batch("COMMIT").unwrap();
    signal(&mut first, libc::SIGTERM);
    finish(first, 143);
    finish(second, 0);
    assert!(root.join("admitted").exists());
    assert_eq!(count(root), 0);
}

#[test]
fn ignored_hangup_survives_launch() {
    let dir = tempfile::tempdir().unwrap();
    let mut cmd = fixture(dir.path(), &["sh", "-c", "kill -HUP $$; exit 17"]);
    // SAFETY: change the disposable fixture's disposition only.
    unsafe {
        cmd.pre_exec(|| {
            libc::signal(libc::SIGHUP, libc::SIG_IGN);
            Ok(())
        });
    }
    finish(cmd.spawn().unwrap(), 17);
}

#[test]
fn suspend_in_a_pipeline_pauses_the_job_until_resume() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut wrapper = base_fixture(
        root,
        &[
            "sh",
            "-c",
            "touch ready; i=0; while test ! -e resume; do i=$((i+1)); test $i -lt 150 || exit 1; sleep 0.05; done; touch continued",
        ],
    )
    .process_group(0).stdout(Stdio::piped())
    .spawn()
    .unwrap();
    wait_until(|| root.join("ready").exists());
    signal(&mut wrapper, libc::SIGTSTP);
    wait_for_stop(&wrapper);
    fs::write(root.join("resume"), []).unwrap();
    std::thread::sleep(Duration::from_millis(250));
    let early = root.join("continued").exists();
    signal(&mut wrapper, libc::SIGCONT);
    finish(wrapper, 0);
    assert!(!early);
    assert!(root.join("continued").exists());
    assert_eq!(count(root), 0);
}

#[test]
fn orphaned_wrapper_does_not_turn_ctrl_z_into_an_unconditional_stop() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut child = fixture(root, &["sh", "-c", "touch ready; sleep 0.6; exit 21"])
        .spawn()
        .unwrap();
    wait_until(|| root.join("ready").exists());
    signal(&mut child, libc::SIGTSTP);
    let mut raw = 0;
    std::thread::sleep(Duration::from_millis(250));
    // SAFETY: inspect this isolated test process only.
    let stopped =
        unsafe { libc::waitpid(child.id() as i32, &mut raw, libc::WUNTRACED | libc::WNOHANG) } > 0
            && libc::WIFSTOPPED(raw);
    if stopped {
        signal(&mut child, libc::SIGCONT);
    }
    finish(child, 21);
    assert!(!stopped);
}

#[test]
fn draining_wrapper_can_pause_and_cancel_without_signalling_workers() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut wrapper = base_fixture(
        root,
        &["sh", "-c", "sleep 3 </dev/null >/dev/null 2>&1 & exit 0"],
    )
    .process_group(0)
    .spawn()
    .unwrap();
    wait_until(|| {
        fs::read_to_string(root.join("events")).is_ok_and(|s| s.contains("waiting_for_workers"))
    });
    signal(&mut wrapper, libc::SIGTSTP);
    wait_for_stop(&wrapper);
    assert_eq!(count(root), 1);
    signal(&mut wrapper, libc::SIGCONT);
    signal(&mut wrapper, libc::SIGTERM);
    finish(wrapper, 143);
    assert_eq!(count(root), 1);
}

#[test]
fn handled_termination_is_not_replayed_when_the_leader_later_exits() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let script = "trap 'touch handled' TERM; touch ready; while test ! -e handled; do sleep 0.05; done; sleep 0.3; sleep 3 </dev/null >/dev/null 2>&1 & exit 0";
    let mut wrapper = fixture(root, &["sh", "-c", script]).spawn().unwrap();
    wait_until(|| root.join("ready").exists());
    signal(&mut wrapper, libc::SIGTERM);
    wait_until(|| root.join("handled").exists());
    wait_until(|| {
        wrapper.try_wait().unwrap().is_some()
            || fs::read_to_string(root.join("events"))
                .is_ok_and(|s| s.contains("waiting_for_workers"))
    });
    assert!(
        wrapper.try_wait().unwrap().is_none(),
        "previously handled signal cancelled draining"
    );
    signal(&mut wrapper, libc::SIGTERM);
    finish(wrapper, 143);
}

#[test]
fn terminated_leader_does_not_trap_wrapper_with_a_surviving_worker() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let script = "(trap '' TERM; touch ready; exec sleep 4) </dev/null >/dev/null 2>&1 & wait";
    let mut wrapper = fixture(root, &["sh", "-c", script]).spawn().unwrap();
    wait_until(|| root.join("ready").exists());
    signal(&mut wrapper, libc::SIGTERM);
    finish(wrapper, 143);
    assert_eq!(count(root), 1, "the worker still owns its slot");
}
