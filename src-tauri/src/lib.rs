mod db;
mod import;

use db::{DbState, init_db};
use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{Manager, State};

#[tauri::command]
async fn fetch_image(url: String) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .build()
        .map_err(|e| e.to_string())?;
    
    let resp = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Referer", "https://www.bilibili.com")
        .header("Origin", "https://www.bilibili.com")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    use base64::Engine;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(encoded)
}

#[tauri::command]
async fn search_bilibili(keyword: String, page: u32) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!(
        "https://api.bilibili.com/x/web-interface/search/all/v2?keyword={}&page={}&search_type=video&order=totalrank",
        keyword, page
    );
    
    let resp = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Referer", "https://www.bilibili.com")
        .header("Origin", "https://www.bilibili.com")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let text = resp.text().await.map_err(|e| e.to_string())?;
    Ok(text)
}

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
    original_title: Option<String>,
    original_artist: Option<String>,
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
        "INSERT INTO playlist_items (playlist_id, bvid, title, author, pic, position, original_title, original_artist) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![playlist_id, bvid, title, author, pic, max_pos + 1, 
            original_title.unwrap_or_default(), original_artist.unwrap_or_default()],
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
        .prepare("SELECT id, playlist_id, bvid, title, author, pic, position, COALESCE(original_title, ''), COALESCE(original_artist, '') FROM playlist_items WHERE playlist_id = ?1 ORDER BY position")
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
                original_title: row.get(7)?,
                original_artist: row.get(8)?,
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

#[tauri::command]
async fn parse_import_content(content: String) -> Result<import::ImportResult, String> {
    eprintln!("Parsing content length: {}", content.len());
    eprintln!("Content preview: {}", &content[..content.len().min(200)]);
    
    let result = import::auto_parse(&content);
    
    match &result {
        Ok(r) => {
            eprintln!("Parsed {} songs from source: {}", r.songs.len(), r.source);
            for (i, song) in r.songs.iter().take(3).enumerate() {
                eprintln!("  Song {}: {} - {}", i + 1, song.title, song.artist);
            }
        }
        Err(e) => {
            eprintln!("Parse error: {}", e);
        }
    }
    
    result
}

#[tauri::command]
async fn fetch_playlist_from_url(url: String) -> Result<String, String> {
    eprintln!("Fetching playlist from URL: {}", url);
    
    let client = reqwest::Client::builder()
        .build()
        .map_err(|e| e.to_string())?;
    
    // Check if it's a platform URL
    if let Some((platform, id)) = import::extract_playlist_id(&url) {
        eprintln!("Detected platform: {}, ID: {}", platform, id);
        
        let (api_url, referer) = match platform.as_str() {
            "qq" => {
                let url = format!("https://c.y.qq.com/v8/fcg-bin/fcg_v8_playlist_cp.fcg?disstid={}&format=json&inCharset=utf8&outCharset=utf-8", id);
                (url, "https://y.qq.com")
            }
            "netease" => {
                // Use v1 API which is more lenient
                let url = format!("https://music.163.com/api/playlist/detail?id={}", id);
                (url, "https://music.163.com")
            }
            "kugou" => {
                let url = format!("https://mobilecdnbj.kugou.com/api/v5/special/song?specialid={}&page=1&pagesize=100", id);
                (url, "https://www.kugou.com")
            }
            _ => return Err("不支持的平台".to_string()),
        };
        
        eprintln!("API URL: {}", api_url);
        
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("User-Agent", reqwest::header::HeaderValue::from_static("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"));
        headers.insert("Referer", reqwest::header::HeaderValue::from_str(referer).unwrap());
        
        let resp = client
            .get(&api_url)
            .headers(headers)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        
        let text = resp.text().await.map_err(|e| e.to_string())?;
        eprintln!("Response length: {}", text.len());
        
        // Check if response is valid JSON with songs
        if let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(code) = data.get("code").and_then(|v| v.as_i64()) {
                if code != 0 && code != 200 {
                    let msg = data.get("msg").and_then(|v| v.as_str()).unwrap_or("未知错误");
                    return Err(format!("平台API返回错误 (code={}): {}。请尝试使用文本导入或文件导入。", code, msg));
                }
            }
        }
        
        return Ok(text);
    }
    
    // Otherwise, fetch as plain text
    let resp = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    resp.text().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_and_match_songs(songs: Vec<import::SongInfo>) -> Result<Vec<import::ImportItem>, String> {
    eprintln!("Matching {} songs", songs.len());
    
    let mut results = Vec::new();
    
    for (i, song) in songs.iter().enumerate() {
        let query = if song.artist.is_empty() {
            song.title.clone()
        } else {
            format!("{} {}", song.title, song.artist)
        };
        
        eprintln!("Searching for song {}: {}", i + 1, query);
        
        let search_result = search_bilibili_internal(&query, 1).await;
        
        let matched = match search_result {
            Ok(data) => {
                let code = data.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
                eprintln!("  Search API code: {}", code);
                
                if code == 0 {
                    data.get("data")
                        .and_then(|d| d.get("result"))
                        .and_then(|r| r.as_array())
                        .and_then(|arr| {
                            arr.iter()
                                .find(|r| r.get("result_type").and_then(|v| v.as_str()) == Some("video"))
                        })
                        .and_then(|r| r.get("data"))
                        .and_then(|d| d.as_array())
                        .and_then(|arr| arr.first())
                        .and_then(|item| {
                            let bvid = item.get("bvid")?.as_str()?.to_string();
                            let video_title = item.get("title")?.as_str()?.to_string();
                            let video_author = item.get("author")?.as_str()?.to_string();
                            let video_pic = item.get("pic")?.as_str()?.to_string();
                            eprintln!("  Matched: {} by {}", video_title, video_author);
                            Some(import::ImportItem {
                                original_title: song.title.clone(),
                                original_artist: song.artist.clone(),
                                bvid,
                                video_title,
                                video_author,
                                video_pic,
                                status: "matched".to_string(),
                            })
                        })
                } else {
                    eprintln!("  Search API returned error code: {}", code);
                    None
                }
            }
            Err(e) => {
                eprintln!("  Search error: {}", e);
                None
            }
        };
        
        results.push(matched.unwrap_or(import::ImportItem {
            original_title: song.title.clone(),
            original_artist: song.artist.clone(),
            bvid: String::new(),
            video_title: String::new(),
            video_author: String::new(),
            video_pic: String::new(),
            status: "unmatched".to_string(),
        }));
    }
    
    eprintln!("Matched {} out of {} songs", results.iter().filter(|i| i.status == "matched").count(), results.len());
    
    Ok(results)
}

async fn search_bilibili_internal(keyword: &str, page: u32) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!(
        "https://api.bilibili.com/x/web-interface/search/all/v2?keyword={}&page={}&search_type=video&order=totalrank",
        keyword, page
    );
    
    let resp = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Referer", "https://www.bilibili.com")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let data: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(data)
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
            search_bilibili,
            fetch_image,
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
            parse_import_content,
            fetch_playlist_from_url,
            search_and_match_songs,
        ])
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            
            let icon_bytes = include_bytes!("../icons/icon.ico");
            if let Ok(icon_dir) = ico::IconDir::read(std::io::Cursor::new(icon_bytes)) {
                if let Some(entry) = icon_dir.entries().first() {
                    if let Ok(bitmap) = entry.decode() {
                        let rgba = bitmap.rgba_data().to_vec();
                        let width = bitmap.width();
                        let height = bitmap.height();
                        let icon = tauri::image::Image::new_owned(rgba, width, height);
                        window.set_icon(icon).ok();
                    }
                }
            }
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
