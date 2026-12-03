#[allow(unused_imports)]
use crate::prelude::*;

// --- Local user profile (name + avatar + cover) --- //
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserProfile {
    pub name: String,
    pub avatar_data_url: Option<String>,
    pub cover_data_url: Option<String>,
}
pub fn user_profile_path() -> std::path::PathBuf {
    get_app_data_dir().join("user-profile.json")
}
pub fn default_user_profile() -> UserProfile {
    UserProfile {
        name: String::new(),
        avatar_data_url: None,
        cover_data_url: None,
    }
}
#[tauri::command]
pub fn get_user_profile() -> Result<UserProfile, String> {
    let path = user_profile_path();
    if !path.exists() {
        return Ok(default_user_profile());
    }
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn save_user_profile(profile: UserProfile) -> Result<UserProfile, String> {
    let path = user_profile_path();
    let json = serde_json::to_string_pretty(&profile).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(profile)
}
