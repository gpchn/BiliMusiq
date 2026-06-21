import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Video } from '../types'

const searchResults = ref<Video[]>([])
const loading = ref(false)
const error = ref<string | null>(null)
const currentPage = ref(1)
const totalPages = ref(1)
const currentKeyword = ref('')

export function useSearch() {
  const search = async (keyword: string, page: number = 1) => {
    if (!keyword.trim()) {
      searchResults.value = []
      return
    }

    loading.value = true
    error.value = null
    currentKeyword.value = keyword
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

      searchResults.value = videoResults?.data?.map((item: any) => ({
        bvid: item.bvid,
        title: item.title.replace(/<[^>]*>/g, ''),
        author: item.author,
        pic: item.pic.startsWith('//') ? `https:${item.pic}` : item.pic,
        duration: typeof item.duration === 'string' ? item.duration : String(item.duration),
        play: typeof item.play === 'string' ? item.play : String(item.play),
        danmaku: typeof item.danmaku === 'string' ? item.danmaku : String(item.danmaku),
      })) || []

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

  return {
    searchResults,
    loading,
    error,
    currentPage,
    totalPages,
    currentKeyword,
    search,
    nextPage,
    prevPage,
    goToPage,
  }
}
