#[allow(unused_imports)]
use crate::prelude::*;
use std::collections::{BTreeSet, HashMap};

// --- Genres from the user's own library --- //
// TMDB uses different genre names for TV ("Sci-Fi & Fantasy", "Action & Adventure"...).
// They are split into the movie names so a show appears next to the movies of the same kind.

/// (name, TMDB movie genre id, TMDB TV genre id)
const GENRES: [(&str, Option<i64>, Option<i64>); 20] = [
    ("Action", Some(28), Some(10759)),
    ("Adventure", Some(12), Some(10759)),
    ("Animation", Some(16), Some(16)),
    ("Comedy", Some(35), Some(35)),
    ("Crime", Some(80), Some(80)),
    ("Documentary", Some(99), Some(99)),
    ("Drama", Some(18), Some(18)),
    ("Family", Some(10751), Some(10751)),
    ("Fantasy", Some(14), Some(10765)),
    ("History", Some(36), None),
    ("Horror", Some(27), None),
    ("Kids", None, Some(10762)),
    ("Music", Some(10402), None),
    ("Mystery", Some(9648), Some(9648)),
    ("Romance", Some(10749), None),
    ("Science Fiction", Some(878), Some(10765)),
    ("Thriller", Some(53), None),
    ("TV Movie", Some(10770), None),
    ("War", Some(10752), Some(10768)),
    ("Western", Some(37), Some(37)),
];

fn normalize_name(name: &str) -> Vec<&'static str> {
    match name {
        "Sci-Fi & Fantasy" => vec!["Science Fiction", "Fantasy"],
        "Action & Adventure" => vec!["Action", "Adventure"],
        "War & Politics" => vec!["War"],
        other => GENRES.iter().filter(|g| g.0 == other).map(|g| g.0).collect(),
    }
}

fn names_for_id(id: i64) -> Vec<&'static str> {
    GENRES
        .iter()
        .filter(|g| g.1 == Some(id) || g.2 == Some(id))
        .map(|g| g.0)
        .collect()
}

/// Genre names of one cached title (from `genres` or, in search results, `genre_ids`)
pub fn media_genres(json: &str) -> BTreeSet<&'static str> {
    let mut out = BTreeSet::new();
    let v: serde_json::Value = match serde_json::from_str(json) {
        Ok(v) => v,
        Err(_) => return out,
    };
    if let Some(gs) = v.get("genres").and_then(|g| g.as_array()) {
        for g in gs {
            if let Some(n) = g.get("name").and_then(|n| n.as_str()) {
                out.extend(normalize_name(n));
            } else if let Some(id) = g.get("id").and_then(|i| i.as_i64()) {
                out.extend(names_for_id(id));
            }
        }
    }
    if out.is_empty() {
        if let Some(ids) = v.get("genre_ids").and_then(|g| g.as_array()) {
            for id in ids.iter().filter_map(|i| i.as_i64()) {
                out.extend(names_for_id(id));
            }
        }
    }
    out
}

struct LibraryRow {
    item: ListItem,
    genres: BTreeSet<&'static str>,
}

fn library_rows(conn: &Connection) -> Result<Vec<LibraryRow>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT mc.media_id, mc.title, mc.poster_path, mc.media_type, mc.release_date, mc.synopsis_cached_json_data
             FROM media_cache mc
             JOIN user_watchlist uw ON uw.media_id = mc.media_id
             ORDER BY (mc.release_date IS NULL OR mc.release_date = ''), mc.release_date DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            let json: String = r.get(5)?;
            Ok(LibraryRow {
                item: ListItem {
                    media_id: r.get(0)?,
                    title: r.get(1)?,
                    poster_path: r.get(2)?,
                    media_type: r.get(3)?,
                    release_date: r.get(4)?,
                    added_at: String::new(),
                },
                genres: media_genres(&json),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

#[derive(Serialize)]
pub struct GenreSummary {
    pub name: String,
    pub count: usize,
    pub movies: usize,
    pub shows: usize,
    /// newest few titles, for the card preview
    pub preview: Vec<ListItem>,
}

/// All genre names (for the dropdown on a list)
#[tauri::command]
pub fn get_all_genres() -> Vec<String> {
    GENRES.iter().map(|g| g.0.to_string()).collect()
}

/// Genres present in the library, biggest first
#[tauri::command]
pub async fn get_library_genres(state: State<'_, AppState>) -> Result<Vec<GenreSummary>, String> {
    let conn = state.db.lock().await;
    let rows = library_rows(&conn)?;
    let mut map: HashMap<&'static str, GenreSummary> = HashMap::new();
    for row in &rows {
        for g in &row.genres {
            let e = map.entry(g).or_insert_with(|| GenreSummary {
                name: g.to_string(),
                count: 0,
                movies: 0,
                shows: 0,
                preview: Vec::new(),
            });
            e.count += 1;
            if row.item.media_type == "tv" {
                e.shows += 1;
            } else {
                e.movies += 1;
            }
            if e.preview.len() < 6 {
                e.preview.push(row.item.clone());
            }
        }
    }
    let mut out: Vec<GenreSummary> = map.into_values().collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
    Ok(out)
}

/// Every library title of one genre, newest release first.
/// `exclude_listed`: leave out titles that are already in any of the user's lists
/// (used for list suggestions, so a title filed in one list is not suggested for another).
#[tauri::command]
pub async fn get_library_by_genre(
    genre: String,
    exclude_listed: Option<bool>,
    state: State<'_, AppState>,
) -> Result<Vec<ListItem>, String> {
    let conn = state.db.lock().await;
    let listed: std::collections::HashSet<i64> = if exclude_listed.unwrap_or(false) {
        let mut stmt = conn.prepare("SELECT DISTINCT media_id FROM list_items").map_err(|e| e.to_string())?;
        let ids = stmt
            .query_map([], |r| r.get::<_, i64>(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        ids
    } else {
        Default::default()
    };
    Ok(library_rows(&conn)?
        .into_iter()
        .filter(|r| r.genres.contains(genre.as_str()) && !listed.contains(&r.item.media_id))
        .map(|r| r.item)
        .collect())
}

/// Link a list to a genre (or unlink with None) so it can suggest titles from the library
#[tauri::command]
pub async fn set_list_genre(list_id: i64, genre: Option<String>, state: State<'_, AppState>) -> Result<(), String> {
    let genre = genre.filter(|g| GENRES.iter().any(|x| x.0 == g));
    let conn = state.db.lock().await;
    conn.execute("UPDATE user_lists SET genre = ?1 WHERE list_id = ?2", params![genre, list_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tv_genres_are_split_and_ids_are_mapped() {
        let g = media_genres(r#"{"genres":[{"id":10765,"name":"Sci-Fi & Fantasy"},{"id":16,"name":"Animation"}]}"#);
        assert!(g.contains("Science Fiction") && g.contains("Fantasy") && g.contains("Animation"));
        let g = media_genres(r#"{"genre_ids":[27,16]}"#);
        assert!(g.contains("Horror") && g.contains("Animation"));
        assert!(media_genres("not json").is_empty());
    }
}
