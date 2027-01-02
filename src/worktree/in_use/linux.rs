//! Linux tells the current directory of every process in `/proc`.

use super::Process;
use std::fs::{self, DirEntry};
use std::io;
use std::path::Path;

// The kernel may truncate a name inside a UTF-8 character. A label is never
// required to establish that a process uses the checkout.
fn name(dir: &Path) -> String {
    fs::read_to_string(dir.join("comm"))
        .ok()
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty() && !text.contains(char::is_control))
        .unwrap_or_else(|| "process".into())
}

fn process(entry: DirEntry) -> Option<Process> {
    let dir = entry.path();
    Some(Process {
        pid: entry.file_name().to_str()?.parse().ok()?,
        cwd: fs::read_link(dir.join("cwd")).ok()?,
        name: name(&dir),
    })
}

fn listing(root: &Path) -> io::Result<Vec<Process>> {
    let mut all = Vec::new();
    for entry in fs::read_dir(root)? {
        if let Some(process) = process(entry?) {
            all.push(process);
        }
    }
    Ok(all)
}

pub(super) fn running() -> Option<Vec<Process>> {
    listing(Path::new("/proc")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unavailable_directory_is_not_an_empty_listing() {
        let root = tempfile::tempdir().unwrap();
        assert!(listing(root.path()).unwrap().is_empty());
        assert!(listing(&root.path().join("missing")).is_err());
    }

    #[test]
    fn an_unusable_name_keeps_the_known_working_directory() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("42");
        fs::create_dir(&dir).unwrap();
        std::os::unix::fs::symlink("/project/src", dir.join("cwd")).unwrap();
        let check = |label: &str| {
            let all = listing(root.path()).unwrap();
            assert_eq!(all.len(), 1);
            assert_eq!(all[0].pid, 42);
            assert_eq!(all[0].cwd, Path::new("/project/src"));
            assert_eq!(all[0].name, label);
        };
        check("process");
        for bytes in [
            b"truncated\xc3\n".as_slice(),
            b"a\nb\n",
            b"x\x1b[31m\n",
            b"\n",
        ] {
            fs::write(dir.join("comm"), bytes).unwrap();
            check("process");
        }
        fs::write(dir.join("comm"), "éditeur\n").unwrap();
        check("éditeur");
    }
}
