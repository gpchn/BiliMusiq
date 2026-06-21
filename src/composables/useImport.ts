import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { SongInfo, ImportResult, ImportItem } from '../types'

export function useImport() {
  const loading = ref(false)
  const error = ref<string | null>(null)
  const importItems = ref<ImportItem[]>([])
  const playlistName = ref('')

  const parseContent = async (content: string): Promise<ImportResult> => {
    loading.value = true
    error.value = null
    try {
      const result = await invoke<ImportResult>('parse_import_content', { content })
      playlistName.value = result.playlist_name || '导入歌单'
      importItems.value = result.songs.map(song => ({
        original_title: song.title,
        original_artist: song.artist,
        bvid: '',
        video_title: '',
        video_author: '',
        video_pic: '',
        status: 'pending' as const,
      }))
      return result
    } catch (e) {
      error.value = e instanceof Error ? e.message : '解析失败'
      throw e
    } finally {
      loading.value = false
    }
  }

  const matchSongs = async (songs: SongInfo[]): Promise<ImportItem[]> => {
    loading.value = true
    error.value = null
    try {
      const items = await invoke<ImportItem[]>('search_and_match_songs', { songs })
      importItems.value = items
      return items
    } catch (e) {
      error.value = e instanceof Error ? e.message : '匹配失败'
      throw e
    } finally {
      loading.value = false
    }
  }

  const updateItem = (index: number, item: Partial<ImportItem>) => {
    if (importItems.value[index]) {
      importItems.value[index] = { ...importItems.value[index], ...item }
    }
  }

  const removeItem = (index: number) => {
    importItems.value.splice(index, 1)
  }

  const clearItems = () => {
    importItems.value = []
  }

  return {
    loading,
    error,
    importItems,
    playlistName,
    parseContent,
    matchSongs,
    updateItem,
    removeItem,
    clearItems,
  }
}
