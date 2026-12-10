#[allow(unused_imports)]
use crate::prelude::*;

// Native file dialogs (desktop only; on mobile these features report "cancelled" for now)
#[cfg(desktop)]
fn dialog_save(filter: &str, ext: &str, name: &str) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter, &[ext])
        .add_filter("All Files", &["*"])
        .set_file_name(name)
        .save_file()
}
#[cfg(desktop)]
fn dialog_open(filter: &str, ext: &str) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new().add_filter(filter, &[ext]).pick_file()
}
#[cfg(desktop)]
fn dialog_folder() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new().pick_folder()
}
#[cfg(mobile)]
fn dialog_folder() -> Option<std::path::PathBuf> {
    None
}
#[cfg(mobile)]
fn dialog_save(_filter: &str, _ext: &str, _name: &str) -> Option<std::path::PathBuf> {
    None
}
#[cfg(mobile)]
fn dialog_open(_filter: &str, _ext: &str) -> Option<std::path::PathBuf> {
    None
}

// Tauri command: Reset the entire database
#[tauri::command]
pub async fn reset_database(state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().await;
    // Delete all data from tables (in reverse order of dependencies)
    conn.execute("DELETE FROM list_items", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM user_lists", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM user_favorites", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM user_downloads", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM favorite_people", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM watched_episodes", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM episodes", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM seasons", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM user_watchlist", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM media_cache", [])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM tmdb_auth", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

// Tauri command: Export database backup
#[tauri::command]
pub async fn export_database(state: State<'_, AppState>) -> Result<String, String> {
    let now = chrono::Local::now();
    let date_suffix = now.format("%Y-%m-%d").to_string();
    let default_name = format!("tv_time_backup_{}.db", date_suffix);

    let file_path = dialog_save("TV Time Backup (SQLite Database)", "db", &default_name);

    if let Some(path) = file_path {
        let conn = state.db.lock().await;
        let path_str = path.to_string_lossy();

        if path.exists() {
            let _ = std::fs::remove_file(&path);
        }

        conn.execute(
            &format!("VACUUM INTO '{}'", path_str.replace("'", "''")),
            [],
        )
        .map_err(|e| format!("Failed to export database: {}", e))?;

        let metadata = format!(
            "TV Time Backup exported on {}\nContents: watchlist, favorites, and user lists data.",
            now.format("%Y-%m-%d %H:%M:%S").to_string()
        );
        let meta_path = path.with_extension("txt");
        let _ = std::fs::write(&meta_path, metadata);

        Ok("Database exported successfully".to_string())
    } else {
        Err("Export cancelled by user".to_string())
    }
}

// Tauri command: Ask where to save, then write a text file
#[tauri::command]
pub async fn save_text_file(default_name: String, contents: String) -> Result<(), String> {
    let path = dialog_save("Text file", "txt", &default_name)
        .ok_or_else(|| "Save cancelled by user".to_string())?;
    std::fs::write(&path, contents).map_err(|e| e.to_string())
}

// Tauri command: Ask where to save, then write a PNG image sent as base64
#[tauri::command]
pub async fn save_image_file(default_name: String, data_base64: String) -> Result<(), String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data_base64)
        .map_err(|e| e.to_string())?;
    let path = dialog_save("PNG image", "png", &default_name)
        .ok_or_else(|| "Save cancelled by user".to_string())?;
    std::fs::write(&path, bytes).map_err(|e| e.to_string())
}

// A poster at full size, from the local image cache (downloaded from TMDB the first time)
async fn poster_bytes(poster_path: &str) -> Result<Vec<u8>, String> {
    let response = serve_tmdb_image(format!("/original{}", poster_path)).await;
    if response.status().as_u16() != 200 {
        return Err(format!("Couldn't get the poster ({})", response.status()));
    }
    Ok(response.body().clone())
}

// Characters Windows does not allow in file names
fn safe_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches('.').trim();
    if trimmed.is_empty() { "poster".to_string() } else { trimmed.to_string() }
}

#[derive(Debug, Deserialize)]
pub struct PosterFile {
    pub poster_path: String,
    pub name: String,
}

// Tauri command: Save one movie poster, asking where
#[tauri::command]
pub async fn save_poster(poster_path: String, name: String) -> Result<(), String> {
    let bytes = poster_bytes(&poster_path).await?;
    let path = dialog_save("JPEG image", "jpg", &format!("{}.jpg", safe_file_name(&name)))
        .ok_or_else(|| "Save cancelled by user".to_string())?;
    std::fs::write(&path, bytes).map_err(|e| e.to_string())
}

// Tauri command: Save every poster as its own file in a folder the user picks.
// Returns how many were saved.
#[tauri::command]
pub async fn save_posters_to_folder(posters: Vec<PosterFile>) -> Result<usize, String> {
    let folder = dialog_folder().ok_or_else(|| "Save cancelled by user".to_string())?;
    let mut saved = 0;
    for p in posters {
        let bytes = match poster_bytes(&p.poster_path).await {
            Ok(b) => b,
            Err(e) => {
                eprintln!("poster skipped {}: {}", p.name, e);
                continue;
            }
        };
        // Never overwrite: "Name (2).jpg", "Name (3).jpg"...
        let base = safe_file_name(&p.name);
        let mut path = folder.join(format!("{}.jpg", base));
        let mut n = 2;
        while path.exists() {
            path = folder.join(format!("{} ({}).jpg", base, n));
            n += 1;
        }
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        saved += 1;
    }
    Ok(saved)
}

// Tauri command: Import database backup
#[tauri::command]
pub async fn import_database(state: State<'_, AppState>) -> Result<String, String> {
    let file_path = dialog_open("SQLite Database", "db");

    if let Some(path) = file_path {
        if !path.exists() {
            return Err("Selected file does not exist".to_string());
        }

        let mut conn = state.db.lock().await;

        // Open an in-memory database connection to release the lock on the physical file
        let mem_conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let old_conn = std::mem::replace(&mut *conn, mem_conn);
        drop(old_conn); // Closes connection and releases file lock!

        // Get the database path
        let db_path = get_app_data_dir().join("tv-time-clone.db");

        // Copy the backup file to the database location
        std::fs::copy(&path, &db_path)
            .map_err(|e| format!("Failed to restore database file: {}", e))?;

        // Reopen the connection to the database file
        let new_conn =
            Connection::open(&db_path).map_err(|e| format!("Failed to reopen database: {}", e))?;
        // Older backups may be missing newer tables (e.g. user_downloads)
        init_db(&new_conn).map_err(|e| format!("Failed to upgrade database: {}", e))?;

        // Replace the in-memory connection with the restored database connection
        *conn = new_conn;

        Ok("Database imported successfully".to_string())
    } else {
        Err("Import cancelled by user".to_string())
    }
}
