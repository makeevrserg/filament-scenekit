use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const EXECUTE_BITS: u32 = 0o111;

pub(crate) fn ensure_executable(path: &Path) -> std::io::Result<()> {
    let mode = std::fs::metadata(path)?.permissions().mode();
    if mode & EXECUTE_BITS == EXECUTE_BITS {
        return Ok(());
    }
    let permissions = std::fs::Permissions::from_mode(mode | EXECUTE_BITS);
    std::fs::set_permissions(path, permissions)
}
