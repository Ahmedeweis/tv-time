#[allow(unused_imports)]
use crate::prelude::*;

// --- TMDB Account Commands --- //
#[derive(Debug, Serialize, Deserialize)]
pub struct TmdbRequestTokenResponse {
    pub success: bool,
    pub expires_at: String,
    pub request_token: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct TmdbSessionResponse {
    pub success: bool,
    pub session_id: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct TmdbGravatar {
    pub hash: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct TmdbAvatar {
    pub avatar_path: Option<String>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct TmdbAccountAvatar {
    pub gravatar: TmdbGravatar,
    pub tmdb: TmdbAvatar,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct TmdbAccountResponse {
    pub avatar: TmdbAccountAvatar,
    pub id: i64,
    pub iso_639_1: Option<String>,
    pub iso_3166_1: Option<String>,
    pub name: Option<String>,
    pub include_adult: bool,
    pub username: String,
}
// Get TMDB request token
#[tauri::command]
pub async fn get_tmdb_request_token() -> Result<String, String> {
    let client = reqwest::Client::new();
    let url = format!(
        "{}/authentication/token/new?api_key={}",
        TMDB_BASE_URL, TMDB_API_KEY
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: TmdbRequestTokenResponse = response.json().await.map_err(|e| e.to_string())?;
    if !json.success {
        return Err("Failed to get request token".to_string());
    }
    Ok(json.request_token)
}
// Open TMDB auth URL in browser
#[tauri::command]
pub async fn open_tmdb_auth_url(app: tauri::AppHandle, request_token: String) -> Result<(), String> {
    let auth_url = format!("https://www.themoviedb.org/authenticate/{}", request_token);
    app.shell()
        .open(&auth_url, None)
        .map_err(|e| e.to_string())?;
    Ok(())
}
// Exchange request token for session ID
#[tauri::command]
pub async fn create_tmdb_session(
    request_token: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let client = reqwest::Client::new();
    let url = format!(
        "{}/authentication/session/new?api_key={}",
        TMDB_BASE_URL, TMDB_API_KEY
    );
    let response = client
        .post(&url)
        .json(&serde_json::json!({ "request_token": request_token }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let json: TmdbSessionResponse = response.json().await.map_err(|e| e.to_string())?;
    if !json.success {
        return Err("Failed to create session".to_string());
    }
    let session_id = json.session_id;
    // Get account ID
    let account = get_tmdb_account(&session_id).await?;
    // Save session and account ID to DB
    let conn = state.db.lock().await;
    conn.execute(
        "INSERT OR REPLACE INTO tmdb_auth (id, session_id, account_id) VALUES (1, ?1, ?2)",
        params![session_id, account.id],
    )
    .map_err(|e| e.to_string())?;
    Ok(session_id)
}
// Helper to get TMDB account details
pub async fn get_tmdb_account(session_id: &str) -> Result<TmdbAccountResponse, String> {
    let client = reqwest::Client::new();
    let url = format!(
        "{}/account?api_key={}&session_id={}",
        TMDB_BASE_URL, TMDB_API_KEY, session_id
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let account: TmdbAccountResponse = response.json().await.map_err(|e| e.to_string())?;
    Ok(account)
}
// Background task to check for new seasons
pub async fn check_for_new_seasons(db: Arc<Mutex<Connection>>) {
    // Check if we've done a check in the last 24 hours
    let should_check = {
        let conn = db.lock().await;
        let last_check: Option<String> = conn
            .query_row(
                "SELECT last_updated FROM media_cache WHERE media_type = 'tv' LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| {
                eprintln!("Error checking last update time: {}", e);
                e
            })
            .unwrap();
        if let Some(last_check_str) = last_check {
            if let Ok(last_check) = chrono::DateTime::parse_from_rfc3339(&last_check_str) {
                let now = chrono::Utc::now();
                let duration = now.signed_duration_since(last_check.with_timezone(&chrono::Utc));
                duration.num_hours() >= 24
            } else {
                true // Invalid date format, check anyway
            }
        } else {
            true // No previous check, check now
        }
    };
    if !should_check {
        println!("Skipping season check - last check was less than 24 hours ago.");
        return;
    }
    println!("Checking for new seasons...");
    let tv_shows = {
        let conn = db.lock().await;
        let mut stmt = conn
            .prepare("SELECT media_id, title, number_of_seasons FROM media_cache WHERE media_type = 'tv'")
            .map_err(|e| {
                eprintln!("Error preparing statement: {}", e);
                e
            })
            .unwrap();
        let shows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                ))
            })
            .map_err(|e| {
                eprintln!("Error querying shows: {}", e);
                e
            })
            .unwrap();
        let mut result = Vec::new();
        for show in shows {
            if let Ok(show) = show {
                result.push(show);
            }
        }
        result
    };
    for (media_id, title, current_seasons) in tv_shows {
        println!("Checking show: {} (ID: {})", title, media_id);
        // Fetch latest data from TMDB
        let client = reqwest::Client::new();
        let url = format!("{}/tv/{}?api_key={}", TMDB_BASE_URL, media_id, TMDB_API_KEY);
        match client.get(&url).send().await {
            Ok(response) => {
                match response.json::<serde_json::Value>().await {
                    Ok(json) => {
                        if let Some(new_seasons) =
                            json.get("number_of_seasons").and_then(|s| s.as_i64())
                        {
                            let has_new_season = match current_seasons {
                                Some(current) => new_seasons > current,
                                None => true,
                            };
                            if has_new_season {
                                println!(
                                    "NEW SEASON DETECTED for {}: {} seasons (was {:?})",
                                    title, new_seasons, current_seasons
                                );
                                // Update media_cache
                                let now = chrono::Utc::now().to_rfc3339();
                                {
                                    let conn = db.lock().await;
                                    conn.execute(
                                        "UPDATE media_cache SET number_of_seasons = ?1, last_updated = ?2 WHERE media_id = ?3",
                                        params![new_seasons, now, media_id],
                                    ).ok();
                                }
                                // Fetch and cache seasons data
                                if let Some(seasons_array) =
                                    json.get("seasons").and_then(|s| s.as_array())
                                {
                                    let conn = db.lock().await;
                                    for season in seasons_array {
                                        if let Some(season_number) =
                                            season.get("season_number").and_then(|s| s.as_i64())
                                        {
                                            if season_number > 0 {
                                                // Skip special seasons (season 0)
                                                let season_name = season
                                                    .get("name")
                                                    .and_then(|s| s.as_str())
                                                    .unwrap_or("")
                                                    .to_string();
                                                let episode_count = season
                                                    .get("episode_count")
                                                    .and_then(|e| e.as_i64())
                                                    .unwrap_or(0);
                                                let air_date = season
                                                    .get("air_date")
                                                    .and_then(|d| d.as_str())
                                                    .map(|s| s.to_string());
                                                let overview = season
                                                    .get("overview")
                                                    .and_then(|o| o.as_str())
                                                    .map(|s| s.to_string());
                                                let poster_path = season
                                                    .get("poster_path")
                                                    .and_then(|p| p.as_str())
                                                    .map(|s| s.to_string());
                                                conn.execute(
                                                    "INSERT OR REPLACE INTO seasons (media_id, season_number, season_name, episode_count, air_date, overview, poster_path) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                                                    params![media_id, season_number, season_name, episode_count, air_date, overview, poster_path],
                                                ).ok();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Error parsing JSON for show {}: {}", title, e);
                    }
                }
            }
            Err(e) => {
                eprintln!("Error fetching data for show {}: {}", title, e);
            }
        }
        // Rate limiting: sleep for 250ms between requests to avoid TMDB rate limits
        tokio::time::sleep(tokio::time::Duration::from_millis(250)).await;
    }
    println!("Season check completed.");
}
// Start background task for season updates
pub async fn start_season_update_task(db: Arc<Mutex<Connection>>) {
    // Run immediately on startup
    check_for_new_seasons(db.clone()).await;
    // Then run every 24 hours
    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(24 * 60 * 60));
    loop {
        interval.tick().await;
        check_for_new_seasons(db.clone()).await;
    }
}
// Get saved TMDB session (if any)
#[tauri::command]
pub async fn get_saved_tmdb_session(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let conn = state.db.lock().await;
    let session_id: Option<String> = conn
        .query_row("SELECT session_id FROM tmdb_auth WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()
        .map_err(|e| e.to_string())?;
    Ok(session_id)
}
// Get TMDB account details (requires active session)
#[tauri::command]
pub async fn get_tmdb_account_details(
    state: State<'_, AppState>,
) -> Result<TmdbAccountResponse, String> {
    let conn = state.db.lock().await;
    let session_id: Option<String> = conn
        .query_row("SELECT session_id FROM tmdb_auth WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()
        .map_err(|e| e.to_string())?;
    let Some(session_id) = session_id else {
        return Err("Not logged in to TMDB".to_string());
    };
    get_tmdb_account(&session_id).await
}
// Add to TMDB favorites
#[tauri::command]
pub async fn add_to_tmdb_favorites(
    media_id: i64,
    media_type: String,
    favorite: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().await;
    let session_id: Option<String> = conn
        .query_row("SELECT session_id FROM tmdb_auth WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()
        .map_err(|e| e.to_string())?;
    let Some(session_id) = session_id else {
        return Err("Not logged in to TMDB".to_string());
    };
    let account_id: i64 = conn
        .query_row("SELECT account_id FROM tmdb_auth WHERE id = 1", [], |row| {
            row.get(0)
        })
        .map_err(|e| e.to_string())?;
    let client = reqwest::Client::new();
    let url = format!(
        "{}/account/{}/favorite?api_key={}&session_id={}",
        TMDB_BASE_URL, account_id, TMDB_API_KEY, session_id
    );
    let media_type_str = if media_type == "movie" { "movie" } else { "tv" };
    let response = client
        .post(&url)
        .json(&serde_json::json!({
          "media_type": media_type_str,
          "media_id": media_id,
          "favorite": favorite
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err("Failed to update favorites".to_string());
    }
    Ok(())
}
// Add to TMDB watchlist
#[tauri::command]
pub async fn add_to_tmdb_watchlist(
    media_id: i64,
    media_type: String,
    watchlist: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().await;
    let session_id: Option<String> = conn
        .query_row("SELECT session_id FROM tmdb_auth WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()
        .map_err(|e| e.to_string())?;
    let Some(session_id) = session_id else {
        return Err("Not logged in to TMDB".to_string());
    };
    let account_id: i64 = conn
        .query_row("SELECT account_id FROM tmdb_auth WHERE id = 1", [], |row| {
            row.get(0)
        })
        .map_err(|e| e.to_string())?;
    let client = reqwest::Client::new();
    let url = format!(
        "{}/account/{}/watchlist?api_key={}&session_id={}",
        TMDB_BASE_URL, account_id, TMDB_API_KEY, session_id
    );
    let media_type_str = if media_type == "movie" { "movie" } else { "tv" };
    let response = client
        .post(&url)
        .json(&serde_json::json!({
          "media_type": media_type_str,
          "media_id": media_id,
          "watchlist": watchlist
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err("Failed to update watchlist".to_string());
    }
    Ok(())
}
