#[allow(unused_imports)]
use crate::prelude::*;


#[derive(Debug, Serialize, Deserialize)]
pub struct Stats {
    pub total_watchlist_movies: i64,
    pub total_watchlist_shows: i64,
    pub total_watched_movies: i64,
    pub total_watched_episodes: i64,
    pub total_watch_time_minutes: i64,
    pub total_movie_watch_time_minutes: i64,
    pub total_tv_watch_time_minutes: i64,
}

#[tauri::command]
pub async fn get_stats(state: State<'_, AppState>) -> Result<Stats, String> {
    let conn = state.db.lock().await;

    // Total movies in watchlist (media_type = 'movie')
    let total_watchlist_movies: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM media_cache mc
             JOIN user_watchlist uw ON mc.media_id = uw.media_id
             WHERE mc.media_type = 'movie'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Total shows in watchlist (media_type = 'tv')
    let total_watchlist_shows: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM media_cache mc
             JOIN user_watchlist uw ON mc.media_id = uw.media_id
             WHERE mc.media_type = 'tv'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Total watched movies
    let total_watched_movies: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM media_cache mc
             JOIN user_watchlist uw ON mc.media_id = uw.media_id
             WHERE mc.media_type = 'movie' AND uw.status = 'watched'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Total watched episodes (direct count from watched_episodes)
    let total_watched_episodes: i64 = conn
        .query_row("SELECT COUNT(*) FROM watched_episodes", [], |row| {
            row.get(0)
        })
        .map_err(|e| e.to_string())?;

    // --- Total Watch Time Calculation ---

    // 1. Movie watch time: Sum runtime from synopsis_cached_json_data for watched movies
    let mut stmt_movies = conn
        .prepare(
            "SELECT mc.synopsis_cached_json_data FROM media_cache mc
         JOIN user_watchlist uw ON mc.media_id = uw.media_id
         WHERE mc.media_type = 'movie' AND uw.status = 'watched'",
        )
        .map_err(|e| e.to_string())?;

    let movie_rows = stmt_movies
        .query_map([], |row| {
            let json_str: String = row.get(0)?;
            Ok(json_str)
        })
        .map_err(|e| e.to_string())?;

    let mut total_movie_watch_time_minutes: i64 = 0;
    for row in movie_rows {
        if let Ok(json_str) = row {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&json_str) {
                if let Some(runtime) = val.get("runtime").and_then(|r| r.as_i64()) {
                    total_movie_watch_time_minutes += runtime;
                }
            }
        }
    }

    // 2. TV episode watch time: For each watched episode, find the show's episode_run_time
    // First, get a count of watched episodes per show
    let mut stmt_episodes_per_show = conn
        .prepare(
            "SELECT we.media_id, COUNT(*) as episode_count
         FROM watched_episodes we
         GROUP BY we.media_id",
        )
        .map_err(|e| e.to_string())?;

    let episode_rows = stmt_episodes_per_show
        .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))
        .map_err(|e| e.to_string())?;

    let mut total_tv_watch_time_minutes: i64 = 0;
    for row in episode_rows {
        if let Ok((show_id, episode_count)) = row {
            // Get cached JSON for this show
            let cached_result: Result<String, _> = conn.query_row(
                "SELECT synopsis_cached_json_data FROM media_cache WHERE media_id = ?1",
                params![show_id],
                |row| row.get(0),
            );
            if let Ok(json_str) = cached_result {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&json_str) {
                    // episode_run_time is an array, take first element; default to 45 mins
                    let runtime_per_ep = val
                        .get("episode_run_time")
                        .and_then(|arr| arr.as_array())
                        .and_then(|arr| arr.first())
                        .and_then(|v| v.as_i64())
                        .unwrap_or(45);
                    total_tv_watch_time_minutes += runtime_per_ep * episode_count;
                } else {
                    // No cached JSON: default 45 mins per ep
                    total_tv_watch_time_minutes += 45 * episode_count;
                }
            } else {
                // No cached data: default 45 mins per ep
                total_tv_watch_time_minutes += 45 * episode_count;
            }
        }
    }

    let total_watch_time_minutes = total_movie_watch_time_minutes + total_tv_watch_time_minutes;

    Ok(Stats {
        total_watchlist_movies,
        total_watchlist_shows,
        total_watched_movies,
        total_watched_episodes,
        total_watch_time_minutes,
        total_movie_watch_time_minutes,
        total_tv_watch_time_minutes,
    })
}
