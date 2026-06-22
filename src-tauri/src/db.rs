use rusqlite::{Connection, Result};
use std::sync::Mutex;

pub struct DbState {
    pub conn: Mutex<Connection>,
}

pub const DEFAULT_FAVORITES_NAME: &str = "收藏";

#[derive(serde::Serialize)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_builtin: bool,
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
    pub play_count: i64,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct VideoMeta {
    pub bvid: String,
    pub title: String,
    pub author: String,
    pub pic: String,
    pub duration: String,
    pub play: String,
    pub danmaku: String,
}

#[derive(serde::Serialize)]
pub struct StoredSongInfo {
    pub title: String,
    pub artist: String,
}

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS playlists (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            is_builtin INTEGER NOT NULL DEFAULT 0,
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
            played_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            play_count INTEGER NOT NULL DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS video_meta (
            bvid TEXT NOT NULL PRIMARY KEY,
            title TEXT NOT NULL DEFAULT '',
            author TEXT NOT NULL DEFAULT '',
            pic TEXT NOT NULL DEFAULT '',
            duration TEXT NOT NULL DEFAULT '',
            play TEXT NOT NULL DEFAULT '',
            danmaku TEXT NOT NULL DEFAULT '',
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS search_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            keyword TEXT NOT NULL,
            searched_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT NOT NULL PRIMARY KEY,
            value TEXT NOT NULL
        );
        "
    )?;

    conn.execute("DELETE FROM search_history WHERE id NOT IN (SELECT id FROM search_history ORDER BY searched_at DESC LIMIT 20)", []).ok();

    // Migrations for older databases
    conn.execute("ALTER TABLE playlist_items ADD COLUMN original_title TEXT DEFAULT ''", []).ok();
    conn.execute("ALTER TABLE playlist_items ADD COLUMN original_artist TEXT DEFAULT ''", []).ok();
    conn.execute("CREATE UNIQUE INDEX IF NOT EXISTS idx_playlist_item ON playlist_items(playlist_id, bvid)", []).ok();
    // Add play_count column to history for older databases
    conn.execute("ALTER TABLE history ADD COLUMN play_count INTEGER NOT NULL DEFAULT 1", []).ok();
    conn.execute("CREATE UNIQUE INDEX IF NOT EXISTS idx_history_bvid ON history(bvid)", []).ok();
    // Add is_builtin column to playlists for older databases
    conn.execute("ALTER TABLE playlists ADD COLUMN is_builtin INTEGER NOT NULL DEFAULT 0", []).ok();

    // Create the built-in "收藏" playlist if it doesn't exist
    let has_default: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM playlists WHERE is_builtin = 1",
            [],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if !has_default {
        conn.execute(
            "INSERT INTO playlists (name, is_builtin) VALUES (?1, 1)",
            rusqlite::params![DEFAULT_FAVORITES_NAME],
        )?;
    }

    Ok(())
}
