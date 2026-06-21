export interface Video {
  bvid: string
  title: string
  author: string
  pic: string
  duration: number
  play: number
  danmaku: number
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
}

export interface HistoryItem {
  id: number
  bvid: string
  title: string
  author: string
  pic: string
  played_at: string
}
