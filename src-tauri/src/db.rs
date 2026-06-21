use rusqlite::{Connection, Result};
use std::sync::Mutex;

pub struct DbState {
    pub conn: Mutex<Connection>,
}

#[derive(serde::Serialize)]
pub struct Favorite {
    pub bvid: String,
    pub title: String,
    pub author: String,
    pub pic: String,
    pub created_at: String,
}

#[derive(serde::Serialize)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct PlaylistItem {
    pub id: i64,
    pub playlist_id: i64,
    pub bvid: String,
    pub title: String,
    pub author: String,
    pub pic: String,
    pub position: i64,
    pub original_title: String,
    pub original_artist: String,
}

#[derive(serde::Serialize)]
pub struct HistoryItem {
    pub bvid: String,
    pub title: String,
    pub author: String,
    pub pic: String,
    pub played_at: String,
}

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS favorites (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            bvid TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL,
            author TEXT NOT NULL,
            pic TEXT NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS playlists (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS playlist_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            playlist_id INTEGER NOT NULL,
            bvid TEXT NOT NULL,
            title TEXT NOT NULL,
            author TEXT NOT NULL,
            pic TEXT NOT NULL,
            position INTEGER NOT NULL,
            original_title TEXT DEFAULT '',
            original_artist TEXT DEFAULT '',
            FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            bvid TEXT NOT NULL,
            title TEXT NOT NULL,
            author TEXT NOT NULL,
            pic TEXT NOT NULL,
            played_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        "
    )?;
    Ok(())
}
