<template>
  <div>
    <div class="flex items-center justify-between mb-4">
      <h2 class="text-lg font-semibold">播放历史</h2>
      <button
        v-if="history.length > 0"
        @click="handleClearHistory"
        class="text-sm text-[var(--text-secondary)] hover:text-red-500"
      >
        清空历史
      </button>
    </div>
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
        @contextmenu="(e: MouseEvent) => showContextMenu(e, item)"
        class="group flex items-center gap-4 p-3 rounded-lg hover:bg-[var(--bg-tertiary)] cursor-pointer transition-colors"
      >
        <img
          :src="imageMap[item.pic] || ''"
          :alt="item.title"
          class="w-20 h-12 object-cover rounded"
  
        />
        <div class="flex-1 min-w-0">
          <h4 class="text-sm font-medium truncate">{{ item.title }}</h4>
          <p class="text-xs text-[var(--text-secondary)]">{{ item.author }}</p>
        </div>
        <span class="text-xs text-[var(--text-secondary)]">{{ formatDate(item.played_at) }}</span>
        <button
          @click.stop="handleDelete(item)"
          class="opacity-0 group-hover:opacity-100 text-[var(--text-secondary)] hover:text-red-500 transition-opacity"
        >
          <font-awesome-icon :icon="['fas', 'xmark']" class="w-4 h-4" />
        </button>
      </div>
    </div>

    <ContextMenu ref="contextMenu">
      <MenuItem @click="handlePlay(contextMenuItem!)">播放</MenuItem>
      <MenuItem @click="handleFavorite(contextMenuItem!)">收藏</MenuItem>
      <div class="border-t border-[var(--bg-tertiary)] my-1"></div>
      <MenuItem v-for="playlist in playlists" :key="playlist.id" @click="handleAddToPlaylist(contextMenuItem!, playlist.id)">
        添加到 {{ playlist.name }}
      </MenuItem>
      <div class="border-t border-[var(--bg-tertiary)] my-1"></div>
      <MenuItem @click="handleDelete(contextMenuItem!)" :danger="true">删除记录</MenuItem>
    </ContextMenu>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, reactive } from 'vue'
import type { HistoryItem, Playlist, VideoMeta } from '../types'
import { useDatabase } from '../composables/useDatabase'
import { usePlayer } from '../composables/usePlayer'
import { useImage } from '../composables/useImage'
import { useToast } from '../composables/useToast'
import ContextMenu from './ContextMenu.vue'
import MenuItem from './MenuItem.vue'

const { getHistory, deleteHistoryItem, clearHistory, getPlaylists, addToPlaylist, getVideoMetas, getDefaultPlaylist } = useDatabase()
const { play } = usePlayer()
const { prefetchImage } = useImage()
const toast = useToast()

const history = ref<HistoryItem[]>([])
const metaMap = ref<Map<string, VideoMeta>>(new Map())
const playlists = ref<Playlist[]>([])
const loading = ref(true)
const imageMap = reactive<Record<string, string>>({})
const contextMenu = ref<InstanceType<typeof ContextMenu>>()
const contextMenuItem = ref<HistoryItem | null>(null)

onMounted(async () => {
  try {
    history.value = await getHistory()
    const bvids = history.value.map(h => h.bvid)
    if (bvids.length > 0) {
      metaMap.value = await getVideoMetas(bvids)
    }
    playlists.value = await getPlaylists()
    for (const item of history.value) {
      if (item.pic && !imageMap[item.pic]) {
        imageMap[item.pic] = `http://bili-img.localhost/${encodeURIComponent(item.pic)}`
        prefetchImage(item.pic)
      }
    }
  } finally {
    loading.value = false
  }
})

const showContextMenu = (event: MouseEvent, item: HistoryItem) => {
  contextMenuItem.value = item
  contextMenu.value?.show(event)
}

const handlePlay = (item: HistoryItem) => {
  play({
    bvid: item.bvid,
    title: item.title,
    author: item.author,
    pic: item.pic,
    duration: '',
    play: '',
    danmaku: '',
  })
}

const handleFavorite = async (item: HistoryItem) => {
  const m = metaMap.value.get(item.bvid)
  const defaultPl = await getDefaultPlaylist()
  await addToPlaylist(defaultPl.id, {
    bvid: item.bvid,
    title: item.title,
    author: item.author,
    pic: item.pic,
    duration: m?.duration || '',
    play: m?.play || '',
    danmaku: m?.danmaku || '',
  })
  toast.success('已添加到收藏')
}

const handleAddToPlaylist = async (item: HistoryItem, playlistId: number) => {
  const m = metaMap.value.get(item.bvid)
  await addToPlaylist(playlistId, {
    bvid: item.bvid,
    title: item.title,
    author: item.author,
    pic: item.pic,
    duration: m?.duration || '',
    play: m?.play || '',
    danmaku: m?.danmaku || '',
  })
  toast.success('已添加到歌单')
}

const handleDelete = async (item: HistoryItem) => {
  await deleteHistoryItem(item.bvid)
  history.value = history.value.filter(h => h.bvid !== item.bvid)
  toast.success('已删除')
}

const handleClearHistory = async () => {
  await clearHistory()
  history.value = []
  toast.success('历史已清空')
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
