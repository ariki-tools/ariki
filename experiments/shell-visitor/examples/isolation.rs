//! Offline cancellation probe. Only the built-in synthetic workload can run.
use ariki::{config::Config, guard::Decision};
use shell_visitor_experiment::shadow;
use std::{
    env,
    io::{Read, Write},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn exercise() {
    let mut cfg = Config::default();
    cfg.guard.extra_deny = vec!["^inspect$".into()];
    let line = format!("inspect{}", ";x".repeat(256));
    let observed = shadow(&line, &cfg);
    assert!(observed.unresolved);
    assert_eq!(observed.verdict.decision, Decision::Deny);
    let broken = format!("echo '{}", "é".repeat(2045));
    assert!(shadow(&broken, &cfg).unresolved);
}

fn worker(repeat: bool) {
    exercise();
    std::io::stdout().write_all(b"ready\n").unwrap();
    std::io::stdout().flush().unwrap();
    if repeat {
        let end = Instant::now() + Duration::from_secs(5);
        while Instant::now() < end {
            exercise();
        }
    }
}

fn spawn(mode: &str) -> Child {
    Command::new(env::current_exe().unwrap())
        .arg(mode)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

fn ready(child: &mut Child) -> bool {
    let mut pipe = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let mut marker = [0u8; 6];
        let ok = pipe.read_exact(&mut marker).is_ok() && &marker == b"ready\n";
        let _ = tx.send(ok);
    });
    rx.recv_timeout(Duration::from_secs(5)).unwrap_or(false)
}

fn terminate(child: &mut Child) -> bool {
    let requested = child.kill().is_ok();
    let status = child.wait().unwrap();
    if status.success() {
        return false;
    }
    assert!(requested);
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(status.signal(), Some(9));
    }
    true
}

fn supervise(mode: &str, timeout: Duration) -> bool {
    let mut child = spawn(mode);
    if !ready(&mut child) {
        let _ = child.kill();
        let status = child.wait().unwrap();
        panic!("worker did not confirm its first observation ({status})");
    }
    let end = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success());
            return false;
        }
        if Instant::now() >= end {
            return terminate(&mut child);
        }
        thread::sleep(Duration::from_millis(1));
    }
}

fn main() {
    match env::args().nth(1).as_deref() {
        Some("once") => worker(false),
        Some("repeat") => worker(true),
        None => {
            assert!(!supervise("once", Duration::from_secs(2)));
            assert!(supervise("repeat", Duration::from_millis(500)));
            assert!(!supervise("once", Duration::from_secs(2)));
            println!("completed, cancelled and reaped, completed");
        }
        _ => std::process::exit(2),
    }
}
