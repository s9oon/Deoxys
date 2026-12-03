//! The session token, saved as a plain file so you stay signed in between launches.
//! Lives at %APPDATA%\Deoxys\session on Windows, ~/.config/Deoxys/session on Linux.

use std::fs;
use std::path::PathBuf;

fn path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("Deoxys").join("session"))
}

/// The saved token, or None if there isn't one
pub fn load() -> Option<String> {
    let token = fs::read_to_string(path()?).ok()?;
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_string())
}

pub fn save(token: &str) {
    let Some(path) = path() else { return };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Err(e) = fs::write(&path, token) {
        eprintln!("could not save session: {e}");
    }
}

pub fn clear() {
    if let Some(path) = path() {
        let _ = fs::remove_file(path);
    }
}
