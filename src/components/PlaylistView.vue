<template>
  <div>
    <div class="flex items-center justify-between mb-4">
      <h2 class="text-lg font-semibold">{{ playlist?.name || '歌单' }}</h2>
      <div class="flex items-center gap-2">
        <button
          v-if="playlist"
          @click="handleExport"
          class="text-sm px-3 py-1.5 rounded-lg border border-[var(--border)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] transition-colors"
        >
          导出
        </button>
        <button
          v-if="playlist && !playlist.is_builtin"
          @click="showDeleteConfirm = true"
          class="text-sm px-3 py-1.5 rounded-lg border border-[var(--border)] text-[var(--text-secondary)] hover:text-red-500 hover:bg-[var(--bg-tertiary)] transition-colors"
        >
          删除
        </button>
      </div>
    </div>
    <div v-if="loading" class="text-center py-8 text-[var(--text-secondary)]">
      加载中...
    </div>
    <div v-else-if="items.length === 0" class="text-center py-8 text-[var(--text-secondary)]">
      歌单为空
    </div>
    <div v-else class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4">
      <VideoCard
        v-for="item in items"
        :key="item.bvid"
        :video="{
          bvid: item.bvid,
          title: item.title,
          author: item.author,
          pic: item.pic,
          duration: metaMap.get(item.bvid)?.duration || '',
          play: metaMap.get(item.bvid)?.play || '',
          danmaku: metaMap.get(item.bvid)?.danmaku || '',
        }"
        :removable="true"
        @play="handlePlay"
        @remove="handleRemove"
        @addToPlaylist="handleAddToPlaylist"
      />
    </div>

    <ConfirmDialog
      v-model="showDeleteConfirm"
      title="删除歌单"
      :message="`确定要删除歌单「${playlist?.name}」吗？此操作不可撤销。`"
      confirmText="删除"
      @confirm="handleDeleteConfirm"
    />
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Playlist, PlaylistItem, Video, VideoMeta } from '../types'
import { useDatabase } from '../composables/useDatabase'
import { usePlayer } from '../composables/usePlayer'
import { useToast } from '../composables/useToast'
import VideoCard from './VideoCard.vue'
import ConfirmDialog from './ConfirmDialog.vue'

const props = defineProps<{
  playlistId: number | null
}>()

const emit = defineEmits<{
  deleted: []
}>()

const { getPlaylists, getPlaylistItems, removeFromPlaylist, deletePlaylist, addToPlaylist, getVideoMetas } = useDatabase()
const { play } = usePlayer()
const toast = useToast()

const playlist = ref<Playlist | null>(null)
const items = ref<PlaylistItem[]>([])
const metaMap = ref<Map<string, VideoMeta>>(new Map())
const loading = ref(true)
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
    const bvids = items.value.map(i => i.bvid)
    if (bvids.length > 0) {
      metaMap.value = await getVideoMetas(bvids)
    }
  } finally {
    loading.value = false
  }
}

onMounted(loadData)
watch(() => props.playlistId, loadData)

const handlePlay = (video: Video) => {
  const idx = items.value.findIndex(i => i.bvid === video.bvid)
  if (idx >= 0) {
    const map = metaMap.value
    const videos: Video[] = items.value.map(i => ({
      bvid: i.bvid,
      title: i.title,
      author: i.author,
      pic: i.pic,
      duration: map.get(i.bvid)?.duration || '',
      play: map.get(i.bvid)?.play || '',
      danmaku: map.get(i.bvid)?.danmaku || '',
    }))
    play(videos[idx], {
      items: videos,
      currentIndex: idx,
      playlistId: props.playlistId ?? undefined,
      playlistName: playlist.value?.name,
    })
  }
}

const handleRemove = async (video: Video) => {
  const item = items.value.find(i => i.bvid === video.bvid)
  if (!item) return
  await removeFromPlaylist(item.id)
  items.value = items.value.filter(i => i.id !== item.id)
  toast.success('已从歌单移除')
}

const handleAddToPlaylist = async ({ video, playlistId }: { video: Video; playlistId: number }) => {
  await addToPlaylist(playlistId, video)
  toast.success('已添加到歌单')
}

const handleExport = async () => {
  if (!props.playlistId) return
  try {
    const json = await invoke<string>('export_playlist', { playlistId: props.playlistId })
    const blob = new Blob([json], { type: 'application/json' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url; a.download = `${playlist.value?.name || 'playlist'}.json`
    a.click()
    URL.revokeObjectURL(url)
    toast.success('歌单已导出')
  } catch (e: any) {
    toast.error(typeof e === 'string' ? e : '导出失败')
  }
}

const handleDeleteConfirm = async () => {
  if (!props.playlistId) return
  await deletePlaylist(props.playlistId)
  toast.success('歌单已删除')
  emit('deleted')
}
</script>
