import { invoke } from '@tauri-apps/api/core'
import type { Video, Favorite, Playlist, PlaylistItem, HistoryItem } from '../types'

export function useDatabase() {
  const addFavorite = async (video: Video) => {
    await invoke('add_favorite', {
      bvid: video.bvid,
      title: video.title,
      author: video.author,
      pic: video.pic,
    })
  }

  const removeFavorite = async (bvid: string) => {
    await invoke('remove_favorite', { bvid })
  }

  const getFavorites = async (): Promise<Favorite[]> => {
    return await invoke('get_favorites')
  }

  const isFavorite = async (bvid: string): Promise<boolean> => {
    return await invoke('is_favorite', { bvid })
  }

  const addHistory = async (video: Video) => {
    await invoke('add_history', {
      bvid: video.bvid,
      title: video.title,
      author: video.author,
      pic: video.pic,
    })
  }

  const getHistory = async (): Promise<HistoryItem[]> => {
    return await invoke('get_history')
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
    await invoke('add_to_playlist', {
      playlistId,
      bvid: video.bvid,
      title: video.title,
      author: video.author,
      pic: video.pic,
      originalTitle: originalTitle || '',
      originalArtist: originalArtist || '',
    })
  }

  const getPlaylistItems = async (playlistId: number): Promise<PlaylistItem[]> => {
    return await invoke('get_playlist_items', { playlistId })
  }

  const removeFromPlaylist = async (itemId: number) => {
    await invoke('remove_from_playlist', { itemId })
  }

  const deletePlaylist = async (playlistId: number) => {
    await invoke('delete_playlist', { playlistId })
  }

  return {
    addFavorite,
    removeFavorite,
    getFavorites,
    isFavorite,
    addHistory,
    getHistory,
    createPlaylist,
    getPlaylists,
    addToPlaylist,
    getPlaylistItems,
    removeFromPlaylist,
    deletePlaylist,
  }
}
