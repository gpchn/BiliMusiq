use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SongInfo {
    pub title: String,
    pub artist: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub songs: Vec<SongInfo>,
    pub source: String,
    pub playlist_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportItem {
    pub original_title: String,
    pub original_artist: String,
    pub bvid: String,
    pub video_title: String,
    pub video_author: String,
    pub video_pic: String,
    pub status: String,
}

pub fn parse_plain_text(text: &str) -> ImportResult {
    let songs = text.lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let line = line.trim();
            if let Some(pos) = line.find(" - ") {
                let title = line[..pos].trim().to_string();
                let artist = line[pos + 3..].trim().to_string();
                if !title.is_empty() {
                    Some(SongInfo { title, artist })
                } else {
                    None
                }
            } else if let Some(pos) = line.find(" – ") {
                let title = line[..pos].trim().to_string();
                let artist = line[pos + 3..].trim().to_string();
                Some(SongInfo { title, artist })
            } else {
                Some(SongInfo { title: line.to_string(), artist: String::new() })
            }
        })
        .collect();
    
    ImportResult { songs, source: "text".to_string(), playlist_name: None }
}

pub fn parse_qq_music_json(json: &str) -> Result<ImportResult, String> {
    let data: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| format!("JSON解析失败: {}", e))?;
    
    let mut songs = Vec::new();
    
    if let Some(songlist) = data.get("songlist").or_else(|| data.get("cdlist").and_then(|c| c.get(0)).and_then(|c| c.get("songlist"))) {
        if let Some(arr) = songlist.as_array() {
            for item in arr {
                let title = item.get("songname")
                    .or_else(|| item.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let artist = item.get("singer")
                    .and_then(|v| v.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|s| s.get("name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !title.is_empty() {
                    songs.push(SongInfo { title, artist });
                }
            }
        }
    }
    
    let name = data.get("name").or_else(|| data.get("dissname")).and_then(|v| v.as_str()).map(String::from);
    Ok(ImportResult { songs, source: "qq_music".to_string(), playlist_name: name })
}

pub fn parse_netease_json(json: &str) -> Result<ImportResult, String> {
    let data: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| format!("JSON解析失败: {}", e))?;
    
    let mut songs = Vec::new();
    
    let tracks = data.get("tracks")
        .or_else(|| data.get("playlist").and_then(|p| p.get("tracks")));
    
    if let Some(tracks) = tracks.and_then(|t| t.as_array()) {
        for item in tracks {
            let title = item.get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let artist = item.get("ar")
                .and_then(|v| v.as_array())
                .and_then(|arr| arr.first())
                .and_then(|a| a.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !title.is_empty() {
                songs.push(SongInfo { title, artist });
            }
        }
    }
    
    let name = data.get("name")
        .or_else(|| data.get("playlist").and_then(|p| p.get("name")))
        .and_then(|v| v.as_str())
        .map(String::from);
    
    Ok(ImportResult { songs, source: "netease".to_string(), playlist_name: name })
}

pub fn parse_kugou_json(json: &str) -> Result<ImportResult, String> {
    let data: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| format!("JSON解析失败: {}", e))?;
    
    let mut songs = Vec::new();
    
    if let Some(list) = data.get("list").or_else(|| data.get("songlist")).and_then(|v| v.as_array()) {
        for item in list {
            let title = item.get("songname")
                .or_else(|| item.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let artist = item.get("singername")
                .or_else(|| item.get("author"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !title.is_empty() {
                songs.push(SongInfo { title, artist });
            }
        }
    }
    
    Ok(ImportResult { songs, source: "kugou".to_string(), playlist_name: None })
}

pub fn auto_parse(content: &str) -> Result<ImportResult, String> {
    let trimmed = content.trim();
    
    // Check if it looks like JSON
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        // Try to parse as JSON and check for API errors
        if let Ok(data) = serde_json::from_str::<serde_json::Value>(trimmed) {
            // Check for API error responses
            if let Some(code) = data.get("code").and_then(|v| v.as_i64()) {
                if code != 0 && code != 200 {
                    let msg = data.get("msg").and_then(|v| v.as_str()).unwrap_or("未知错误");
                    return Err(format!("API返回错误 (code={}): {}", code, msg));
                }
            }
            
            // Try each parser
            if let Ok(result) = parse_qq_music_json(trimmed) {
                if !result.songs.is_empty() {
                    return Ok(result);
                }
            }
            if let Ok(result) = parse_netease_json(trimmed) {
                if !result.songs.is_empty() {
                    return Ok(result);
                }
            }
            if let Ok(result) = parse_kugou_json(trimmed) {
                if !result.songs.is_empty() {
                    return Ok(result);
                }
            }
        }
    }
    
    // Try as plain text
    let result = parse_plain_text(trimmed);
    if !result.songs.is_empty() {
        return Ok(result);
    }
    
    Err("无法识别格式。请使用以下格式之一：\n1. 每行一首歌：歌名 - 歌手\n2. QQ音乐/网易云/酷狗导出的JSON文件".to_string())
}

// Extract playlist ID from URL
pub fn extract_playlist_id(url: &str) -> Option<(String, String)> {
    // QQ Music: https://y.qq.com/n/ryqq/playlist/xxx or https://c.y.qq.com/xxx?disstid=xxx
    if url.contains("y.qq.com") || url.contains("c.y.qq.com") {
        if let Some(id) = url.split("playlist/").nth(1) {
            let id = id.split('?').next().unwrap_or(id);
            return Some(("qq".to_string(), id.to_string()));
        }
        if let Some(pos) = url.find("disstid=") {
            let id = &url[pos + 8..];
            let id = id.split('&').next().unwrap_or(id);
            return Some(("qq".to_string(), id.to_string()));
        }
    }
    
    // NetEase: https://music.163.com/#/playlist?id=xxx
    if url.contains("music.163.com") {
        if let Some(pos) = url.find("id=") {
            let id = &url[pos + 3..];
            let id = id.split('&').next().unwrap_or(id);
            return Some(("netease".to_string(), id.to_string()));
        }
    }
    
    // Kugou: https://www.kugou.com/yy/html/special.html?specialId=xxx
    if url.contains("kugou.com") {
        if let Some(pos) = url.find("specialId=") {
            let id = &url[pos + 10..];
            let id = id.split('&').next().unwrap_or(id);
            return Some(("kugou".to_string(), id.to_string()));
        }
    }
    
    None
}
