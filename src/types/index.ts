export interface Video {
  bvid: string
  title: string
  author: string
  pic: string
  duration: string
  play: string
  danmaku: string
}

export interface Favorite {
  id: number
  bvid: string
  title: string
  author: string
  pic: string
  created_at: string
}

export interface Playlist {
  id: number
  name: string
  created_at: string
  updated_at: string
}

export interface PlaylistItem {
  id: number
  playlist_id: number
  bvid: string
  title: string
  author: string
  pic: string
  position: number
  original_title: string
  original_artist: string
}

export interface HistoryItem {
  id: number
  bvid: string
  title: string
  author: string
  pic: string
  played_at: string
}

export interface SongInfo {
  title: string
  artist: string
}

export interface ImportResult {
  songs: SongInfo[]
  source: string
  playlist_name?: string
}

export interface ImportItem {
  original_title: string
  original_artist: string
  bvid: string
  video_title: string
  video_author: string
  video_pic: string
  status: 'pending' | 'matched' | 'unmatched' | 'added'
}
