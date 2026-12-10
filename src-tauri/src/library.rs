#[allow(unused_imports)]
use crate::prelude::*;

// --- Favorites Commands --- //
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FavoriteItem {
    pub media_id: i64,
    pub title: String,
    pub poster_path: Option<String>,
    pub media_type: String,
    pub release_date: Option<String>,
    pub added_at: String,
}
#[tauri::command]
pub async fn toggle_favorite(
    media_id: i64,
    _media_type: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let conn = state.db.lock().await;
    // Check if already favorited
    let exists = conn
        .query_row(
            "SELECT 1 FROM user_favorites WHERE media_id = ?1",
            params![media_id],
            |_| Ok(()),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if exists.is_some() {
        // Remove from favorites
        conn.execute(
            "DELETE FROM user_favorites WHERE media_id = ?1",
            params![media_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(false) // Not favorited anymore
    } else {
        // Add to favorites
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT OR IGNORE INTO user_favorites (media_id, added_at) VALUES (?1, ?2)",
            params![media_id, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(true) // Now favorited
    }
}
#[tauri::command]
pub async fn is_favorite(media_id: i64, state: State<'_, AppState>) -> Result<bool, String> {
    let conn = state.db.lock().await;
    let exists = conn
        .query_row(
            "SELECT 1 FROM user_favorites WHERE media_id = ?1",
            params![media_id],
            |_| Ok(()),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    Ok(exists.is_some())
}
#[tauri::command]
pub async fn get_favorites(state: State<'_, AppState>) -> Result<Vec<FavoriteItem>, String> {
    let conn = state.db.lock().await;
    let mut stmt = conn
        .prepare(
            "SELECT mc.media_id, mc.title, mc.poster_path, mc.media_type, mc.release_date, uf.added_at
             FROM media_cache mc
             INNER JOIN user_favorites uf ON mc.media_id = uf.media_id
             ORDER BY uf.added_at DESC"
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(FavoriteItem {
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
// --- Downloads Commands --- //
#[tauri::command]
pub async fn toggle_downloaded(media_id: i64, state: State<'_, AppState>) -> Result<bool, String> {
    {
        let conn = state.db.lock().await;
        let removed = conn
            .execute(
                "DELETE FROM user_downloads WHERE media_id = ?1",
                params![media_id],
            )
            .map_err(|e| e.to_string())?;
        if removed > 0 {
            return Ok(false);
        }
    }
    // A movie marked from search may not be cached yet; the downloaded row needs its poster
    ensure_media_cached(media_id, "movie", &state).await?;
    let now = chrono::Utc::now().to_rfc3339();
    let conn = state.db.lock().await;
    conn.execute(
        "INSERT INTO user_downloads (media_id, added_at) VALUES (?1, ?2)",
        params![media_id, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(true)
}
#[tauri::command]
pub async fn get_downloaded_movies(state: State<'_, AppState>) -> Result<Vec<MediaCache>, String> {
    let conn = state.db.lock().await;
    let mut stmt = conn
        .prepare(
            "SELECT mc.media_id, mc.title, mc.poster_path, mc.media_type, mc.release_date, mc.synopsis_cached_json_data
             FROM media_cache mc
             INNER JOIN user_downloads ud ON mc.media_id = ud.media_id
             ORDER BY ud.added_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(MediaCache {
                media_id: row.get(0)?,
                title: row.get(1)?,
                poster_path: row.get(2)?,
                media_type: row.get(3)?,
                release_date: row.get(4)?,
                synopsis_cached_json_data: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<MediaCache>>>()
        .map_err(|e| e.to_string())
}

// Tauri command: Poster paths for selected movies (from the cache, else from TMDB)
#[tauri::command]
pub async fn get_movie_posters(
    media_ids: Vec<i64>,
    state: State<'_, AppState>,
) -> Result<std::collections::HashMap<i64, Option<String>>, String> {
    let mut out = std::collections::HashMap::new();
    let mut missing = Vec::new();
    {
        let conn = state.db.lock().await;
        for id in &media_ids {
            let cached: Option<Option<String>> = conn
                .query_row(
                    "SELECT poster_path FROM media_cache WHERE media_id = ?1 AND media_type = 'movie'",
                    params![id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            match cached {
                Some(Some(path)) => {
                    out.insert(*id, Some(path));
                }
                _ => missing.push(*id),
            }
        }
    }
    for id in missing {
        let poster = fetch_media_details_from_tmdb(id, "movie")
            .await
            .ok()
            .and_then(|json| json.get("poster_path").and_then(|p| p.as_str()).map(|s| s.to_string()));
        out.insert(id, poster);
    }
    Ok(out)
}
