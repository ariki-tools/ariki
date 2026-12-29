//! Serialize admissions before connecting. A busy pilot drops the new sample.
use ariki::adapters::Agent;
use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    os::unix::{
        fs::{FileTypeExt, MetadataExt},
        net::UnixStream,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn private(meta: &fs::Metadata, owner: u32) -> bool {
    meta.is_dir() && meta.uid() == owner && meta.mode() & 0o777 == 0o700
}

fn endpoint(path: &Path, owner: u32) -> Option<Agent> {
    let parent = path.parent()?;
    if parent.parent()? != Path::new("/tmp")
        || !parent.file_name()?.to_str()?.starts_with("ariki-pilot-")
    {
        return None;
    }
    if !private(&parent.symlink_metadata().ok()?, owner) {
        return None;
    }
    let socket = path.symlink_metadata().ok()?;
    if socket.uid() != owner || !socket.file_type().is_socket() {
        return None;
    }
    Agent::parse(path.file_name()?.to_str()?)
}

fn measure(exe: &Path, agent: Agent) -> io::Result<u8> {
    let end = Instant::now() + Duration::from_millis(150);
    let mut child = Command::new(exe)
        .arg(agent.name())
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::inherit())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(match status.code() {
                Some(code @ 40..=60) => code as u8,
                _ => 62,
            });
        }
        if Instant::now() >= end {
            let _ = child.kill();
            child.wait()?;
            return Ok(61);
        }
        thread::sleep(Duration::from_millis(1));
    }
}

// A suspended collector can fill its backlog before socket timeouts apply.
// The connector thread can live only as long as this one-shot sender.
fn connect(path: PathBuf) -> io::Result<UnixStream> {
    let (tx, rx) = std::sync::mpsc::channel();
    thread::Builder::new().spawn(move || {
        let _ = tx.send(UnixStream::connect(path));
    })?;
    rx.recv_timeout(Duration::from_millis(25))
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
}

pub fn sample() -> io::Result<()> {
    let Some(path) = env::var_os("ARIKI_PILOT").map(PathBuf::from) else {
        return Ok(());
    };
    let exe = env::current_exe()?;
    let file = File::open(&exe)?;
    let owner = file.metadata()?.uid();
    let Some(agent) = endpoint(&path, owner) else {
        return Ok(());
    };
    if file.try_lock().is_err() {
        return Ok(());
    }
    let mut channel = connect(path)?;
    channel.set_read_timeout(Some(Duration::from_millis(25)))?;
    channel.set_write_timeout(Some(Duration::from_millis(25)))?;
    let mut grant = [0];
    channel.read_exact(&mut grant)?;
    if grant == *b"+" {
        channel.write_all(&[measure(&exe, agent).unwrap_or(62)])?;
    }
    Ok(())
}
