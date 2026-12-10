#[allow(unused_imports)]
use crate::prelude::*;

// Tauri command: Search TMDB API
#[tauri::command]
pub async fn search_tmdb_api(query: String) -> Result<serde_json::Value, String> {
    println!("Rust received search query successfully: {}", query);
    let client = reqwest::Client::new();
    let url = format!(
        "{}/search/multi?api_key={}&query={}",
        TMDB_BASE_URL, TMDB_API_KEY, query
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(json)
}
// Tauri command: Get TMDB videos (trailers)
#[tauri::command]
pub async fn get_tmdb_videos(media_id: i64, media_type: String) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::new();
    let endpoint = match media_type.as_str() {
        "movie" => "movie",
        "tv" => "tv",
        _ => return Err("Invalid media type".to_string()),
    };
    let url = format!(
        "{}/{}/{}/videos?api_key={}",
        TMDB_BASE_URL, endpoint, media_id, TMDB_API_KEY
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(json)
}
// Tauri command: Get similar movies/shows
#[tauri::command]
pub async fn get_tmdb_similar(media_id: i64, media_type: String) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::new();
    let endpoint = match media_type.as_str() {
        "movie" => "movie",
        "tv" => "tv",
        _ => return Err("Invalid media type".to_string()),
    };
    let url = format!(
        "{}/{}/{}/similar?api_key={}",
        TMDB_BASE_URL, endpoint, media_id, TMDB_API_KEY
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(json)
}
// Tauri command: Get recommended movies/shows
#[tauri::command]
pub async fn get_tmdb_recommendations(
    media_id: i64,
    media_type: String,
    page: Option<i64>,
) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::new();
    let endpoint = match media_type.as_str() {
        "movie" => "movie",
        "tv" => "tv",
        _ => return Err("Invalid media type".to_string()),
    };
    let url = format!(
        "{}/{}/{}/recommendations?api_key={}&page={}",
        TMDB_BASE_URL,
        endpoint,
        media_id,
        TMDB_API_KEY,
        page.unwrap_or(1)
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(json)
}
// Tauri command: Get the cast and crew of a movie or show
#[tauri::command]
pub async fn get_tmdb_credits(media_id: i64, media_type: String) -> Result<serde_json::Value, String> {
    let endpoint = match media_type.as_str() {
        "movie" => "movie",
        "tv" => "tv",
        _ => return Err("Invalid media type".to_string()),
    };
    let url = format!(
        "{}/{}/{}/credits?api_key={}",
        TMDB_BASE_URL, endpoint, media_id, TMDB_API_KEY
    );
    let response = reqwest::get(&url).await.map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("TMDB returned {}", response.status()));
    }
    response.json().await.map_err(|e| e.to_string())
}
// Tauri command: Get an actor's details and all their movies and shows
#[tauri::command]
pub async fn get_person_details(person_id: i64) -> Result<serde_json::Value, String> {
    let url = format!(
        "{}/person/{}?append_to_response=combined_credits&api_key={}",
        TMDB_BASE_URL, person_id, TMDB_API_KEY
    );
    let response = reqwest::get(&url).await.map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("TMDB returned {}", response.status()));
    }
    response.json().await.map_err(|e| e.to_string())
}
// Tauri command: Search TMDB for people only (used by the favorite actors list)
#[tauri::command]
pub async fn search_people(query: String) -> Result<serde_json::Value, String> {
    let url = reqwest::Url::parse_with_params(
        &format!("{}/search/person", TMDB_BASE_URL),
        &[("api_key", TMDB_API_KEY), ("query", query.as_str()), ("include_adult", "false")],
    )
    .map_err(|e| e.to_string())?;
    let response = reqwest::get(url).await.map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("TMDB returned {}", response.status()));
    }
    response.json().await.map_err(|e| e.to_string())
}
// Tauri command: Open a Google search in the default browser
#[tauri::command]
pub async fn open_google_search(app: tauri::AppHandle, query: String) -> Result<(), String> {
    let url = reqwest::Url::parse_with_params("https://www.google.com/search", &[("q", query)])
        .map_err(|e| e.to_string())?;
    app.shell()
        .open(url.as_str(), None)
        .map_err(|e| e.to_string())
}
// Helper function to fetch media details from TMDB
pub async fn fetch_media_details_from_tmdb(
    media_id: i64,
    media_type: &str,
) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::new();
    let endpoint = match media_type {
        "movie" => "movie",
        "tv" => "tv",
        _ => return Err("Invalid media type".to_string()),
    };
    let url = format!(
        "{}/{}/{}?api_key={}",
        TMDB_BASE_URL, endpoint, media_id, TMDB_API_KEY
    );
    let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    Ok(json)
}
