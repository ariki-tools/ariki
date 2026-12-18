//! Bound checker runtime and captured output.
use super::{Failure, Provider};
use std::io::Read;
use std::process::Child;
use std::time::{Duration, Instant};

pub(crate) fn wait(child: &mut Child, limit: Duration) -> Result<i32, Failure> {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(status)) => return status.code().ok_or("terminated"),
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => return stop(child, "wait_failed"),
        }
    }
    stop(child, "timeout")
}

fn stop(child: &mut Child, error: Failure) -> Result<i32, Failure> {
    // SAFETY: the child leads its own process group and has not been reaped.
    unsafe {
        libc::kill(-(child.id() as i32), libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(error)
}

pub(super) fn read_output(
    child: &mut Child,
    provider: Provider,
) -> std::sync::mpsc::Receiver<std::io::Result<Vec<u8>>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let pipe: Box<dyn Read + Send> = match provider {
        Provider::External => Box::new(child.stdout.take().unwrap()),
        Provider::Gitleaks => Box::new(child.stderr.take().unwrap()),
    };
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let result = pipe.take(4097).read_to_end(&mut buf).map(|_| buf);
        let _ = tx.send(result);
    });
    rx
}
