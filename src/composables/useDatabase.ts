import { invoke } from '@tauri-apps/api/core'
import type { Video, Playlist, PlaylistItem, HistoryItem, VideoMeta } from '../types'
import { useToast } from './useToast'

export function useDatabase() {
  const getDefaultPlaylist = async (): Promise<Playlist> => {
    return await invoke('get_default_playlist')
  }

  const isInPlaylist = async (playlistId: number, bvid: string): Promise<boolean> => {
    return await invoke('is_in_playlist', { playlistId, bvid })
  }

  const addHistory = async (video: Video) => {
    await invoke('add_history', {
      bvid: video.bvid,
      title: video.title,
      author: video.author,
      pic: video.pic,
    })
    saveVideoMeta(video)
  }

  const getHistory = async (): Promise<HistoryItem[]> => {
    return await invoke('get_history')
  }

  const deleteHistoryItem = async (bvid: string) => {
    await invoke('delete_history_item', { bvid })
  }

  const clearHistory = async () => {
    await invoke('clear_history')
  }

  const createPlaylist = async (name: string): Promise<number> => {
    return await invoke('create_playlist', { name })
  }

  const getPlaylists = async (): Promise<Playlist[]> => {
    return await invoke('get_playlists')
  }

  const addToPlaylist = async (
    playlistId: number, 
    video: Video, 
    originalTitle?: string, 
    originalArtist?: string
  ) => {
    try {
      await invoke('add_to_playlist', {
        playlistId,
        bvid: video.bvid,
        title: video.title,
        author: video.author,
        pic: video.pic,
        originalTitle: originalTitle || '',
        originalArtist: originalArtist || '',
      })
      saveVideoMeta(video)
    } catch (e: any) {
      if (typeof e === 'string' && e.includes('该歌曲已在歌单中')) {
        useToast().error('该歌曲已在歌单中')
        return
      }
      throw e
    }
  }

  const getPlaylistItems = async (playlistId: number): Promise<PlaylistItem[]> => {
    return await invoke('get_playlist_items', { playlistId })
  }

  const removeFromPlaylist = async (itemId: number) => {
    await invoke('remove_from_playlist', { itemId })
  }

  const removeFromPlaylistByBvid = async (playlistId: number, bvid: string) => {
    await invoke('remove_from_playlist_by_bvid', { playlistId, bvid })
  }

  const deletePlaylist = async (playlistId: number) => {
    await invoke('delete_playlist', { playlistId })
  }

  const saveVideoMeta = async (video: Video) => {
    await invoke('save_video_meta', {
      meta: {
        bvid: video.bvid,
        title: video.title,
        author: video.author,
        pic: video.pic,
        duration: video.duration || '',
        play: video.play || '',
        danmaku: video.danmaku || '',
      },
    })
  }

  const getVideoMetas = async (bvids: string[]): Promise<Map<string, VideoMeta>> => {
    if (bvids.length === 0) return new Map()
    const metas: VideoMeta[] = await invoke('get_video_metas', { bvids })
    const map = new Map<string, VideoMeta>()
    for (const m of metas) {
      map.set(m.bvid, m)
    }
    return map
  }

  const enrichVideo = (video: Video, meta?: VideoMeta): Video => {
    if (!meta) return video
    return {
      ...video,
      duration: video.duration || meta.duration,
      play: video.play || meta.play,
      danmaku: video.danmaku || meta.danmaku,
    }
  }

  return {
    getDefaultPlaylist,
    isInPlaylist,
    addHistory,
    getHistory,
    deleteHistoryItem,
    clearHistory,
    createPlaylist,
    getPlaylists,
    addToPlaylist,
    getPlaylistItems,
    removeFromPlaylist,
    removeFromPlaylistByBvid,
    deletePlaylist,
    saveVideoMeta,
    getVideoMetas,
    enrichVideo,
  }
}
