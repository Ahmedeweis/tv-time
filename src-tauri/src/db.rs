#[allow(unused_imports)]
use crate::prelude::*;

                        // Define structs for our DB
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MediaCache {
    pub media_id: i64,
    pub title: String,
    pub poster_path: Option<String>,
    pub media_type: String,
    pub release_date: Option<String>,
    pub synopsis_cached_json_data: String,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserWatchlistItem {
    pub media_id: i64,
    pub status: String,
    pub last_watched_date: Option<String>,
    pub notes: Option<String>,
    pub watched_episode_count: Option<i64>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WatchedEpisode {
    pub media_id: i64,
    pub season_number: i64,
    pub episode_number: i64,
    pub watched_at: String,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WatchlistDashboard {
    pub released_watchlist: Vec<(MediaCache, UserWatchlistItem)>,
    pub upcoming_watchlist: Vec<(MediaCache, UserWatchlistItem)>,
}
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
}
pub const TMDB_API_KEY: &str = "a67a5dfca36019defcb75694aee8d98b"; // Replace this with your actual TMDB API key
pub const TMDB_BASE_URL: &str = "https://api.themoviedb.org/3";
// Initialize database tables
pub fn init_db(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS media_cache (
            media_id INTEGER PRIMARY KEY,
            title TEXT NOT NULL,
            poster_path TEXT,
            media_type TEXT NOT NULL,
            release_date TEXT,
            synopsis_cached_json_data TEXT NOT NULL,
            last_updated TEXT,
            number_of_seasons INTEGER
        )",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user_watchlist (
            media_id INTEGER PRIMARY KEY,
            status TEXT NOT NULL,
            last_watched_date TEXT,
            notes TEXT,
            FOREIGN KEY (media_id) REFERENCES media_cache(media_id)
        )",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS tmdb_auth (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            session_id TEXT,
            account_id INTEGER
        )",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS watched_episodes (
            media_id INTEGER NOT NULL,
            season_number INTEGER NOT NULL,
            episode_number INTEGER NOT NULL,
            watched_at TEXT NOT NULL,
            PRIMARY KEY (media_id, season_number, episode_number),
            FOREIGN KEY (media_id) REFERENCES media_cache(media_id)
        )",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS seasons (
            media_id INTEGER NOT NULL,
            season_number INTEGER NOT NULL,
            season_name TEXT,
            episode_count INTEGER,
            air_date TEXT,
            overview TEXT,
            poster_path TEXT,
            PRIMARY KEY (media_id, season_number),
            FOREIGN KEY (media_id) REFERENCES media_cache(media_id)
        )",
        [],
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS episodes (
            media_id INTEGER NOT NULL,
            season_number INTEGER NOT NULL,
            episode_number INTEGER NOT NULL,
            episode_name TEXT,
            overview TEXT,
            air_date TEXT,
            still_path TEXT,
            PRIMARY KEY (media_id, season_number, episode_number),
            FOREIGN KEY (media_id, season_number) REFERENCES seasons(media_id, season_number)
        )",
        [],
    )?;
    // Add last_updated and number_of_seasons columns if they don't exist (for existing databases)
    conn.execute("ALTER TABLE media_cache ADD COLUMN last_updated TEXT", [])
        .ok();
    conn.execute(
        "ALTER TABLE media_cache ADD COLUMN number_of_seasons INTEGER",
        [],
    )
    .ok();
    // Create favorites table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user_favorites (
            media_id INTEGER PRIMARY KEY,
            added_at TEXT NOT NULL,
            FOREIGN KEY (media_id) REFERENCES media_cache(media_id)
        )",
        [],
    )?;
    // Create user_lists table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user_lists (
            list_id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;
    // Create list_items table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS list_items (
            list_id INTEGER NOT NULL,
            media_id INTEGER NOT NULL,
            added_at TEXT NOT NULL,
            PRIMARY KEY (list_id, media_id),
            FOREIGN KEY (list_id) REFERENCES user_lists(list_id) ON DELETE CASCADE,
            FOREIGN KEY (media_id) REFERENCES media_cache(media_id)
        )",
        [],
    )?;
    // Movies the user marked as downloaded
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user_downloads (
            media_id INTEGER PRIMARY KEY,
            added_at TEXT NOT NULL
        )",
        [],
    )?;
    // Lists can be linked to a genre (suggestions from the library)
    conn.execute("ALTER TABLE user_lists ADD COLUMN genre TEXT", []).ok();
    // Favorite actors (TMDB people), separate from the title lists
    conn.execute(
        "CREATE TABLE IF NOT EXISTS favorite_people (
            person_id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            profile_path TEXT,
            added_at TEXT NOT NULL
        )",
        [],
    )?;
    // "Reviewed up to here" marker for each actor
    conn.execute("ALTER TABLE favorite_people ADD COLUMN reviewed_at TEXT", []).ok();
    conn.execute("ALTER TABLE favorite_people ADD COLUMN reviewed_keys TEXT", []).ok();
    init_sync_schema(conn)?;
    Ok(())
}
static APP_DATA_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
/// Used on mobile, where the data must live in the app's private folder
#[allow(dead_code)]
pub fn set_app_data_dir(dir: std::path::PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let _ = APP_DATA_DIR.set(dir);
}
// Helper to get app data dir (use OS-standard app data directory)
pub fn get_app_data_dir() -> std::path::PathBuf {
    if let Some(dir) = APP_DATA_DIR.get() {
        return dir.clone();
    }
    // Get the current executable path to make the app portable
    let mut exe_path = std::env::current_exe().expect("Failed to get executable path");
    exe_path.pop(); // Remove the executable name to get its directory
                    // In development mode (npm run tauri dev), the exe is in src-tauri/target/debug.
                    // If we detect we are in 'debug', we will place the database in the main project root.
    if exe_path.ends_with("debug") {
        // Pop target/debug
        exe_path.pop();
        exe_path.pop();
        // Pop src-tauri
        if exe_path.ends_with("src-tauri") {
            exe_path.pop();
        }
    }
    let data_dir = exe_path.join("database");
    std::fs::create_dir_all(&data_dir).expect("Failed to create database directory");
    data_dir
}
