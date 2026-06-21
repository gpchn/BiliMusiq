<template>
  <div>
    <h2 class="text-lg font-semibold mb-4">我的收藏</h2>
    <div v-if="loading" class="text-center py-8 text-[var(--text-secondary)]">
      加载中...
    </div>
    <div v-else-if="favorites.length === 0" class="text-center py-8 text-[var(--text-secondary)]">
      暂无收藏
    </div>
    <div v-else class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4">
      <VideoCard
        v-for="item in favorites"
        :key="item.bvid"
        :video="{
          bvid: item.bvid,
          title: item.title,
          author: item.author,
          pic: item.pic,
          duration: 0,
          play: 0,
          danmaku: 0,
        }"
        @play="handlePlay"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import type { Favorite, Video } from '../types'
import { useDatabase } from '../composables/useDatabase'
import { usePlayer } from '../composables/usePlayer'
import VideoCard from './VideoCard.vue'

const { getFavorites } = useDatabase()
const { play } = usePlayer()

const favorites = ref<Favorite[]>([])
const loading = ref(true)

onMounted(async () => {
  try {
    favorites.value = await getFavorites()
  } finally {
    loading.value = false
  }
})

const handlePlay = (video: Video) => {
  play(video)
}
</script>
