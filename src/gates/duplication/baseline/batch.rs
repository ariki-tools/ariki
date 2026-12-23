//! Stream each object on demand with one bounded Git process.
use super::objects;
use std::io::{self, BufReader, Write};
use std::path::Path;
use std::process::Stdio;

pub(super) fn materialize(root: &Path, tree: &Path, records: &str) -> io::Result<()> {
    let mut child = crate::util::command(
        &["git", "--no-lazy-fetch", "cat-file", "--batch"],
        Some(root),
        true,
    )
    .stderr(Stdio::null())
    .spawn()?;
    let input = child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let reader = BufReader::new(child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?);
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || copy_tree(tree, records, input, reader));
        let status = crate::util::wait(&mut child, std::time::Duration::from_secs(120));
        writer
            .join()
            .map_err(|_| io::Error::other("baseline worker stopped"))??;
        if status != Some(0) {
            return Err(io::Error::other("git cat-file failed or timed out"));
        }
        Ok::<_, io::Error>(())
    })
}

fn copy_tree(
    tree: &Path,
    records: &str,
    mut input: impl Write,
    mut reader: impl std::io::BufRead,
) -> io::Result<()> {
    for record in records.split_terminator('\0') {
        let Some((oid, path)) = objects::entry(record)? else {
            continue;
        };
        writeln!(input, "{oid}")?;
        objects::blob(&mut reader, oid, &tree.join(path))?;
    }
    Ok(())
}
