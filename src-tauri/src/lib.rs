mod db;
mod images;
mod tmdb;
mod tv;
mod stats;
mod watchlist;
mod account;
mod profile;
mod library;
mod lists;
mod backup;
mod auto_backup;
mod sync_schema;
mod sync;
mod genres;
mod people;
mod updater;

/// Shared imports for every module (`use crate::prelude::*;`).
#[allow(unused_imports)]
mod prelude {
    pub use rusqlite::{params, Connection, OptionalExtension};
    pub use serde::{Deserialize, Serialize};
    pub use std::sync::Arc;
    pub use tauri::State;
    pub use tauri_plugin_shell::ShellExt;
    pub use tokio::sync::Mutex;
    pub use crate::db::*;
    pub use crate::images::*;
    pub use crate::tmdb::*;
    pub use crate::tv::*;
    pub use crate::stats::*;
    pub use crate::watchlist::*;
    pub use crate::account::*;
    pub use crate::profile::*;
    pub use crate::library::*;
    pub use crate::lists::*;
    pub use crate::backup::*;
    pub use crate::auto_backup::*;
    pub use crate::sync_schema::*;
    pub use crate::sync::*;
    pub use crate::genres::*;
    pub use crate::people::*;
}

use prelude::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init()) // Add shell plugin!
        .register_asynchronous_uri_scheme_protocol("tmdbimg", |_ctx, request, responder| {
            let path = request.uri().path().to_string();
            tauri::async_runtime::spawn(async move {
                responder.respond(serve_tmdb_image(path).await);
            });
        })
        .setup(|app| {
            use tauri::Manager;
            // On Android/iOS the data lives in the app's private folder;
            // on desktop it stays in the `database` folder next to the app (unchanged).
            #[cfg(mobile)]
            set_app_data_dir(app.path().app_data_dir()?);

            let app_data_dir = get_app_data_dir();
            std::fs::create_dir_all(&app_data_dir)?;
            let conn = Connection::open(app_data_dir.join("tv-time-clone.db"))?;
            init_db(&conn)?;
            let db_arc = Arc::new(Mutex::new(conn));
            app.manage(AppState { db: db_arc.clone() });

            // Wi-Fi sync with other devices
            start_sync(app.handle().clone(), db_arc.clone());
            // Spawn background task for season updates after app is setup
            let db_for_seasons = db_arc.clone();
            tauri::async_runtime::spawn(async move {
                start_season_update_task(db_for_seasons).await;
            });
            tauri::async_runtime::spawn(async move {
                start_auto_backup_task(db_arc).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tmdb::search_tmdb_api,
            tmdb::get_tmdb_videos,
            tmdb::get_tmdb_similar,
            tmdb::get_tmdb_recommendations,
            tmdb::get_tmdb_credits,
            tmdb::get_person_details,
            tmdb::search_people,
            tmdb::open_google_search,
            tv::get_upcoming_movies,
            watchlist::add_media_to_watchlist,
            watchlist::remove_from_watchlist,
            watchlist::mark_as_watched,
            watchlist::mark_as_to_watch,
            watchlist::get_watchlist_dashboard,
            tv::get_tv_seasons,
            tv::get_tv_season_episodes,
            tv::get_tv_episode_details,
            tv::get_watched_episodes,
            tv::toggle_episode_watched,
            tv::get_upcoming_episodes,
            tv::get_next_episodes_to_watch,
            stats::get_stats,
            // New TMDB account commands
            account::get_tmdb_request_token,
            account::open_tmdb_auth_url,
            account::create_tmdb_session,
            account::get_saved_tmdb_session,
            account::get_tmdb_account_details,
            account::add_to_tmdb_favorites,
            account::add_to_tmdb_watchlist,
            profile::get_user_profile,
            profile::save_user_profile,
            library::toggle_favorite,
            library::is_favorite,
            library::get_favorites,
            library::toggle_downloaded,
            library::get_downloaded_movies,
            library::get_movie_posters,
            lists::create_list,
            lists::rename_list,
            lists::delete_list,
            lists::get_lists,
            lists::add_to_list,
            lists::remove_from_list,
            lists::get_list_items,
            backup::reset_database,
            backup::export_database,
            backup::import_database,
            backup::save_text_file,
            backup::save_image_file,
            backup::save_poster,
            backup::save_posters_to_folder,
            auto_backup::get_backup_settings,
            auto_backup::save_backup_settings,
            sync::get_sync_status,
            sync::update_sync_settings,
            sync::sync_connect,
            genres::get_all_genres,
            genres::get_library_genres,
            genres::get_library_by_genre,
            genres::set_list_genre,
            people::get_favorite_people,
            people::add_favorite_person,
            people::remove_favorite_person,
            people::mark_person_reviewed,
            people::clear_person_review,
            updater::check_for_update,
            updater::open_update_download
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
