use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub struct SavedProfile {
    pub user: String,
    pub remember: bool,
}

pub fn profile_path() -> Option<std::path::PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "my-telnet-client")?;
    Some(dirs.config_dir().join("profile.json"))
}

pub fn load_profile() -> SavedProfile {
    profile_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn store_profile(p: &SavedProfile) {
    if let Some(path) = profile_path() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, serde_json::to_string_pretty(p).unwrap());
    }
}
