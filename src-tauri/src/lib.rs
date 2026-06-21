mod db;

use db::{DbState, init_db};
use rusqlite::Connection;
use std::sync::Mutex;
use tauri::State;

#[tauri::command]
fn add_favorite(
    state: State<DbState>,
    bvid: String,
    title: String,
    author: String,
    pic: String,
) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR IGNORE INTO favorites (bvid, title, author, pic) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![bvid, title, author, pic],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn remove_favorite(state: State<DbState>, bvid: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM favorites WHERE bvid = ?1", rusqlite::params![bvid])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_favorites(state: State<DbState>) -> Result<Vec<db::Favorite>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT bvid, title, author, pic, created_at FROM favorites ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;
    let favorites = stmt
        .query_map([], |row| {
            Ok(db::Favorite {
                bvid: row.get(0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                pic: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(favorites)
}

#[tauri::command]
fn is_favorite(state: State<DbState>, bvid: String) -> Result<bool, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT COUNT(*) FROM favorites WHERE bvid = ?1")
        .map_err(|e| e.to_string())?;
    let count: i64 = stmt
        .query_row(rusqlite::params![bvid], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    Ok(count > 0)
}

#[tauri::command]
fn add_history(
    state: State<DbState>,
    bvid: String,
    title: String,
    author: String,
    pic: String,
) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM history WHERE bvid = ?1",
        rusqlite::params![bvid],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO history (bvid, title, author, pic) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![bvid, title, author, pic],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_history(state: State<DbState>) -> Result<Vec<db::HistoryItem>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT bvid, title, author, pic, played_at FROM history ORDER BY played_at DESC LIMIT 100")
        .map_err(|e| e.to_string())?;
    let history = stmt
        .query_map([], |row| {
            Ok(db::HistoryItem {
                bvid: row.get(0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                pic: row.get(3)?,
                played_at: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(history)
}

#[tauri::command]
fn create_playlist(state: State<DbState>, name: String) -> Result<i64, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO playlists (name) VALUES (?1)",
        rusqlite::params![name],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
fn get_playlists(state: State<DbState>) -> Result<Vec<db::Playlist>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, created_at, updated_at FROM playlists ORDER BY updated_at DESC")
        .map_err(|e| e.to_string())?;
    let playlists = stmt
        .query_map([], |row| {
            Ok(db::Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(playlists)
}

#[tauri::command]
fn add_to_playlist(
    state: State<DbState>,
    playlist_id: i64,
    bvid: String,
    title: String,
    author: String,
    pic: String,
) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let max_pos: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(position), 0) FROM playlist_items WHERE playlist_id = ?1",
            rusqlite::params![playlist_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO playlist_items (playlist_id, bvid, title, author, pic, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![playlist_id, bvid, title, author, pic, max_pos + 1],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE playlists SET updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
        rusqlite::params![playlist_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_playlist_items(state: State<DbState>, playlist_id: i64) -> Result<Vec<db::PlaylistItem>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, playlist_id, bvid, title, author, pic, position FROM playlist_items WHERE playlist_id = ?1 ORDER BY position")
        .map_err(|e| e.to_string())?;
    let items = stmt
        .query_map(rusqlite::params![playlist_id], |row| {
            Ok(db::PlaylistItem {
                id: row.get(0)?,
                playlist_id: row.get(1)?,
                bvid: row.get(2)?,
                title: row.get(3)?,
                author: row.get(4)?,
                pic: row.get(5)?,
                position: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(items)
}

#[tauri::command]
fn remove_from_playlist(state: State<DbState>, item_id: i64) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM playlist_items WHERE id = ?1", rusqlite::params![item_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn delete_playlist(state: State<DbState>, playlist_id: i64) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM playlist_items WHERE playlist_id = ?1", rusqlite::params![playlist_id])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM playlists WHERE id = ?1", rusqlite::params![playlist_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let conn = Connection::open("bilimusiq.db").expect("Failed to open database");
    init_db(&conn).expect("Failed to initialize database");
    
    tauri::Builder::default()
        .manage(DbState {
            conn: Mutex::new(conn),
        })
        .invoke_handler(tauri::generate_handler![
            add_favorite,
            remove_favorite,
            get_favorites,
            is_favorite,
            add_history,
            get_history,
            create_playlist,
            get_playlists,
            add_to_playlist,
            get_playlist_items,
            remove_from_playlist,
            delete_playlist,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
