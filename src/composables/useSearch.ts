import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Video } from '../types'
import { useDatabase } from './useDatabase'

const searchResults = ref<Video[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const currentPage = ref(1)
const totalPages = ref(1)
const currentKeyword = ref('')
const searchHistory = ref<string[]>([])
let historyLoaded = false

export function useSearch() {
  const { saveVideoMeta } = useDatabase()

  const search = async (keyword: string, page: number = 1) => {
    if (!keyword.trim()) {
      searchResults.value = []
      return
    }

    const trimmed = keyword.trim()
    invoke('save_search_history', { keyword: trimmed }).catch(() => {})
    const idx = searchHistory.value.indexOf(trimmed)
    if (idx >= 0) searchHistory.value.splice(idx, 1)
    searchHistory.value.unshift(trimmed)

    loading.value = true
    error.value = null
    currentKeyword.value = trimmed
    currentPage.value = page

    try {
      const rawData = await invoke<string>('search_bilibili', {
        keyword,
        page,
      })

      const data = JSON.parse(rawData)

      if (data.code !== 0) {
        throw new Error(data.message || '搜索失败')
      }

      const videoResults = data.data?.result?.find(
        (r: any) => r.result_type === 'video'
      )

      const videos = videoResults?.data?.map((item: any) => {
        const video: Video = {
          bvid: item.bvid,
          title: item.title.replace(/<[^>]*>/g, ''),
          author: item.author,
          pic: item.pic.startsWith('//') ? `https:${item.pic}` : item.pic,
          duration: typeof item.duration === 'string' ? item.duration : String(item.duration),
          play: typeof item.play === 'string' ? item.play : String(item.play),
          danmaku: typeof item.danmaku === 'string' ? item.danmaku : String(item.danmaku),
        }
        // cache metadata for future use (favorites, history, etc.)
        saveVideoMeta(video)
        return video
      }) || []

      searchResults.value = videos

      const totalResults = data.data?.numResults || 0
      totalPages.value = Math.ceil(totalResults / 20) || 1
    } catch (e) {
      error.value = e instanceof Error ? e.message : '搜索失败'
      searchResults.value = []
    } finally {
      loading.value = false
    }
  }

  const nextPage = async () => {
    if (currentPage.value < totalPages.value && currentKeyword.value) {
      await search(currentKeyword.value, currentPage.value + 1)
    }
  }

  const prevPage = async () => {
    if (currentPage.value > 1 && currentKeyword.value) {
      await search(currentKeyword.value, currentPage.value - 1)
    }
  }

  const goToPage = async (page: number) => {
    if (page >= 1 && page <= totalPages.value && currentKeyword.value) {
      await search(currentKeyword.value, page)
    }
  }

  const clearHistory = async () => {
    searchHistory.value = []
    await invoke('clear_search_history').catch(() => {})
  }

  const loadHistory = async () => {
    const items: string[] = await invoke('get_search_history')
    searchHistory.value = items
  }

  if (!historyLoaded) {
    historyLoaded = true
    loadHistory()
  }

  return {
    searchResults,
    loading,
    error,
    currentPage,
    totalPages,
    currentKeyword,
    searchHistory,
    search,
    nextPage,
    prevPage,
    goToPage,
    clearHistory,
  }
}
