// Keep the Git used to create the fixture when isolating scanner discovery.
// The system Git on older macOS runners may lack --no-lazy-fetch.
pub fn link(bin: &std::path::Path) {
    let git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|p| p.join("git"))
        .find(|p| p.is_file())
        .unwrap();
    std::os::unix::fs::symlink(std::path::absolute(git).unwrap(), bin.join("git")).unwrap();
}
