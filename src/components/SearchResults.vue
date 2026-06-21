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
    <div v-else class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4">
      <VideoCard
        v-for="video in searchResults"
        :key="video.bvid"
        :video="video"
        @play="handlePlay"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Video } from '../types'
import { useSearch } from '../composables/useSearch'
import { usePlayer } from '../composables/usePlayer'
import VideoCard from './VideoCard.vue'

const { searchResults, loading, error } = useSearch()
const { play } = usePlayer()

const handlePlay = (video: Video) => {
  play(video)
}
</script>
