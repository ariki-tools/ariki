use super::*;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn stop_after_exit_never_strands_a_worker() {
    let dir = tempfile::tempdir().unwrap();
    let mut leader = Command::new("/bin/sh")
        .args(["-c", "(sleep 0.15; touch completed) & exit 0"])
        .current_dir(dir.path())
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // SAFETY: inspect only this fixture's exited leader, keeping the PID pinned.
    let rc = unsafe {
        let mut info = std::mem::zeroed();
        libc::waitid(
            libc::P_PID,
            leader.id() as _,
            &mut info,
            libc::WEXITED | libc::WNOWAIT,
        )
    };
    assert_eq!(rc, 0);
    let mut child = Child {
        pid: leader.id() as i32,
        grouped: true,
        status: None,
        requests: Requests::default(),
        error: std::io::pipe().unwrap().0,
    };
    child.deliver(libc::SIGSTOP);
    let end = Instant::now() + Duration::from_secs(3);
    let marker = dir.path().join("completed");
    while Instant::now() < end && !marker.exists() {
        std::thread::sleep(Duration::from_millis(20));
    }
    let completed = marker.exists();
    child.forward(libc::SIGCONT);
    child.deliver(libc::SIGTERM);
    child.deliver(0);
    assert!(leader.wait().unwrap().success());
    assert!(completed);
    assert!(child.requests.pause);
    assert_eq!(child.requests.cancel, libc::SIGTERM);
}
