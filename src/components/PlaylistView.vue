<template>
  <div>
    <div class="flex items-center justify-between mb-4">
      <h2 class="text-lg font-semibold">{{ playlist?.name || '歌单' }}</h2>
      <button
        v-if="playlist"
        @click="showDeleteConfirm = true"
        class="text-sm text-[var(--text-secondary)] hover:text-red-500"
      >
        删除歌单
      </button>
    </div>
    <div v-if="loading" class="text-center py-8 text-[var(--text-secondary)]">
      加载中...
    </div>
    <div v-else-if="items.length === 0" class="text-center py-8 text-[var(--text-secondary)]">
      歌单为空
    </div>
    <div v-else class="space-y-2">
      <div
        v-for="(item, index) in items"
        :key="item.id"
        class="flex items-center gap-4 p-3 rounded-lg hover:bg-[var(--bg-tertiary)] transition-colors"
      >
        <span class="text-sm text-[var(--text-secondary)] w-6">{{ index + 1 }}</span>
        <img
          :src="imageMap[item.pic] || ''"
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

    <ConfirmDialog
      v-model="showDeleteConfirm"
      title="删除播放列表"
      :message="`确定要删除播放列表「${playlist?.name}」吗？此操作不可撤销。`"
      confirmText="删除"
      @confirm="handleDeleteConfirm"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch, reactive } from 'vue'
import type { Playlist, PlaylistItem, Video } from '../types'
import { useDatabase } from '../composables/useDatabase'
import { usePlayer } from '../composables/usePlayer'
import { useImage } from '../composables/useImage'
import { useToast } from '../composables/useToast'
import ConfirmDialog from './ConfirmDialog.vue'

const props = defineProps<{
  playlistId: number | null
}>()

const emit = defineEmits<{
  deleted: []
}>()

const { getPlaylists, getPlaylistItems, removeFromPlaylist, deletePlaylist } = useDatabase()
const { play } = usePlayer()
const { loadImage } = useImage()
const toast = useToast()

const playlist = ref<Playlist | null>(null)
const items = ref<PlaylistItem[]>([])
const loading = ref(true)
const imageMap = reactive<Record<string, string>>({})
const showDeleteConfirm = ref(false)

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
    for (const item of items.value) {
      if (item.pic && !imageMap[item.pic]) {
        imageMap[item.pic] = await loadImage(item.pic)
      }
    }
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
    duration: '',
    play: '',
    danmaku: '',
  })
}

const handleRemove = async (itemId: number) => {
  await removeFromPlaylist(itemId)
  items.value = items.value.filter((i) => i.id !== itemId)
  toast.success('已从播放列表移除')
}

const handleDeleteConfirm = async () => {
  if (!props.playlistId) return
  await deletePlaylist(props.playlistId)
  toast.success('播放列表已删除')
  emit('deleted')
}
</script>
