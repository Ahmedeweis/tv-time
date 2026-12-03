#[allow(unused_imports)]
use crate::prelude::*;

// Tauri command: Get TV seasons and episodes from TMDB
#[tauri::command]
pub async fn get_tv_seasons(
    media_id: i64,
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    // Check if we have cached seasons first
    {
        let conn = state.db.lock().await;
        // Check if we have cached seasons
        let mut stmt = conn.prepare("SELECT season_number, season_name, episode_count, air_date, overview, poster_path FROM seasons WHERE media_id = ?1").map_err(|e| e.to_string())?;
        let seasons = stmt
            .query_map(params![media_id], |row| {
                Ok(serde_json::json!({
                    "season_number": row.get::<_, i64>(0)?,
                    "name": row.get::<_, String>(1)?,
                    "episode_count": row.get::<_, i64>(2)?,
                    "air_date": row.get::<_, Option<String>>(3)?,
                    "overview": row.get::<_, Option<String>>(4)?,
                    "poster_path": row.get::<_, Option<String>>(5)?
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut seasons_list = Vec::new();
        for season in seasons {
            seasons_list.push(season.map_err(|e| e.to_string())?);
        }
        if !seasons_list.is_empty() {
            // Also get cached media data to return full show details
            let media_data = conn
                .query_row(
                    "SELECT synopsis_cached_json_data FROM media_cache WHERE media_id = ?1",
                    params![media_id],
                    |row| row.get::<_, String>(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(synopsis) = media_data {
                if let Ok(mut show_json) = serde_json::from_str::<serde_json::Value>(&synopsis) {
                    // Replace seasons with cached ones
                    show_json["seasons"] = serde_json::json!(seasons_list);
                    return Ok(show_json);
                }
            }
            // Fallback: return just seasons in basic structure
            return Ok(serde_json::json!({ "seasons": seasons_list }));
        }
    }

    // No cached seasons, fetch from TMDB
    let client = reqwest::Client::new();
    let url = format!("{}/tv/{}?api_key={}", TMDB_BASE_URL, media_id, TMDB_API_KEY);
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(json)
}
// Tauri command: Get episodes for a specific TV season
#[tauri::command]
pub async fn get_tv_season_episodes(
    media_id: i64,
    season_number: i64,
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    // Check if we have cached episodes first
    {
        let conn = state.db.lock().await;
        // Check if we have cached episodes
        let mut stmt = conn.prepare("SELECT episode_number, episode_name, overview, air_date, still_path FROM episodes WHERE media_id = ?1 AND season_number = ?2 ORDER BY episode_number").map_err(|e| e.to_string())?;
        let episodes = stmt
            .query_map(params![media_id, season_number], |row| {
                Ok(serde_json::json!({
                    "episode_number": row.get::<_, i64>(0)?,
                    "name": row.get::<_, String>(1)?,
                    "overview": row.get::<_, Option<String>>(2)?,
                    "air_date": row.get::<_, Option<String>>(3)?,
                    "still_path": row.get::<_, Option<String>>(4)?
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut episodes_list = Vec::new();
        for episode in episodes {
            episodes_list.push(episode.map_err(|e| e.to_string())?);
        }
        if !episodes_list.is_empty() {
            // Also get season details from cache
            let season = conn.query_row("SELECT season_number, season_name, episode_count, air_date, overview, poster_path FROM seasons WHERE media_id = ?1 AND season_number = ?2", params![media_id, season_number], |row| {
                Ok(serde_json::json!({
                    "season_number": row.get::<_, i64>(0)?,
                    "name": row.get::<_, String>(1)?,
                    "episode_count": row.get::<_, i64>(2)?,
                    "air_date": row.get::<_, Option<String>>(3)?,
                    "overview": row.get::<_, Option<String>>(4)?,
                    "poster_path": row.get::<_, Option<String>>(5)?
                }))
            }).optional().map_err(|e| e.to_string())?;
            let mut result = season.unwrap_or_else(|| serde_json::json!({}));
            result["episodes"] = serde_json::json!(episodes_list);
            return Ok(result);
        }
    }

    // If not cached, fetch from TMDB
    let client = reqwest::Client::new();
    let url = format!(
        "{}/tv/{}/season/{}?api_key={}",
        TMDB_BASE_URL, media_id, season_number, TMDB_API_KEY
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(json)
}
// Tauri command: Get full details of a single episode (runtime, rating, crew, guest stars)
#[tauri::command]
pub async fn get_tv_episode_details(
    media_id: i64,
    season_number: i64,
    episode_number: i64,
) -> Result<serde_json::Value, String> {
    let url = format!(
        "{}/tv/{}/season/{}/episode/{}?api_key={}",
        TMDB_BASE_URL, media_id, season_number, episode_number, TMDB_API_KEY
    );
    let response = reqwest::get(&url).await.map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("TMDB returned {}", response.status()));
    }
    response.json().await.map_err(|e| e.to_string())
}
// Tauri command: Get upcoming episodes for all TV shows in watchlist
#[tauri::command]
pub async fn get_upcoming_episodes(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let mut all_upcoming = Vec::new();
    let today = chrono::Utc::now().date_naive();

    {
        // First, get upcoming episodes from the local database
        let conn = state.db.lock().await;
        let mut stmt = conn
            .prepare(
                "
                SELECT
                    mc.media_id,
                    mc.title,
                    mc.poster_path,
                    e.season_number,
                    e.episode_number,
                    e.episode_name,
                    e.air_date,
                    e.still_path
                FROM episodes e
                JOIN media_cache mc ON e.media_id = mc.media_id
                JOIN user_watchlist uw ON mc.media_id = uw.media_id
                WHERE mc.media_type = 'tv'
            ",
            )
            .map_err(|e| e.to_string())?;

        let episodes = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for episode_result in episodes {
            if let Ok((
                media_id,
                title,
                poster_path,
                season_number,
                episode_number,
                episode_name,
                air_date_str,
                still_path,
            )) = episode_result
            {
                if let Some(air_date_str) = air_date_str {
                    if let Ok(air_date) =
                        chrono::NaiveDate::parse_from_str(&air_date_str, "%Y-%m-%d")
                    {
                        if air_date >= today {
                            all_upcoming.push(serde_json::json!({
                                "media_id": media_id,
                                "title": title,
                                "poster_path": poster_path,
                                "season_number": season_number,
                                "episode_number": episode_number,
                                "episode_name": episode_name,
                                "air_date": air_date_str,
                                "still_path": still_path,
                                "days_until": (air_date - today).num_days()
                            }));
                        }
                    }
                }
            }
        }
    }

    // Sort by air date ascending
    all_upcoming.sort_by(|a, b| {
        let a_date = a.get("air_date").and_then(|d| d.as_str()).unwrap_or("");
        let b_date = b.get("air_date").and_then(|d| d.as_str()).unwrap_or("");
        a_date.cmp(b_date)
    });

    Ok(serde_json::json!({ "upcoming_episodes": all_upcoming }))
}
// Tauri command: Get next episode to watch for each TV show
#[tauri::command]
pub async fn get_next_episodes_to_watch(
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let mut next_episodes = Vec::new();
    let mut shows_havent_started = Vec::new();

    {
        let conn = state.db.lock().await;
        // Get all TV shows from watchlist
        let mut stmt = conn
            .prepare(
                "
                SELECT mc.media_id, mc.title, mc.poster_path
                FROM media_cache mc
                INNER JOIN user_watchlist uw ON mc.media_id = uw.media_id
                WHERE mc.media_type = 'tv'
            ",
            )
            .map_err(|e| e.to_string())?;
        let shows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for show_result in shows {
            if let Ok((media_id, title, poster_path)) = show_result {
                // Get the last watched episode for this show
                let mut last_stmt = conn
                    .prepare(
                        "
                        SELECT season_number, episode_number
                        FROM watched_episodes
                        WHERE media_id = ?1
                        ORDER BY season_number DESC, episode_number DESC
                        LIMIT 1
                    ",
                    )
                    .map_err(|e| e.to_string())?;
                let last_watched = last_stmt
                    .query_row(params![media_id], |row| {
                        Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
                    })
                    .optional()
                    .map_err(|e| e.to_string())?;

                if let Some((last_season, last_episode)) = last_watched {
                    // Find next episode in local DB
                    // let mut _found_next = false; // unused for now

                    // First check same season
                    let mut same_season_stmt = conn
                        .prepare(
                            "
                            SELECT season_number, episode_number, episode_name, air_date, still_path
                            FROM episodes
                            WHERE media_id = ?1 AND season_number = ?2 AND episode_number > ?3
                            ORDER BY episode_number ASC
                            LIMIT 1
                            ",
                        )
                        .map_err(|e| e.to_string())?;
                    let same_season = same_season_stmt
                        .query_row(params![media_id, last_season, last_episode], |row| {
                            Ok((
                                row.get::<_, i64>(0)?,
                                row.get::<_, i64>(1)?,
                                row.get::<_, String>(2)?,
                                row.get::<_, Option<String>>(3)?,
                                row.get::<_, Option<String>>(4)?,
                            ))
                        })
                        .optional()
                        .map_err(|e| e.to_string())?;

                    if let Some((
                        season_number,
                        episode_number,
                        episode_name,
                        air_date,
                        still_path,
                    )) = same_season
                    {
                        next_episodes.push(serde_json::json!({
                            "media_id": media_id,
                            "title": title,
                            "poster_path": poster_path,
                            "season_number": season_number,
                            "episode_number": episode_number,
                            "episode_name": episode_name,
                            "still_path": still_path,
                            "air_date": air_date
                        }));
                        // found_next = true; // unused
                    } else {
                        // Check next seasons
                        let mut next_season_stmt = conn
                            .prepare(
                                "
                                SELECT season_number, episode_number, episode_name, air_date, still_path
                                FROM episodes
                                WHERE media_id = ?1 AND season_number > ?2
                                ORDER BY season_number ASC, episode_number ASC
                                LIMIT 1
                                "
                            )
                            .map_err(|e| e.to_string())?;
                        let next_season = next_season_stmt
                            .query_row(params![media_id, last_season], |row| {
                                Ok((
                                    row.get::<_, i64>(0)?,
                                    row.get::<_, i64>(1)?,
                                    row.get::<_, String>(2)?,
                                    row.get::<_, Option<String>>(3)?,
                                    row.get::<_, Option<String>>(4)?,
                                ))
                            })
                            .optional()
                            .map_err(|e| e.to_string())?;
                        if let Some((
                            season_number,
                            episode_number,
                            episode_name,
                            air_date,
                            still_path,
                        )) = next_season
                        {
                            next_episodes.push(serde_json::json!({
                                "media_id": media_id,
                                "title": title,
                                "poster_path": poster_path,
                                "season_number": season_number,
                                "episode_number": episode_number,
                                "episode_name": episode_name,
                                "still_path": still_path,
                                "air_date": air_date
                            }));
                            // found_next = true; // unused
                        }
                    }
                } else {
                    // Haven't started show
                    shows_havent_started.push((media_id, title, poster_path));
                }
            }
        }
    }

    // Add haven't started shows to the result
    for (media_id, title, poster_path) in shows_havent_started {
        next_episodes.push(serde_json::json!({
            "media_id": media_id,
            "title": title,
            "poster_path": poster_path,
            "season_number": 0,
            "episode_number": 0,
            "episode_name": "",
            "still_path": serde_json::Value::Null,
            "air_date": serde_json::Value::Null,
            "is_havent_started": true
        }));
    }

    Ok(serde_json::json!({ "next_episodes": next_episodes }))
}
// Tauri command: Get watched episodes for a TV show
#[tauri::command]
pub async fn get_watched_episodes(
    media_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<WatchedEpisode>, String> {
    let conn = state.db.lock().await;
    let mut stmt = conn.prepare("SELECT media_id, season_number, episode_number, watched_at FROM watched_episodes WHERE media_id = ?1")
        .map_err(|e| e.to_string())?;
    let episodes = stmt
        .query_map(params![media_id], |row| {
            Ok(WatchedEpisode {
                media_id: row.get(0)?,
                season_number: row.get(1)?,
                episode_number: row.get(2)?,
                watched_at: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut result = Vec::new();
    for episode in episodes {
        result.push(episode.map_err(|e| e.to_string())?);
    }
    Ok(result)
}
// Tauri command: Toggle episode watched status
#[tauri::command]
pub async fn toggle_episode_watched(
    media_id: i64,
    season_number: i64,
    episode_number: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let conn = state.db.lock().await;
    // Check if episode is already watched
    let exists = conn.query_row(
        "SELECT 1 FROM watched_episodes WHERE media_id = ?1 AND season_number = ?2 AND episode_number = ?3",
        params![media_id, season_number, episode_number],
        |_| Ok(()),
    ).optional().map_err(|e| e.to_string())?;
    if exists.is_some() {
        // Delete it
        conn.execute(
            "DELETE FROM watched_episodes WHERE media_id = ?1 AND season_number = ?2 AND episode_number = ?3",
            params![media_id, season_number, episode_number],
        ).map_err(|e| e.to_string())?;
    } else {
        // Add it
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO watched_episodes (media_id, season_number, episode_number, watched_at) VALUES (?1, ?2, ?3, ?4)",
            params![media_id, season_number, episode_number, now],
        ).map_err(|e| e.to_string())?;
    }
    Ok(())
}
// Tauri command: Get upcoming movies from TMDB
#[tauri::command]
pub async fn get_upcoming_movies(
    page: u32,
    state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::new();
    let url = format!(
        "{}/movie/upcoming?api_key={}&page={}",
        TMDB_BASE_URL, TMDB_API_KEY, page
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    // Cache basic info to DB (don't hold lock across await)
    if let Some(results) = json.get("results").and_then(|r| r.as_array()) {
        let conn = state.db.lock().await;
        for movie in results {
            if let Some(id) = movie.get("id").and_then(|i| i.as_i64()) {
                let title = movie
                    .get("title")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string();
                let poster_path = movie
                    .get("poster_path")
                    .and_then(|p| p.as_str())
                    .map(|s| s.to_string());
                let release_date = movie
                    .get("release_date")
                    .and_then(|r| r.as_str())
                    .map(|s| s.to_string());
                let synopsis_json = serde_json::to_string(movie).unwrap();
                // Upsert media_cache
                conn.execute(
                    "INSERT OR REPLACE INTO media_cache (media_id, title, poster_path, media_type, release_date, synopsis_cached_json_data)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![id, title, poster_path, "movie", release_date, synopsis_json],
                ).ok();
            }
        }
    }
    Ok(json)
}
