<template>
  <div>
    <div v-if="loading" class="text-center py-8 text-[var(--text-secondary)]">
      搜索中...
    </div>
    <div v-else-if="error" class="text-center py-8 text-red-500">
      {{ error }}
    </div>
    <div v-else-if="searchResults.length === 0" class="text-center py-8 text-[var(--text-secondary)]">
      输入关键词搜索B站音乐
    </div>
    <template v-else>
      <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4">
        <VideoCard
          v-for="video in searchResults"
          :key="video.bvid"
          :video="video"
          @play="handlePlay"
          @favorite="handleFavorite"
          @addToPlaylist="handleAddToPlaylist"
        />
      </div>

      <!-- Pagination -->
      <div v-if="totalPages > 1" class="flex items-center justify-center gap-2 mt-6">
        <button
          @click="prevPage"
          :disabled="currentPage <= 1 || loading"
          class="px-3 py-1.5 rounded-lg text-sm bg-[var(--bg-tertiary)] hover:bg-[var(--text-secondary)]/20 text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors disabled:opacity-30 disabled:cursor-not-allowed"
        >
          上一页
        </button>
        <span class="text-sm text-[var(--text-secondary)]">
          {{ currentPage }} / {{ totalPages }}
        </span>
        <button
          @click="nextPage"
          :disabled="currentPage >= totalPages || loading"
          class="px-3 py-1.5 rounded-lg text-sm bg-[var(--bg-tertiary)] hover:bg-[var(--text-secondary)]/20 text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors disabled:opacity-30 disabled:cursor-not-allowed"
        >
          下一页
        </button>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import type { Video } from '../types'
import { useSearch } from '../composables/useSearch'
import { usePlayer } from '../composables/usePlayer'
import { useDatabase } from '../composables/useDatabase'
import { useToast } from '../composables/useToast'
import VideoCard from './VideoCard.vue'

const { searchResults, loading, error, currentPage, totalPages, nextPage, prevPage } = useSearch()
const { play } = usePlayer()
const { addToPlaylist, getDefaultPlaylist } = useDatabase()
const toast = useToast()

const handlePlay = (video: Video) => {
  play(video)
}

let defaultPlaylistId: number | null = null
getDefaultPlaylist().then(p => { defaultPlaylistId = p.id }).catch(() => {})

const handleFavorite = async (video: Video) => {
  if (!defaultPlaylistId) {
    const p = await getDefaultPlaylist()
    defaultPlaylistId = p.id
  }
  await addToPlaylist(defaultPlaylistId, video)
  toast.success('已添加到收藏')
}

const handleAddToPlaylist = async ({ video, playlistId }: { video: Video; playlistId: number }) => {
  await addToPlaylist(playlistId, video)
  toast.success('已添加到歌单')
}
</script>
