#[allow(unused_imports)]
use crate::prelude::*;

// --- Lists Commands --- //
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserList {
    pub list_id: i64,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub item_count: i64,
    /// Genre this list is about, used to suggest titles from the library
    #[serde(default)]
    pub genre: Option<String>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ListItem {
    pub media_id: i64,
    pub title: String,
    pub poster_path: Option<String>,
    pub media_type: String,
    pub release_date: Option<String>,
    pub added_at: String,
}
#[tauri::command]
pub async fn create_list(name: String, state: State<'_, AppState>) -> Result<UserList, String> {
    let conn = state.db.lock().await;
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO user_lists (name, created_at, updated_at) VALUES (?1, ?2, ?3)",
        params![name, now, now],
    )
    .map_err(|e| e.to_string())?;
    let list_id = conn.last_insert_rowid();
    Ok(UserList {
        list_id,
        name,
        created_at: now.clone(),
        updated_at: now,
        item_count: 0,
        genre: None,
    })
}
#[tauri::command]
pub async fn rename_list(list_id: i64, name: String, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().await;
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE user_lists SET name = ?1, updated_at = ?2 WHERE list_id = ?3",
        params![name, now, list_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
pub async fn delete_list(list_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().await;
    conn.execute(
        "DELETE FROM list_items WHERE list_id = ?1",
        params![list_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM user_lists WHERE list_id = ?1",
        params![list_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
pub async fn get_lists(state: State<'_, AppState>) -> Result<Vec<UserList>, String> {
    let conn = state.db.lock().await;
    let mut stmt = conn
        .prepare(
            "SELECT ul.list_id, ul.name, ul.created_at, ul.updated_at,
                    (SELECT COUNT(*) FROM list_items li WHERE li.list_id = ul.list_id) as item_count,
                    ul.genre
             FROM user_lists ul
             ORDER BY ul.updated_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(UserList {
                list_id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
                item_count: row.get(4)?,
                genre: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| e.to_string())?);
    }
    Ok(result)
}
// Make sure media_cache has this title, fetching it from TMDB if needed
pub async fn ensure_media_cached(
    media_id: i64,
    media_type: &str,
    state: &State<'_, AppState>,
) -> Result<(), String> {
    // Check if media is cached (with lock held briefly)
    let is_cached = {
        let conn = state.db.lock().await;
        conn.query_row(
            "SELECT 1 FROM media_cache WHERE media_id = ?1",
            params![media_id],
            |_| Ok(()),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .is_some()
    };
    if !is_cached {
        // Fetch and cache media (without lock)
        let media_json = fetch_media_details_from_tmdb(media_id, media_type).await?;
        let conn = state.db.lock().await;
        let title = match media_type {
            "movie" => media_json.get("title").and_then(|t| t.as_str()),
            "tv" => media_json.get("name").and_then(|t| t.as_str()),
            _ => None,
        }
        .unwrap_or("")
        .to_string();
        let poster_path = media_json
            .get("poster_path")
            .and_then(|p| p.as_str())
            .map(|s| s.to_string());
        let release_date = match media_type {
            "movie" => media_json.get("release_date"),
            "tv" => media_json.get("first_air_date"),
            _ => None,
        }
        .and_then(|r| r.as_str())
        .map(|s| s.to_string());
        let synopsis_json = serde_json::to_string(&media_json).unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO media_cache (media_id, title, poster_path, media_type, release_date, synopsis_cached_json_data)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![media_id, title, poster_path, media_type, release_date, synopsis_json],
        ).map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[tauri::command]
pub async fn add_to_list(
    list_id: i64,
    media_id: i64,
    media_type: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    ensure_media_cached(media_id, &media_type, &state).await?;
    let now = chrono::Utc::now().to_rfc3339();
    let conn = state.db.lock().await;
    conn.execute(
        "INSERT OR IGNORE INTO list_items (list_id, media_id, added_at) VALUES (?1, ?2, ?3)",
        params![list_id, media_id, now],
    )
    .map_err(|e| e.to_string())?;
    // Update list updated_at
    conn.execute(
        "UPDATE user_lists SET updated_at = ?1 WHERE list_id = ?2",
        params![now, list_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
pub async fn remove_from_list(
    list_id: i64,
    media_id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().await;
    conn.execute(
        "DELETE FROM list_items WHERE list_id = ?1 AND media_id = ?2",
        params![list_id, media_id],
    )
    .map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE user_lists SET updated_at = ?1 WHERE list_id = ?2",
        params![now, list_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
pub async fn get_list_items(list_id: i64, state: State<'_, AppState>) -> Result<Vec<ListItem>, String> {
    let conn = state.db.lock().await;
    let mut stmt = conn
        .prepare(
            "SELECT mc.media_id, mc.title, mc.poster_path, mc.media_type, mc.release_date, li.added_at
             FROM media_cache mc
             INNER JOIN list_items li ON mc.media_id = li.media_id
             WHERE li.list_id = ?1
             ORDER BY (mc.release_date IS NULL OR mc.release_date = ''), mc.release_date DESC, li.added_at DESC"
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![list_id], |row| {
            Ok(ListItem {
                media_id: row.get(0)?,
                title: row.get(1)?,
                poster_path: row.get(2)?,
                media_type: row.get(3)?,
                release_date: row.get(4)?,
                added_at: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|e| e.to_string())?);
    }
    Ok(result)
}
