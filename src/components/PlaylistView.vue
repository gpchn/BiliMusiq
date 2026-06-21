<template>
  <div>
    <div class="flex items-center justify-between mb-4">
      <h2 class="text-lg font-semibold">{{ playlist?.name || '播放列表' }}</h2>
      <button
        v-if="playlist"
        @click="handleDelete"
        class="text-sm text-[var(--text-secondary)] hover:text-red-500"
      >
        删除列表
      </button>
    </div>
    <div v-if="loading" class="text-center py-8 text-[var(--text-secondary)]">
      加载中...
    </div>
    <div v-else-if="items.length === 0" class="text-center py-8 text-[var(--text-secondary)]">
      播放列表为空
    </div>
    <div v-else class="space-y-2">
      <div
        v-for="(item, index) in items"
        :key="item.id"
        class="flex items-center gap-4 p-3 rounded-lg hover:bg-[var(--bg-tertiary)] transition-colors"
      >
        <span class="text-sm text-[var(--text-secondary)] w-6">{{ index + 1 }}</span>
        <img
          :src="item.pic"
          :alt="item.title"
          class="w-20 h-12 object-cover rounded cursor-pointer"
          @click="handlePlay(item)"
        />
        <div class="flex-1 min-w-0">
          <h4 class="text-sm font-medium truncate cursor-pointer hover:text-[var(--accent)]" @click="handlePlay(item)">
            {{ item.title }}
          </h4>
          <p class="text-xs text-[var(--text-secondary)]">{{ item.author }}</p>
        </div>
        <button
          @click="handleRemove(item.id)"
          class="text-[var(--text-secondary)] hover:text-red-500"
        >
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
          </svg>
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import type { Playlist, PlaylistItem, Video } from '../types'
import { useDatabase } from '../composables/useDatabase'
import { usePlayer } from '../composables/usePlayer'

const props = defineProps<{
  playlistId: number | null
}>()

const emit = defineEmits<{
  deleted: []
}>()

const { getPlaylists, getPlaylistItems, removeFromPlaylist, deletePlaylist } = useDatabase()
const { play } = usePlayer()

const playlist = ref<Playlist | null>(null)
const items = ref<PlaylistItem[]>([])
const loading = ref(true)

const loadData = async () => {
  if (!props.playlistId) {
    loading.value = false
    return
  }

  loading.value = true
  try {
    const playlists = await getPlaylists()
    playlist.value = playlists.find((p) => p.id === props.playlistId) || null
    items.value = await getPlaylistItems(props.playlistId)
  } finally {
    loading.value = false
  }
}

onMounted(loadData)
watch(() => props.playlistId, loadData)

const handlePlay = (item: PlaylistItem) => {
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

const handleRemove = async (itemId: number) => {
  await removeFromPlaylist(itemId)
  items.value = items.value.filter((i) => i.id !== itemId)
}

const handleDelete = async () => {
  if (!props.playlistId) return
  if (confirm('确定要删除这个播放列表吗？')) {
    await deletePlaylist(props.playlistId)
    emit('deleted')
  }
}
</script>
