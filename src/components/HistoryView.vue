<template>
  <div>
    <h2 class="text-lg font-semibold mb-4">播放历史</h2>
    <div v-if="loading" class="text-center py-8 text-[var(--text-secondary)]">
      加载中...
    </div>
    <div v-else-if="history.length === 0" class="text-center py-8 text-[var(--text-secondary)]">
      暂无播放记录
    </div>
    <div v-else class="space-y-2">
      <div
        v-for="item in history"
        :key="item.bvid + item.played_at"
        @click="handlePlay(item)"
        class="flex items-center gap-4 p-3 rounded-lg hover:bg-[var(--bg-tertiary)] cursor-pointer transition-colors"
      >
        <img
          :src="item.pic"
          :alt="item.title"
          class="w-20 h-12 object-cover rounded"
        />
        <div class="flex-1 min-w-0">
          <h4 class="text-sm font-medium truncate">{{ item.title }}</h4>
          <p class="text-xs text-[var(--text-secondary)]">{{ item.author }}</p>
        </div>
        <span class="text-xs text-[var(--text-secondary)]">{{ formatDate(item.played_at) }}</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import type { HistoryItem, Video } from '../types'
import { useDatabase } from '../composables/useDatabase'
import { usePlayer } from '../composables/usePlayer'

const { getHistory } = useDatabase()
const { play } = usePlayer()

const history = ref<HistoryItem[]>([])
const loading = ref(true)

onMounted(async () => {
  try {
    history.value = await getHistory()
  } finally {
    loading.value = false
  }
})

const handlePlay = (item: HistoryItem) => {
  play({
    bvid: item.bvid,
    title: item.title,
    author: item.author,
    pic: item.pic,
    duration: 0,
    play: 0,
    danmaku: 0,
  })
}

const formatDate = (dateStr: string) => {
  const date = new Date(dateStr)
  const now = new Date()
  const diff = now.getTime() - date.getTime()
  const days = Math.floor(diff / (1000 * 60 * 60 * 24))

  if (days === 0) return '今天'
  if (days === 1) return '昨天'
  if (days < 7) return `${days}天前`
  return date.toLocaleDateString()
}
</script>
