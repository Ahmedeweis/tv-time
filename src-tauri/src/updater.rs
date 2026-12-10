// App updates from GitHub Releases.
// The Android workflow publishes `tv-time.apk` to a release tagged `vX.Y.Z`;
// here we compare that tag with the running version and open the download.
use crate::prelude::*;

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/Ahmedeweis/tv-time/releases/latest";

#[derive(Serialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    /// Direct APK link on Android, release page elsewhere.
    pub download_url: String,
    pub notes: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

/// "v1.10.2" -> [1, 10, 2] so versions compare numerically, not as text.
fn parse_version(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+'])
        .take(3)
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

#[tauri::command]
pub async fn check_for_update(app: tauri::AppHandle) -> Result<UpdateInfo, String> {
    let current = app.package_info().version.to_string();

    let release: Release = reqwest::Client::new()
        .get(LATEST_RELEASE_API)
        // GitHub's API rejects requests without a User-Agent.
        .header("User-Agent", "tv-time-app")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Could not reach GitHub: {e}"))?
        .error_for_status()
        .map_err(|e| match e.status().map(|s| s.as_u16()) {
            Some(404) => "No release published yet".to_string(),
            _ => format!("GitHub error: {e}"),
        })?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let latest = release.tag_name.trim_start_matches(['v', 'V']).to_string();
    let has_update = parse_version(&latest) > parse_version(&current);

    let download_url = if cfg!(target_os = "android") {
        release
            .assets
            .iter()
            .find(|a| a.name.ends_with(".apk"))
            .map(|a| a.browser_download_url.clone())
            .unwrap_or(release.html_url.clone())
    } else {
        release.html_url.clone()
    };

    Ok(UpdateInfo {
        current_version: current,
        latest_version: latest,
        has_update,
        download_url,
        notes: release.body.unwrap_or_default(),
    })
}

/// Hands the APK link to the browser, which downloads it and offers to install.
#[tauri::command]
pub async fn open_update_download(app: tauri::AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/Ahmedeweis/tv-time/") {
        return Err("Unexpected download link".into());
    }
    #[allow(deprecated)]
    app.shell().open(url, None).map_err(|e| e.to_string())
}
