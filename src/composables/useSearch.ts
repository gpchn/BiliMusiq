import { ref } from 'vue'
import type { Video } from '../types'

const searchResults = ref<Video[]>([])
const loading = ref(false)
const error = ref<string | null>(null)

export function useSearch() {
  const search = async (keyword: string, page: number = 1) => {
    if (!keyword.trim()) {
      searchResults.value = []
      return
    }

    loading.value = true
    error.value = null

    try {
      const params = new URLSearchParams({
        keyword,
        page: page.toString(),
        search_type: 'video',
        order: 'totalrank',
      })

      const response = await fetch(
        `https://api.bilibili.com/x/web-interface/search/all/v2?${params}`
      )

      if (!response.ok) {
        throw new Error('搜索失败')
      }

      const data = await response.json()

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
        pic: item.pic.replace(/^http:\/\//, 'https://'),
        duration: item.duration,
        play: item.play,
        danmaku: item.danmaku,
      })) || []
    } catch (e) {
      error.value = e instanceof Error ? e.message : '搜索失败'
      searchResults.value = []
    } finally {
      loading.value = false
    }
  }

  return {
    searchResults,
    loading,
    error,
    search,
  }
}
