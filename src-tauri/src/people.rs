#[allow(unused_imports)]
use crate::prelude::*;

// --- Favorite actors list --- //
// Name and photo are stored with the id, so the list shows without a connection.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FavoritePerson {
    /// TMDB person id (named `id` so the actor page can open it directly)
    pub id: i64,
    pub name: String,
    pub profile_path: Option<String>,
    pub added_at: String,
    /// When the user last marked this actor's titles as reviewed
    pub reviewed_at: Option<String>,
    /// The actor's titles ("movie-123", "tv-456") that existed at that moment
    pub reviewed_keys: Vec<String>,
}

#[tauri::command]
pub async fn get_favorite_people(state: State<'_, AppState>) -> Result<Vec<FavoritePerson>, String> {
    let conn = state.db.lock().await;
    let mut stmt = conn
        .prepare(
            "SELECT person_id, name, profile_path, added_at, reviewed_at, reviewed_keys
             FROM favorite_people
             ORDER BY added_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            let keys: Option<String> = row.get(5)?;
            Ok(FavoritePerson {
                id: row.get(0)?,
                name: row.get(1)?,
                profile_path: row.get(2)?,
                added_at: row.get(3)?,
                reviewed_at: row.get(4)?,
                reviewed_keys: keys
                    .and_then(|k| serde_json::from_str(&k).ok())
                    .unwrap_or_default(),
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_favorite_person(
    person_id: i64,
    name: String,
    profile_path: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().await;
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT OR IGNORE INTO favorite_people (person_id, name, profile_path, added_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![person_id, name, profile_path, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn remove_favorite_person(person_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().await;
    conn.execute(
        "DELETE FROM favorite_people WHERE person_id = ?1",
        params![person_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// "I went through this actor's titles up to now". Adds the actor to the list if needed.
#[tauri::command]
pub async fn mark_person_reviewed(
    person_id: i64,
    name: String,
    profile_path: Option<String>,
    keys: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().await;
    let now = chrono::Utc::now().to_rfc3339();
    let keys_json = serde_json::to_string(&keys).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO favorite_people (person_id, name, profile_path, added_at, reviewed_at, reviewed_keys)
         VALUES (?1, ?2, ?3, ?4, ?4, ?5)
         ON CONFLICT(person_id) DO UPDATE SET
            reviewed_at = excluded.reviewed_at,
            reviewed_keys = excluded.reviewed_keys",
        params![person_id, name, profile_path, now, keys_json],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn clear_person_review(person_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().await;
    conn.execute(
        "UPDATE favorite_people SET reviewed_at = NULL, reviewed_keys = NULL WHERE person_id = ?1",
        params![person_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
