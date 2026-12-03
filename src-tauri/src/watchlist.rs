#[allow(unused_imports)]
use crate::prelude::*;

// Tauri command: Add media to watchlist
#[tauri::command]
pub async fn add_media_to_watchlist(
    media_id: i64,
    media_type: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // Check if media is already cached
    let cached = {
        let conn = state.db.lock().await;
        conn.query_row(
            "SELECT 1 FROM media_cache WHERE media_id = ?1",
            params![media_id],
            |_| Ok(()),
        )
        .optional()
        .map_err(|e| e.to_string())?
    };
    let media_json = if cached.is_none() {
        // Fetch media details from TMDB (without holding DB lock!)
        fetch_media_details_from_tmdb(media_id, &media_type).await?
    } else {
        serde_json::Value::Null // Not needed, already cached
    };

    // If it's a TV show, fetch seasons and episodes (without holding DB lock!)
    let tv_data: Option<(Vec<serde_json::Value>, Option<serde_json::Value>)> = if media_type == "tv"
    {
        let client = reqwest::Client::new();
        let url = format!("{}/tv/{}?api_key={}", TMDB_BASE_URL, media_id, TMDB_API_KEY);
        let show_response = client.get(&url).send().await.map_err(|e| e.to_string())?;
        let show_json = show_response
            .json::<serde_json::Value>()
            .await
            .map_err(|e| e.to_string())?;

        if let Some(seasons_array) = show_json.get("seasons").and_then(|s| s.as_array()) {
            let mut all_seasons = Vec::new();
            for season in seasons_array {
                if let Some(season_number) = season.get("season_number").and_then(|s| s.as_i64()) {
                    let season_url = format!(
                        "{}/tv/{}/season/{}?api_key={}",
                        TMDB_BASE_URL, media_id, season_number, TMDB_API_KEY
                    );
                    let season_response = client
                        .get(&season_url)
                        .send()
                        .await
                        .map_err(|e| e.to_string())?;
                    let season_json = season_response
                        .json::<serde_json::Value>()
                        .await
                        .map_err(|e| e.to_string())?;
                    all_seasons.push(season_json);

                    // Rate limiting to avoid hitting TMDB limits
                    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                }
            }
            Some((all_seasons, Some(show_json)))
        } else {
            Some((Vec::new(), Some(show_json)))
        }
    } else {
        None
    };

    // Now get lock and update DB
    let conn = state.db.lock().await;
    if cached.is_none() {
        let json_to_use = if media_type == "tv" && tv_data.is_some() {
            tv_data.as_ref().unwrap().1.clone().unwrap()
        } else {
            media_json
        };

        // Cache the newly fetched media
        let title = match media_type.as_str() {
            "movie" => json_to_use.get("title").and_then(|t| t.as_str()),
            "tv" => json_to_use.get("name").and_then(|t| t.as_str()),
            _ => None,
        }
        .unwrap_or("")
        .to_string();
        let poster_path = json_to_use
            .get("poster_path")
            .and_then(|p| p.as_str())
            .map(|s| s.to_string());
        let release_date = match media_type.as_str() {
            "movie" => json_to_use.get("release_date"),
            "tv" => json_to_use.get("first_air_date"),
            _ => None,
        }
        .and_then(|r| r.as_str())
        .map(|s| s.to_string());
        let synopsis_json = serde_json::to_string(&json_to_use).unwrap();
        let number_of_seasons = if media_type == "tv" {
            json_to_use
                .get("number_of_seasons")
                .and_then(|n| n.as_i64())
        } else {
            None
        };
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT OR REPLACE INTO media_cache (media_id, title, poster_path, media_type, release_date, synopsis_cached_json_data, last_updated, number_of_seasons)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![media_id, title, poster_path, media_type, release_date, synopsis_json, now, number_of_seasons],
        ).map_err(|e| e.to_string())?;

        // If it's a TV show, save seasons and episodes
        if media_type == "tv" && tv_data.is_some() {
            for season_json in tv_data.unwrap().0 {
                if let Some(season_number) =
                    season_json.get("season_number").and_then(|s| s.as_i64())
                {
                    let season_name = season_json
                        .get("name")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();
                    let episode_count = season_json
                        .get("episodes")
                        .and_then(|e| e.as_array())
                        .map(|a| a.len() as i64)
                        .unwrap_or(0);
                    let air_date = season_json
                        .get("air_date")
                        .and_then(|d| d.as_str())
                        .map(|s| s.to_string());
                    let overview = season_json
                        .get("overview")
                        .and_then(|o| o.as_str())
                        .map(|s| s.to_string());
                    let poster_path = season_json
                        .get("poster_path")
                        .and_then(|p| p.as_str())
                        .map(|s| s.to_string());

                    conn.execute(
                        "INSERT OR REPLACE INTO seasons (media_id, season_number, season_name, episode_count, air_date, overview, poster_path)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![media_id, season_number, season_name, episode_count, air_date, overview, poster_path],
                    ).ok();

                    if let Some(episodes_array) =
                        season_json.get("episodes").and_then(|e| e.as_array())
                    {
                        for episode in episodes_array {
                            if let Some(episode_number) =
                                episode.get("episode_number").and_then(|e| e.as_i64())
                            {
                                let episode_name = episode
                                    .get("name")
                                    .and_then(|n| n.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let overview = episode
                                    .get("overview")
                                    .and_then(|o| o.as_str())
                                    .map(|s| s.to_string());
                                let air_date = episode
                                    .get("air_date")
                                    .and_then(|d| d.as_str())
                                    .map(|s| s.to_string());
                                let still_path = episode
                                    .get("still_path")
                                    .and_then(|p| p.as_str())
                                    .map(|s| s.to_string());

                                conn.execute(
                                    "INSERT OR REPLACE INTO episodes (media_id, season_number, episode_number, episode_name, overview, air_date, still_path)
                                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                                    params![media_id, season_number, episode_number, episode_name, overview, air_date, still_path],
                                ).ok();
                            }
                        }
                    }
                }
            }
        }
    }
    // Add to watchlist
    conn.execute(
        "INSERT OR REPLACE INTO user_watchlist (media_id, status, last_watched_date, notes)
         VALUES (?1, ?2, ?3, ?4)",
        params![media_id, "to_watch", None::<String>, None::<String>],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
// Tauri command: Mark as watched
#[tauri::command]
pub async fn mark_as_watched(media_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().await;
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE user_watchlist SET status = ?1, last_watched_date = ?2 WHERE media_id = ?3",
        params!["watched", now, media_id],
    )
    .map_err(|e| e.to_string())?;
    // A watched movie no longer needs its "downloaded" mark
    conn.execute(
        "DELETE FROM user_downloads WHERE media_id = ?1",
        params![media_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
// Tauri command: Mark as to watch
#[tauri::command]
pub async fn mark_as_to_watch(media_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().await;
    conn.execute(
        "UPDATE user_watchlist SET status = ?1, last_watched_date = ?2 WHERE media_id = ?3",
        params!["to_watch", None::<String>, media_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
// Tauri command: Remove from watchlist
#[tauri::command]
pub async fn remove_from_watchlist(media_id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let conn = state.db.lock().await;
    conn.execute(
        "DELETE FROM user_watchlist WHERE media_id = ?1",
        params![media_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM user_favorites WHERE media_id = ?1",
        params![media_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM list_items WHERE media_id = ?1",
        params![media_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
// Tauri command: Get watchlist dashboard
#[tauri::command]
pub async fn get_watchlist_dashboard(state: State<'_, AppState>) -> Result<WatchlistDashboard, String> {
    let conn = state.db.lock().await;
    let mut stmt = conn
    .prepare(
      "SELECT mc.media_id, mc.title, mc.poster_path, mc.media_type, mc.release_date, mc.synopsis_cached_json_data,
              uw.status, uw.last_watched_date, uw.notes,
              (SELECT COUNT(*) FROM watched_episodes we WHERE we.media_id = mc.media_id) as watched_episode_count
       FROM media_cache mc
       JOIN user_watchlist uw ON mc.media_id = uw.media_id",
    )
    .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            let media = MediaCache {
                media_id: row.get(0)?,
                title: row.get(1)?,
                poster_path: row.get(2)?,
                media_type: row.get(3)?,
                release_date: row.get(4)?,
                synopsis_cached_json_data: row.get(5)?,
            };
            let watchlist = UserWatchlistItem {
                media_id: row.get(0)?,
                status: row.get(6)?,
                last_watched_date: row.get(7)?,
                notes: row.get(8)?,
                watched_episode_count: row.get(9).unwrap_or(Some(0)),
            };
            Ok((media, watchlist))
        })
        .map_err(|e| e.to_string())?;
    let mut all_items = Vec::new();
    for row in rows {
        all_items.push(row.map_err(|e| e.to_string())?);
    }
    let today = chrono::Utc::now().date_naive();
    let mut released_watchlist = Vec::new();
    let mut upcoming_watchlist = Vec::new();
    for (media, watchlist) in all_items {
        if let Some(rd_str) = &media.release_date {
            if let Ok(rd) = chrono::NaiveDate::parse_from_str(rd_str, "%Y-%m-%d") {
                if rd <= today {
                    released_watchlist.push((media, watchlist));
                } else {
                    upcoming_watchlist.push((media, watchlist));
                }
                continue;
            }
        }
        // If no release date, add to released
        released_watchlist.push((media, watchlist));
    }
    // Sort upcoming by release date ascending
    upcoming_watchlist.sort_by(|a, b| {
        let a_rd = a.0.release_date.as_deref().unwrap_or("");
        let b_rd = b.0.release_date.as_deref().unwrap_or("");
        a_rd.cmp(b_rd)
    });
    Ok(WatchlistDashboard {
        released_watchlist,
        upcoming_watchlist,
    })
}
