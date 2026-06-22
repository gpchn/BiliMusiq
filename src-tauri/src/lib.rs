mod db;
mod import;
mod logging;

use db::{DbState, init_db};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;
use tauri::Manager;
use tauri::Emitter;
use tauri::State;


fn get_http_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .pool_max_idle_per_host(32)
            .pool_idle_timeout(std::time::Duration::from_secs(60))
            .tcp_nodelay(true)
            .build()
            .expect("Failed to create HTTP client")
    })
}

// ===== 后台缩略缓存 worker =====
// 前台请求的关键路径：
//   HIT  -> 直接读磁盘，毫秒级返回
//   MISS -> 网络下载原始字节，立刻回给浏览器
// 缩略+落盘不跟前台抢 CPU，交给一条独立的 OS 线程串行处理。
type CacheJob = (String, Vec<u8>);

const MEM_CACHE_MAX: usize = 100;

fn mem_cache_get(url: &str) -> Option<Vec<u8>> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<u8>>>> = OnceLock::new();
    let guard = CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
    guard.get(url).cloned()
}

fn mem_cache_set(url: String, bytes: Vec<u8>) {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<u8>>>> = OnceLock::new();
    let mut guard = CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
    if guard.len() >= MEM_CACHE_MAX {
        guard.clear();
    }
    guard.insert(url, bytes);
}

fn get_cache_worker() -> &'static std::sync::mpsc::Sender<CacheJob> {
    static SENDER: OnceLock<std::sync::mpsc::Sender<CacheJob>> = OnceLock::new();
    SENDER.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<CacheJob>();
        std::thread::Builder::new()
            .name("bili-img-cache".into())
            .spawn(move || {
                while let Ok((url, bytes)) = rx.recv() {
                    let dir = get_cache_dir();
                    let key = url_to_cache_key(&url);
                    let path = dir.join(format!("{}.jpg", key));
                    let compressed = compress_to_jpeg(&bytes, 9999, 80);
                    if let Err(e) = std::fs::write(&path, &compressed) {
                        log::error!("[bili-img] cache write failed: {}", e);
                    } else {
                        log::info!("[bili-img] cached {} -> {} bytes", bytes.len(), compressed.len());
                    }
                }
            })
            .expect("spawn cache worker");
        tx
    })
}

fn compress_to_jpeg(bytes: &[u8], max_w: u32, quality: u8) -> Vec<u8> {
    let img = match image::load_from_memory(bytes) {
        Ok(img) => img,
        Err(_) => return bytes.to_vec(),
    };
    let resized = if img.width() > max_w {
        let ratio = max_w as f64 / img.width() as f64;
        let h = (img.height() as f64 * ratio) as u32;
        img.resize(max_w, h, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let mut buf = std::io::Cursor::new(Vec::new());
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality);
    if resized.write_with_encoder(encoder).is_ok() {
        buf.into_inner()
    } else {
        bytes.to_vec()
    }
}

fn get_exe_dir() -> PathBuf {
    std::env::current_exe()
        .expect("failed to get executable path")
        .parent()
        .expect("failed to get executable directory")
        .to_path_buf()
}

fn get_data_dir() -> PathBuf {
    get_exe_dir().join("data")
}

fn get_cache_dir() -> PathBuf {
    let cache_dir = get_data_dir().join("image_cache");
    std::fs::create_dir_all(&cache_dir).ok();
    cache_dir
}

fn url_to_cache_key(url: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}



#[tauri::command]
async fn search_bilibili(keyword: String, page: u32) -> Result<String, String> {
    let url = format!(
        "https://api.bilibili.com/x/web-interface/search/all/v2?keyword={}&page={}&search_type=video&order=totalrank",
        keyword, page
    );

    log::info!("[search] keyword={:?} page={} -> GET {}", keyword, page, url);

    let send_start = std::time::Instant::now();
    let resp = get_http_client()
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Referer", "https://www.bilibili.com")
        .header("Origin", "https://www.bilibili.com")
        .send()
        .await
        .map_err(|e| {
            log::error!("[search] send error: {}", e);
            e.to_string()
        })?;

    let status = resp.status();
    let headers: Vec<String> = resp.headers().iter().map(|(k, v)| format!("{}={:?}", k, v)).collect();
    log::info!(
        "[search] received status={} elapsed={:?} headers={:?}",
        status,
        send_start.elapsed(),
        headers,
    );

    let text = resp.text().await.map_err(|e| {
        log::error!("[search] text decode error: {}", e);
        e.to_string()
    })?;

    log::info!(
        "[search] response body length={}, preview={:?}",
        text.len(),
        text.chars().take(256).collect::<String>(),
    );

    Ok(text)
}

#[tauri::command]
fn save_search_history(state: State<DbState>, keyword: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM search_history WHERE keyword = ?1", rusqlite::params![keyword]).ok();
    conn.execute("INSERT INTO search_history (keyword) VALUES (?1)", rusqlite::params![keyword])
        .map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM search_history WHERE id NOT IN (SELECT id FROM search_history ORDER BY searched_at DESC LIMIT 20)", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_search_history(state: State<DbState>) -> Result<Vec<String>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT keyword FROM search_history ORDER BY searched_at DESC").map_err(|e| e.to_string())?;
    let keywords = stmt.query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(keywords)
}

#[tauri::command]
fn clear_search_history(state: State<DbState>) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM search_history", []).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_setting(state: State<DbState>, key: String) -> Result<Option<String>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    match conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        rusqlite::params![key],
        |row| row.get::<_, String>(0),
    ) {
        Ok(val) => Ok(Some(val)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
fn set_setting(state: State<DbState>, key: String, value: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        rusqlite::params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_default_playlist(state: State<DbState>) -> Result<db::Playlist, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let playlist = conn
        .query_row(
            "SELECT id, name, created_at, updated_at, is_builtin != 0 FROM playlists WHERE is_builtin = 1 LIMIT 1",
            [],
            |row| {
                Ok(db::Playlist {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                    is_builtin: row.get(4)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;
    Ok(playlist)
}

#[tauri::command]
fn is_in_playlist(state: State<DbState>, playlist_id: i64, bvid: String) -> Result<bool, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM playlist_items WHERE playlist_id = ?1 AND bvid = ?2",
            rusqlite::params![playlist_id, bvid],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    Ok(count > 0)
}

#[tauri::command]
fn remove_from_playlist_by_bvid(state: State<DbState>, playlist_id: i64, bvid: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM playlist_items WHERE playlist_id = ?1 AND bvid = ?2",
        rusqlite::params![playlist_id, bvid],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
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
        "INSERT INTO history (bvid, title, author, pic, play_count) VALUES (?1, ?2, ?3, ?4, 1)
         ON CONFLICT(bvid) DO UPDATE SET played_at = CURRENT_TIMESTAMP, title = ?2, author = ?3, pic = ?4, play_count = play_count + 1",
        rusqlite::params![bvid, title, author, pic],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_history(state: State<DbState>) -> Result<Vec<db::HistoryItem>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT bvid, title, author, pic, played_at, play_count FROM history ORDER BY played_at DESC LIMIT 100")
        .map_err(|e| e.to_string())?;
    let history = stmt
        .query_map([], |row| {
            Ok(db::HistoryItem {
                bvid: row.get(0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                pic: row.get(3)?,
                played_at: row.get(4)?,
                play_count: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(history)
}

#[tauri::command]
fn delete_history_item(state: State<DbState>, bvid: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM history WHERE bvid = ?1", rusqlite::params![bvid])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn clear_history(state: State<DbState>) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM history", []).map_err(|e| e.to_string())?;
    Ok(())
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
        .prepare("SELECT id, name, created_at, updated_at, is_builtin != 0 FROM playlists ORDER BY updated_at DESC")
        .map_err(|e| e.to_string())?;
    let playlists = stmt
        .query_map([], |row| {
            Ok(db::Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
                is_builtin: row.get(4)?,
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

    // Check if already exists
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM playlist_items WHERE playlist_id = ?1 AND bvid = ?2",
            rusqlite::params![playlist_id, bvid],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if exists {
        return Err("该歌曲已在歌单中".to_string());
    }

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
fn export_playlist(state: State<DbState>, playlist_id: i64) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;

    let playlist = conn
        .query_row(
            "SELECT id, name, created_at, updated_at, is_builtin != 0 FROM playlists WHERE id = ?1",
            rusqlite::params![playlist_id],
            |row| {
                Ok(db::Playlist {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                    is_builtin: row.get(4)?,
                })
            },
        )
        .map_err(|e| format!("歌单不存在: {}", e))?;

    let mut stmt = conn
        .prepare("SELECT id, playlist_id, bvid, title, author, pic, position, COALESCE(original_title, ''), COALESCE(original_artist, '') FROM playlist_items WHERE playlist_id = ?1 ORDER BY position")
        .map_err(|e| e.to_string())?;
    let items: Vec<db::PlaylistItem> = stmt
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

    let output = serde_json::json!({
        "name": playlist.name,
        "created_at": playlist.created_at,
        "items": items,
    });

    serde_json::to_string_pretty(&output).map_err(|e| e.to_string())
}

#[tauri::command]
async fn parse_import_content(content: String) -> Result<import::ImportResult, String> {
    log::info!("Parsing content length: {}", content.len());
    log::info!("Content preview: {}", &content[..content.len().min(200)]);
    
    let result = import::auto_parse(&content);
    
    match &result {
        Ok(r) => {
            log::info!("Parsed {} songs from source: {}", r.songs.len(), r.source);
            for (i, song) in r.songs.iter().take(3).enumerate() {
                log::info!("  Song {}: {} - {}", i + 1, song.title, song.artist);
            }
        }
        Err(e) => {
            log::error!("Parse error: {}", e);
        }
    }
    
    result
}

#[tauri::command]
async fn fetch_playlist_from_url(url: String) -> Result<String, String> {
    log::info!("Fetching playlist from URL: {}", url);
    
    let client = get_http_client();
    
    // Check if it's a platform URL
    if let Some((platform, id)) = import::extract_playlist_id(&url) {
        log::info!("Detected platform: {}, ID: {}", platform, id);
        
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
        
        log::info!("API URL: {}", api_url);
        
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
        log::info!("Response length: {}", text.len());
        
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
    log::info!("Matching {} songs", songs.len());
    
    let mut results = Vec::new();
    
    for (i, song) in songs.iter().enumerate() {
        let query = if song.artist.is_empty() {
            song.title.clone()
        } else {
            format!("{} {}", song.title, song.artist)
        };
        
        log::info!("Searching for song {}: {}", i + 1, query);
        
        let search_result = search_bilibili_internal(&query, 1).await;
        
        let matched = match search_result {
            Ok(data) => {
                let code = data.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
                log::info!("  Search API code: {}", code);
                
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
                            log::info!("  Matched: {} by {}", video_title, video_author);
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
                    log::warn!("  Search API returned error code: {}", code);
                    None
                }
            }
            Err(e) => {
                log::error!("  Search error: {}", e);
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
    
    log::info!("Matched {} out of {} songs", results.iter().filter(|i| i.status == "matched").count(), results.len());
    
    Ok(results)
}

#[tauri::command]
fn save_video_meta(state: State<DbState>, meta: db::VideoMeta) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO video_meta (bvid, title, author, pic, duration, play, danmaku, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, CURRENT_TIMESTAMP)",
        rusqlite::params![meta.bvid, meta.title, meta.author, meta.pic, meta.duration, meta.play, meta.danmaku],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_video_metas(state: State<DbState>, bvids: Vec<String>) -> Result<Vec<db::VideoMeta>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut metas = Vec::new();
    for bvid in &bvids {
        let mut stmt = conn
            .prepare("SELECT bvid, title, author, pic, duration, play, danmaku FROM video_meta WHERE bvid = ?1")
            .map_err(|e| e.to_string())?;
        if let Ok(meta) = stmt.query_row(rusqlite::params![bvid], |row| {
            Ok(db::VideoMeta {
                bvid: row.get(0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                pic: row.get(3)?,
                duration: row.get(4)?,
                play: row.get(5)?,
                danmaku: row.get(6)?,
            })
        }) {
            metas.push(meta);
        }
    }
    Ok(metas)
}

#[tauri::command]
fn get_stored_song_info(state: State<DbState>, bvid: String) -> Result<Option<db::StoredSongInfo>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    match conn.query_row(
        "SELECT title, author FROM playlist_items WHERE bvid = ?1 AND original_title != '' LIMIT 1",
        rusqlite::params![bvid],
        |row| {
            Ok(db::StoredSongInfo {
                title: row.get(0)?,
                artist: row.get(1)?,
            })
        }
    ) {
        Ok(info) => Ok(Some(info)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn pick_best(results: Vec<serde_json::Value>, target_dur: u32) -> Option<(String, String)> {
    let mut best: Option<(String, String)> = None;
    let mut best_diff = u32::MAX;
    for item in &results {
        let item_dur = item["duration"].as_u64().unwrap_or(0) as u32;
        let diff = if item_dur > target_dur { item_dur - target_dur } else { target_dur - item_dur };
        if diff < best_diff || (diff == best_diff && best.as_ref().map_or(false, |(s, _)| s.is_empty())) {
            let synced = item["syncedLyrics"].as_str().unwrap_or("").to_string();
            let plain = item["plainLyrics"].as_str().unwrap_or("").to_string();
            if !synced.is_empty() || !plain.is_empty() {
                best_diff = diff;
                best = Some((synced, plain));
            }
        }
    }
    best
}

#[tauri::command]
async fn fetch_lyrics(title: String, artist: String, duration: f64) -> Result<String, String> {
    let client = get_http_client();
    let user_agent = "BiliMusiq/0.1.0";

    // 1. Try exact match via /api/get
    let exact_url = format!(
        "https://lrclib.net/api/get?artist_name={}&track_name={}&duration={}",
        urlencoding::encode(&artist),
        urlencoding::encode(&title),
        duration as u32
    );

    let resp = client
        .get(&exact_url)
        .header("User-Agent", user_agent)
        .send()
        .await
        .map_err(|e| format!("请求歌词失败: {}", e))?;

    if resp.status() != 404 {
        let text = resp.text().await.unwrap_or_default();
        if !text.is_empty() {
            if let Ok(data) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(lrc) = data["syncedLyrics"].as_str() {
                    if !lrc.is_empty() { return Ok(lrc.to_string()); }
                }
                if let Some(plain) = data["plainLyrics"].as_str() {
                    if !plain.is_empty() { return Ok(plain.to_string()); }
                }
            }
        }
    }

    // 2. Fallback: search via /api/search
    // Fallback search helpers
    let search_url = format!(
        "https://lrclib.net/api/search?track_name={}&artist_name={}",
        urlencoding::encode(&title),
        urlencoding::encode(&artist),
    );

    // Try track_name + artist_name
    {
        let resp = client.get(&search_url).header("User-Agent", user_agent).send().await;
        if let Ok(r) = resp {
            if r.status() != 404 {
                if let Ok(text) = r.text().await {
                    if let Ok(results) = serde_json::from_str::<Vec<serde_json::Value>>(&text) {
                        if let Some((synced, plain)) = pick_best(results, duration as u32) {
                            if !synced.is_empty() { return Ok(synced); }
                            if !plain.is_empty() { return Ok(plain); }
                        }
                    }
                }
            }
        }
    }

    // Last resort: search by title only
    {
        let fallback_url = format!(
            "https://lrclib.net/api/search?q={}",
            urlencoding::encode(&title),
        );
        let resp = client.get(&fallback_url).header("User-Agent", user_agent).send().await;
        if let Ok(r) = resp {
            if r.status() != 404 {
                if let Ok(text) = r.text().await {
                    if let Ok(results) = serde_json::from_str::<Vec<serde_json::Value>>(&text) {
                        if let Some((synced, plain)) = pick_best(results, duration as u32) {
                            if !synced.is_empty() { return Ok(synced); }
                            if !plain.is_empty() { return Ok(plain); }
                        }
                    }
                }
            }
        }
    }

    Ok(String::new())
}

fn get_downloads_dir() -> PathBuf {
    let dir = get_data_dir().join("downloads");
    std::fs::create_dir_all(&dir).ok();
    dir
}

#[tauri::command]
fn get_default_download_dir() -> Result<String, String> {
    Ok(get_downloads_dir().to_string_lossy().to_string())
}

#[tauri::command]
fn get_data_dir_path(state: State<DbState>) -> Result<String, String> {
    // Check if user has set a custom data dir
    let custom = state.conn.lock().map_err(|e| e.to_string())?
        .query_row(
            "SELECT value FROM settings WHERE key = 'dataDir'",
            [],
            |row| row.get::<_, String>(0),
        );
    if let Ok(path) = custom {
        return Ok(path);
    }
    Ok(get_data_dir().to_string_lossy().to_string())
}

#[derive(serde::Serialize)]
struct DataDirOption {
    id: String,
    path: String,
}

#[tauri::command]
fn get_data_dir_options() -> Result<Vec<DataDirOption>, String> {
    let mut options = vec![
        DataDirOption { id: "exe".into(), path: get_data_dir().to_string_lossy().to_string() },
    ];
    if let Ok(appdata) = std::env::var("APPDATA") {
        let path = std::path::PathBuf::from(&appdata).join("BiliMusiq");
        options.push(DataDirOption { id: "appdata".into(), path: path.to_string_lossy().to_string() });
    }
    Ok(options)
}

#[tauri::command]
async fn download_audio(bvid: String, _title: String, _artist: String, download_dir: Option<String>) -> Result<String, String> {
    let data = stream_audio_internal(&bvid, 2).await?;

    let filename = format!("{}.m4a", bvid);
    let dest = match download_dir {
        Some(dir) => std::path::PathBuf::from(&dir).join(&filename),
        None => get_downloads_dir().join(&filename),
    };

    std::fs::create_dir_all(dest.parent().unwrap()).ok();
    std::fs::write(&dest, &data).map_err(|e| format!("保存失败: {}", e))?;
    log::info!("[download] saved {} -> {}", bvid, dest.display());
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
async fn download_lyrics(bvid: String, _title: String, _artist: String, lrc_text: String, download_dir: Option<String>) -> Result<String, String> {
    if lrc_text.is_empty() {
        return Err("歌词内容为空".to_string());
    }
    let filename = format!("{}.lrc", bvid);
    let dest = match download_dir {
        Some(dir) => std::path::PathBuf::from(&dir).join(&filename),
        None => get_downloads_dir().join(&filename),
    };
    std::fs::create_dir_all(dest.parent().unwrap()).ok();
    std::fs::write(&dest, &lrc_text).map_err(|e| format!("保存失败: {}", e))?;
    Ok(dest.to_string_lossy().to_string())
}

fn get_audio_cache_dir() -> PathBuf {
    let cache_dir = get_data_dir().join("audio_cache");
    std::fs::create_dir_all(&cache_dir).ok();
    cache_dir
}

#[tauri::command]
async fn stream_audio(bvid: String, quality: Option<u32>) -> Result<Vec<u8>, String> {
    stream_audio_internal(&bvid, quality.unwrap_or(2)).await
}

async fn stream_audio_internal(bvid: &str, quality: u32) -> Result<Vec<u8>, String> {
    // Check cache first
    let cache_dir = get_audio_cache_dir();
    let cache_path = cache_dir.join(format!("{}.m4a", bvid));
    if cache_path.exists() {
        return Ok(std::fs::read(&cache_path).map_err(|e| format!("读取缓存失败: {}", e))?);
    }

    // 1. Get video info (need cid)
    let info_url = format!("https://api.bilibili.com/x/web-interface/view?bvid={}", bvid);
    let client = get_http_client();
    let info_resp = client
        .get(&info_url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Referer", "https://www.bilibili.com")
        .header("Origin", "https://www.bilibili.com")
        .send()
        .await
        .map_err(|e| format!("请求视频信息失败: {}", e))?;

    let info_text = info_resp.text().await.map_err(|e| format!("读取响应失败: {}", e))?;
    let info: serde_json::Value = serde_json::from_str(&info_text).map_err(|e| format!("JSON解析失败: {}", e))?;

    let cid = info["data"]["cid"]
        .as_i64()
        .ok_or_else(|| format!("无法获取视频cid: {}", info_text.chars().take(200).collect::<String>()))?;

    // 2. Get play URL (DASH audio stream)
    let play_url = format!(
        "https://api.bilibili.com/x/player/playurl?bvid={}&cid={}&qn=0&fnval=4048&fourk=1",
        bvid, cid
    );
    let play_resp = client
        .get(&play_url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Referer", "https://www.bilibili.com")
        .header("Origin", "https://www.bilibili.com")
        .send()
        .await
        .map_err(|e| format!("请求播放地址失败: {}", e))?;

    let play_text = play_resp.text().await.map_err(|e| format!("读取响应失败: {}", e))?;
    let play: serde_json::Value = serde_json::from_str(&play_text).map_err(|e| format!("JSON解析失败: {}", e))?;

    // 3. Extract audio URL by quality (0=low, 1=mid, 2=high)
    let audio_array = play["data"]["dash"]["audio"]
        .as_array()
        .ok_or_else(|| "未找到音频流".to_string())?;

    let idx = if audio_array.is_empty() {
        return Err("音频流列表为空".to_string());
    } else if quality >= audio_array.len() as u32 {
        audio_array.len() - 1
    } else {
        quality as usize
    };

    let audio = &audio_array[idx];
    let base_url = audio["baseUrl"].as_str().ok_or_else(|| "音频URL无效")?.to_string();
    let mut urls = vec![base_url];
    if let Some(backups) = audio["backupUrl"].as_array() {
        for u in backups {
            if let Some(s) = u.as_str() {
                urls.push(s.to_string());
            }
        }
    }

    // 4. Download audio with backup URL fallback
    let mut last_err = String::new();
    let mut data = Vec::new();
    for url in &urls {
        log::info!("[audio] trying URL for {} ({}/{})", bvid, urls.iter().position(|u| u == url).unwrap_or(0) + 1, urls.len());
        let resp = client
            .get(url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .header("Referer", "https://www.bilibili.com")
            .send()
            .await;
        match resp {
            Ok(r) => {
                if r.status().is_success() {
                    match r.bytes().await {
                        Ok(bytes) => { data = bytes.to_vec(); break; }
                        Err(e) => { last_err = format!("读取音频数据失败: {}", e); }
                    }
                } else {
                    last_err = format!("HTTP {}", r.status());
                }
            }
            Err(e) => { last_err = format!("下载失败: {}", e); }
        }
    }

    if data.is_empty() {
        return Err(format!("所有下载源均失败: {}", last_err));
    }

    // Cache to disk
    std::fs::write(&cache_path, &data).ok();
    log::info!("[audio] cached {} -> {} bytes", bvid, data.len());

    Ok(data)
}

async fn search_bilibili_internal(keyword: &str, page: u32) -> Result<serde_json::Value, String> {
    let url = format!(
        "https://api.bilibili.com/x/web-interface/search/all/v2?keyword={}&page={}&search_type=video&order=totalrank",
        keyword, page
    );

    log::info!("[match] keyword={:?} page={} -> GET {}", keyword, page, url);

    let send_start = std::time::Instant::now();
    let resp = get_http_client()
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Referer", "https://www.bilibili.com")
        .send()
        .await
        .map_err(|e| {
            log::error!("[match] send error: {}", e);
            e.to_string()
        })?;

    let status = resp.status();
    let version = format!("{:?}", resp.version());
    log::info!(
        "[match] received status={} version={} elapsed={:?}",
        status,
        version,
        send_start.elapsed(),
    );

    let data: serde_json::Value = resp.json().await.map_err(|e| {
        log::error!("[match] json decode error: {}", e);
        e.to_string()
    })?;

    let code = data.get("code").and_then(|v| v.as_i64()).unwrap_or(-1);
    log::info!("[match] code={}", code);
    Ok(data)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let data_dir = get_data_dir();
    std::fs::create_dir_all(&data_dir).expect("failed to create data directory");
    logging::init(&data_dir);

    let db_path = data_dir.join("bilimusiq.db");
    let conn = Connection::open(&db_path).expect("Failed to open database");
    init_db(&conn).expect("Failed to initialize database");
    
    tauri::Builder::default()
        .manage(DbState {
            conn: Mutex::new(conn),
        })
        .register_asynchronous_uri_scheme_protocol("bili-img", move |_app, request, responder| {
            let path = request.uri().path();
            let encoded = path.trim_start_matches('/').to_string();
            let url = urlencoding::decode(&encoded).unwrap_or_default().into_owned();
            if url.is_empty() || !url.starts_with("https://") {
                log::warn!(
                    "[bili-img] BAD_REQUEST path={:?} encoded_preview={:?} decoded_preview={:?}",
                    path,
                    encoded.chars().take(80).collect::<String>(),
                    url.chars().take(80).collect::<String>(),
                );
                responder.respond(tauri::http::Response::builder().status(400).body(vec![]).unwrap());
                return;
            }

            // L1: Check memory cache first (zero I/O, ~μs)
            if let Some(mem_bytes) = mem_cache_get(&url) {
                log::info!("[bili-img] MEM_HIT bytes={} url={}", mem_bytes.len(), url);
                let response = tauri::http::Response::builder()
                    .header("Content-Type", "image/jpeg")
                    .header("Cache-Control", "public, max-age=86400")
                    .header("X-Cache", "MEM")
                    .body(mem_bytes)
                    .unwrap();
                responder.respond(response);
                return;
            }

            let cache_dir = get_cache_dir();
            let key = url_to_cache_key(&url);
            let cache_file = cache_dir.join(format!("{}.jpg", key));
            let cache_hit = cache_file.exists();

            tauri::async_runtime::spawn(async move {
                // L2: Disk cache
                if cache_hit {
                    let read_start = std::time::Instant::now();
                    let bytes = std::fs::read(&cache_file).unwrap_or_default();
                    log::info!(
                        "[bili-img] HIT bytes={} elapsed={:?} url={}",
                        bytes.len(),
                        read_start.elapsed(),
                        url,
                    );
                    // Promote to memory cache
                    if !bytes.is_empty() {
                        mem_cache_set(url.clone(), bytes.clone());
                    }
                    let response = tauri::http::Response::builder()
                        .header("Content-Type", "image/jpeg")
                        .header("Cache-Control", "public, max-age=86400")
                        .header("X-Cache", "HIT")
                        .body(bytes)
                        .unwrap();
                    responder.respond(response);
                    return;
                }

                // L3: Network fetch
                log::info!("[bili-img] MISS -> GET {}", url);
                let send_start = std::time::Instant::now();
                let result = get_http_client()
                    .get(&url)
                    .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
                    .header("Referer", "https://www.bilibili.com")
                    .header("Origin", "https://www.bilibili.com")
                    .send()
                    .await;

                let response = match result {
                    Ok(resp) => {
                        let status = resp.status();
                        let content_type = resp
                            .headers()
                            .get("content-type")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("")
                            .to_string();
                        log::info!(
                            "[bili-img] upstream status={} content-type={} elapsed={:?}",
                            status,
                            content_type,
                            send_start.elapsed(),
                        );
                        match resp.bytes().await {
                            Ok(bytes) => {
                                let bytes_vec = bytes.to_vec();
                                log::info!(
                                    "[bili-img] upstream status={} content-type={} bytes={} elapsed={:?}",
                                    status,
                                    content_type,
                                    bytes_vec.len(),
                                    send_start.elapsed(),
                                );

                                // 缩略+落盘交给后台 worker，不让前台等任何 CPU 密集步骤。
                                if !bytes_vec.is_empty() {
                                    let url_clone = url.clone();
                                    let bytes_for_cache = bytes_vec.clone();
                                    let worker = get_cache_worker().clone();
                                    let _ = worker.send((url_clone, bytes_for_cache));
                                    // L3→L1: 原始字节直接写入内存缓存，缩略版本随后由 worker 落盘
                                    mem_cache_set(url.clone(), bytes_vec.clone());
                                }

                                tauri::http::Response::builder()
                                    .header("Content-Type", "image/jpeg")
                                    .header("Cache-Control", "public, max-age=86400")
                                    .header("X-Cache", "MISS")
                                    .body(bytes_vec)
                                    .unwrap()
                            }
                            Err(e) => {
                                log::error!("[bili-img] body decode failed: {}", e);
                                tauri::http::Response::builder().status(502).body(vec![]).unwrap()
                            }
                        }
                    }
                    Err(e) => {
                        log::error!("[bili-img] upstream fetch failed: {}", e);
                        tauri::http::Response::builder().status(502).body(vec![]).unwrap()
                    }
                };
                responder.respond(response);
            });
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![
            search_bilibili,
            get_default_playlist,
            is_in_playlist,
            remove_from_playlist_by_bvid,
            add_history,
            get_history,
            delete_history_item,
            clear_history,
            create_playlist,
            get_playlists,
            add_to_playlist,
            get_playlist_items,
            remove_from_playlist,
            delete_playlist,
            export_playlist,
            parse_import_content,
            fetch_playlist_from_url,
            search_and_match_songs,
            stream_audio,
            download_audio,
            download_lyrics,
            fetch_lyrics,
            save_video_meta,
            get_video_metas,
            get_stored_song_info,
            save_search_history,
            get_search_history,
            clear_search_history,
            get_setting,
            set_setting,
            get_default_download_dir,
            get_data_dir_path,
            get_data_dir_options,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // Minimize to tray instead of quitting
                window.hide().ok();
                api.prevent_close();
            }
        })
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();

            // Load window/tray icon from .ico
            let icon_bytes = include_bytes!("../icons/icon.ico");
            let mut tray_icon = None;
            if let Ok(icon_dir) = ico::IconDir::read(std::io::Cursor::new(icon_bytes)) {
                if let Some(entry) = icon_dir.entries().first() {
                    if let Ok(bitmap) = entry.decode() {
                        let rgba = bitmap.rgba_data().to_vec();
                        let width = bitmap.width();
                        let height = bitmap.height();
                        let icon = tauri::image::Image::new_owned(rgba, width, height);
                        window.set_icon(icon.clone()).ok();
                        tray_icon = Some(icon);
                    }
                }
            }

            // System tray
            if let Some(icon) = tray_icon {
                use tauri::menu::{MenuBuilder, MenuItemBuilder};
                use tauri::tray::TrayIconBuilder;

                let tray_menu = MenuBuilder::new(app)
                    .item(&MenuItemBuilder::with_id("show", "显示窗口").build(app)?)
                    .separator()
                    .item(&MenuItemBuilder::with_id("playpause", "播放/暂停").build(app)?)
                    .item(&MenuItemBuilder::with_id("next", "下一曲").build(app)?)
                    .item(&MenuItemBuilder::with_id("prev", "上一曲").build(app)?)
                    .separator()
                    .item(&MenuItemBuilder::with_id("quit", "退出").build(app)?)
                    .build()?;

                TrayIconBuilder::new()
                    .icon(icon)
                    .menu(&tray_menu)
                    .on_menu_event(move |app, event| {
                        let window = app.get_webview_window("main");
                        match event.id().as_ref() {
                            "show" => {
                                if let Some(win) = window {
                                    win.show().ok();
                                    win.set_focus().ok();
                                }
                            }
                            "playpause" => {
                                let _ = app.emit("tray:playpause", ());
                            }
                            "next" => {
                                let _ = app.emit("tray:next", ());
                            }
                            "prev" => {
                                let _ = app.emit("tray:prev", ());
                            }
                            "quit" => {
                                std::process::exit(0);
                            }
                            _ => {}
                        }
                    })
                    .build(app)?;
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
