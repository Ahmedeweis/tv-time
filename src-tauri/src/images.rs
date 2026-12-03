#[allow(unused_imports)]
use crate::prelude::*;

// --- Local TMDB image cache (served via the `tmdbimg` protocol) --- //
// Request path looks like `/w185/abc123.jpg`. The image is read from
// database/images/w185/abc123.jpg, or downloaded from TMDB and saved there first.
pub fn is_safe_image_segment(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
}
pub fn image_response(status: u16, content_type: &str, body: Vec<u8>) -> tauri::http::Response<Vec<u8>> {
    tauri::http::Response::builder()
        .status(status)
        .header("Content-Type", content_type)
        .header("Access-Control-Allow-Origin", "*")
        .body(body)
        .unwrap()
}
pub async fn serve_tmdb_image(path: String) -> tauri::http::Response<Vec<u8>> {
    let mut parts = path.trim_start_matches('/').splitn(2, '/');
    let (size, file) = match (parts.next(), parts.next()) {
        (Some(size), Some(file)) if is_safe_image_segment(size) && is_safe_image_segment(file) => (size, file),
        _ => return image_response(400, "text/plain", b"bad image path".to_vec()),
    };
    let content_type = match file.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        _ => "image/jpeg",
    };
    // Phones: never download the huge sizes; a 780px backdrop is plenty for a phone screen
    #[cfg(mobile)]
    let size = match size {
        "original" | "w1280" => "w780",
        other => other,
    };
    let images_root = get_app_data_dir().join("images");
    // Keep cached posters out of the phone's Gallery (harmless on desktop)
    let nomedia = images_root.join(".nomedia");
    if !nomedia.exists() {
        let _ = std::fs::create_dir_all(&images_root);
        let _ = std::fs::write(&nomedia, b"");
    }
    let dir = images_root.join(size);
    let local_path = dir.join(file);
    if let Ok(bytes) = tokio::fs::read(&local_path).await {
        return image_response(200, content_type, bytes);
    }
    let url = format!("https://image.tmdb.org/t/p/{}/{}", size, file);
    let bytes = match reqwest::get(&url).await {
        Ok(resp) if resp.status().is_success() => match resp.bytes().await {
            Ok(b) => b.to_vec(),
            Err(_) => return image_response(502, "text/plain", b"download failed".to_vec()),
        },
        Ok(resp) => return image_response(resp.status().as_u16(), "text/plain", b"not found".to_vec()),
        Err(_) => return image_response(503, "text/plain", b"offline".to_vec()),
    };
    // Write to a temp file then rename, so a half-written image is never served
    if tokio::fs::create_dir_all(&dir).await.is_ok() {
        let tmp_path = dir.join(format!("{}.tmp", file));
        if tokio::fs::write(&tmp_path, &bytes).await.is_ok() {
            let _ = tokio::fs::rename(&tmp_path, &local_path).await;
        }
    }
    image_response(200, content_type, bytes)
}
