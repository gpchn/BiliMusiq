<template>
  <div class="h-full flex flex-col">
    <audio
      ref="audioRef"
      v-if="audioUrl"
      :src="audioUrl"
      class="hidden"
      autoplay
      @ended="handleAudioEnded"
      @timeupdate="handleTimeUpdate"
      @loadedmetadata="handleLoadedMeta"
      @waiting="audioLoading = true"
      @canplay="audioLoading = false"
      @error="handleAudioError"
    ></audio>

    <template v-if="currentVideo">
      <div class="flex-1 flex flex-col items-center justify-center px-6 py-4 min-h-0">
        <div class="w-full max-w-sm aspect-square rounded-2xl overflow-hidden shadow-2xl mb-6 flex-shrink-0" style="box-shadow: 0 20px 60px rgba(0,0,0,0.5);">
          <img v-if="currentImgSrc && !audioLoading" :src="currentImgSrc" :alt="currentVideo.title" class="w-full h-full object-cover" />
          <div v-else class="w-full h-full bg-[var(--bg-tertiary)]/80 flex items-center justify-center">
            <font-awesome-icon v-if="audioLoading" :icon="['fas', 'spinner']" class="w-12 h-12 text-[var(--text-secondary)] animate-spin" />
            <font-awesome-icon v-else :icon="['fas', 'music']" class="w-16 h-16 text-[var(--text-tertiary)]" />
          </div>
        </div>

        <div class="w-full max-w-sm text-center mb-4">
          <h2 class="text-lg font-semibold text-[var(--text-primary)] truncate">{{ currentVideo.title }}</h2>
          <p class="text-sm text-[var(--text-secondary)] mt-0.5">{{ currentVideo.author }}</p>
          <p v-if="currentSourceItems.length > 0" class="text-xs text-[var(--text-secondary)] mt-1">
            <template v-if="currentSourceName === '收藏'"><font-awesome-icon :icon="['fas', 'heart']" class="text-red-400/70 w-3 h-3 inline-block" /></template>
            <template v-else>{{ currentSourceName }}</template>
            {{ currentSourceIndex + 1 }} / {{ currentSourceItems.length }}
          </p>
        </div>

        <div class="w-full max-w-sm mb-4">
          <div ref="seekBarRef" class="relative h-6 flex items-center cursor-pointer group" @mousedown="startSeekDrag">
            <div class="absolute left-0 right-0 h-[3px] rounded-full bg-[var(--bg-tertiary)]"></div>
            <div class="absolute left-0 h-[3px] rounded-full bg-[var(--text-primary)]/80 group-hover:bg-[var(--accent)] transition-colors" :style="{ width: seekPercent + '%' }"></div>
            <div class="absolute w-3 h-3 rounded-full bg-white shadow-lg opacity-0 group-hover:opacity-100 transition-all scale-0 group-hover:scale-100" :style="{ left: `calc(${seekPercent}% - 6px)` }"></div>
          </div>
          <div class="flex justify-between mt-1">
            <span class="text-xs text-[var(--text-secondary)] tabular-nums">{{ fmtTime(currentTime) }}</span>
            <span class="text-xs text-[var(--text-secondary)] tabular-nums">{{ fmtTime(duration) }}</span>
          </div>
        </div>

        <div class="w-full max-w-sm flex items-center justify-center gap-3">
          <button @click="playPrevious" class="w-12 h-12 rounded-xl flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] transition-all">
            <font-awesome-icon :icon="['fas', 'backward-step']" style="font-size: 1.25rem" />
          </button>
          <button @click="handleTogglePlay" class="w-12 h-12 rounded-xl flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] transition-all" title="播放/暂停">
            <font-awesome-icon :icon="['fas', isPlaying ? 'pause' : 'play']" style="font-size: 1.5rem" class="text-[var(--text-primary)]" />
          </button>
          <button @click="playNext" class="w-12 h-12 rounded-xl flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] transition-all">
            <font-awesome-icon :icon="['fas', 'forward-step']" style="font-size: 1.25rem" />
          </button>
        </div>

        <div class="w-full max-w-sm flex items-center justify-center gap-3 mt-2">
          <button @click="cycleLoopMode" class="w-12 h-12 rounded-xl flex items-center justify-center transition-all hover:bg-[var(--bg-tertiary)]"
            :class="loopMode !== 'none' ? 'text-[var(--accent)]' : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]'">
            <font-awesome-icon v-if="loopMode === 'shuffle'" :icon="['fas', 'shuffle']" style="font-size: 1.25rem" />
            <font-awesome-icon v-else-if="loopMode === 'none'" :icon="['fas', 'ban']" style="font-size: 1.25rem" />
            <font-awesome-icon v-else-if="loopMode === 'all'" :icon="['fas', 'repeat']" style="font-size: 1.25rem" />
            <span v-else class="relative inline-flex items-center justify-center">
              <font-awesome-icon :icon="['fas', 'repeat']" style="font-size: 1.25rem" />
              <span class="absolute text-[6px] font-bold" style="top:1px">1</span>
            </span>
          </button>
          <button @click="showPlaylistModal = true" class="w-12 h-12 rounded-xl flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] transition-all" title="添加到歌单">
            <font-awesome-icon :icon="['fas', 'list']" style="font-size: 1.25rem" />
          </button>
          <button @click="handleToggleFavorite" class="w-12 h-12 rounded-xl flex items-center justify-center transition-all hover:bg-[var(--bg-tertiary)]"
            :class="isFavorited ? 'text-[var(--accent)]' : 'text-[var(--text-secondary)] hover:text-[var(--text-primary)]'">
            <font-awesome-icon :icon="['fas', 'heart']" style="font-size: 1.25rem" />
          </button>
        </div>
      </div>
    </template>

    <div v-else class="flex-1 flex items-center justify-center">
      <div class="text-center text-[var(--text-secondary)]">
        <font-awesome-icon :icon="['fas', 'play']" size="3x" class="mx-auto mb-4 opacity-50" />
        <p class="text-sm">搜索并播放音乐</p>
      </div>
    </div>
  </div>

  <Modal v-model="showPlaylistModal" title="添加到歌单" size="sm">
    <div class="space-y-1">
      <button v-for="pl in playlists" :key="pl.id"
        class="w-full px-3 py-2 rounded-lg text-left text-sm text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] transition-colors"
        @click="handleAddToPlaylist(pl.id)">{{ pl.name }}</button>
      <div v-if="playlists.length === 0" class="py-4 text-center text-sm text-[var(--text-secondary)]">暂无歌单</div>
    </div>
  </Modal>
</template>

<script setup lang="ts">
import { ref, watch, onMounted, onUnmounted, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { Playlist } from '../types'
import { usePlayer } from '../composables/usePlayer'
import { useImage } from '../composables/useImage'
import { useDatabase } from '../composables/useDatabase'
import { useToast } from '../composables/useToast'
import Modal from './Modal.vue'

const {
  currentVideo, currentSourceItems, currentSourceIndex, currentSourceName,
  loopMode, isPlaying, playNext, playPrevious, cycleLoopMode, setOnTogglePlay,
} = usePlayer()

const { loadImage } = useImage()
const { getDefaultPlaylist, isInPlaylist, getPlaylists, addToPlaylist, removeFromPlaylistByBvid } = useDatabase()
const toast = useToast()

const audioRef = ref<HTMLAudioElement>()
const currentImgSrc = ref('')
const audioUrl = ref('')
const isFavorited = ref(false)
const showPlaylistModal = ref(false)
const playlists = ref<Playlist[]>([])
const defaultPlaylistId = ref<number | null>(null)
const audioLoading = ref(false)
const audioError = ref(false)
const currentTime = ref(0)
const duration = ref(0)
const seekBarRef = ref<HTMLElement>()

const seekPercent = computed(() => {
  if (!duration.value || duration.value <= 0) return 0
  return Math.min(100, (currentTime.value / duration.value) * 100)
})

let currentBlobUrl = ''

function fmtTime(sec: number): string {
  if (!sec || !isFinite(sec)) return '0:00'
  return `${Math.floor(sec / 60)}:${Math.floor(sec % 60).toString().padStart(2, '0')}`
}

async function loadAudio() {
  const video = currentVideo.value
  if (!video) return
  if (currentBlobUrl) { URL.revokeObjectURL(currentBlobUrl); currentBlobUrl = '' }
  audioLoading.value = true
  audioError.value = false
  currentTime.value = 0
  duration.value = 0
  try {
    const qualityStr = await invoke<string | null>('get_setting', { key: 'audioQuality' })
    const quality = parseInt(qualityStr || '2')
    const buf = await invoke<number[]>('stream_audio', { bvid: video.bvid, quality })
    const blob = new Blob([new Uint8Array(buf)], { type: 'audio/mp4' })
    currentBlobUrl = URL.createObjectURL(blob)
    audioUrl.value = currentBlobUrl
  } catch (e: any) {
    audioLoading.value = false; audioError.value = true
    toast.error(typeof e === 'string' ? e : '加载音频失败')
  }
}

function updateMediaSession() {
  const video = currentVideo.value
  if (!video || !('mediaSession' in navigator)) return
  navigator.mediaSession.metadata = new MediaMetadata({
    title: video.title, artist: video.author, album: 'BiliMusiq',
    artwork: video.pic ? [{ src: video.pic, sizes: '480x360', type: 'image/jpeg' }] : [],
  })
  navigator.mediaSession.setActionHandler('play', () => audioRef.value?.play())
  navigator.mediaSession.setActionHandler('pause', () => audioRef.value?.pause())
  navigator.mediaSession.setActionHandler('previoustrack', () => playPrevious())
  navigator.mediaSession.setActionHandler('nexttrack', () => playNext())
}

const loadCurrentImage = async () => {
  if (currentVideo.value?.pic) currentImgSrc.value = await loadImage(currentVideo.value.pic)
}

const checkFavorite = async () => {
  if (currentVideo.value && defaultPlaylistId.value)
    isFavorited.value = await isInPlaylist(defaultPlaylistId.value, currentVideo.value.bvid)
}

const loadPlaylists = async () => {
  playlists.value = await getPlaylists()
  const defaultPl = await getDefaultPlaylist()
  defaultPlaylistId.value = defaultPl.id
}

function handleToggleFavorite() {
  if (!currentVideo.value || !defaultPlaylistId.value) return
  if (isFavorited.value) {
    removeFromPlaylistByBvid(defaultPlaylistId.value, currentVideo.value.bvid)
    isFavorited.value = false; toast.success('已取消收藏')
  } else {
    addToPlaylist(defaultPlaylistId.value, currentVideo.value)
    isFavorited.value = true; toast.success('已添加到收藏')
  }
}

const handleAddToPlaylist = async (playlistId: number) => {
  if (!currentVideo.value) return
  await addToPlaylist(playlistId, currentVideo.value)
  showPlaylistModal.value = false
  toast.success('已添加到歌单')
}

// === Audio events ===
function handleTogglePlay() {
  const el = audioRef.value
  if (!el) return
  if (el.paused) { el.play(); isPlaying.value = true }
  else { el.pause(); isPlaying.value = false }
}

function handleTimeUpdate() {
  const el = audioRef.value
  if (!el) return
  currentTime.value = el.currentTime
}

function handleLoadedMeta() {
  const el = audioRef.value
  if (!el) return
  duration.value = el.duration
  audioLoading.value = false
}

function handleSeek(clientX: number) {
  const el = audioRef.value; const bar = seekBarRef.value
  if (!el || !bar) return
  const rect = bar.getBoundingClientRect()
  const pct = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width))
  el.currentTime = pct * (el.duration || 0)
  currentTime.value = el.currentTime
}

function startSeekDrag(e: MouseEvent) {
  handleSeek(e.clientX)
  const onMove = (ev: MouseEvent) => handleSeek(ev.clientX)
  const onUp = () => { document.removeEventListener('mousemove', onMove); document.removeEventListener('mouseup', onUp) }
  document.addEventListener('mousemove', onMove)
  document.addEventListener('mouseup', onUp)
}

function handleAudioEnded() { isPlaying.value = false; playNext() }

function handleAudioError() {
  audioLoading.value = false; audioError.value = true
  if (audioRef.value?.error) toast.error(`播放失败: ${audioRef.value.error.message}`)
}

// === Keyboard shortcuts ===
function onKeydown(e: KeyboardEvent) {
  if (!currentVideo.value) return
  const el = audioRef.value
  if (!el) return
  switch (e.code) {
    case 'Space': e.preventDefault(); handleTogglePlay(); break
    case 'ArrowLeft': e.preventDefault(); el.currentTime = Math.max(0, el.currentTime - 5); break
    case 'ArrowRight': e.preventDefault(); el.currentTime = Math.min(el.duration || 0, el.currentTime + 5); break
  }
}

watch(() => currentVideo.value?.bvid, () => { loadAudio(); loadCurrentImage(); checkFavorite() })
watch(currentVideo, (v) => { if (v) updateMediaSession() })

onMounted(() => {
  loadAudio(); loadCurrentImage(); checkFavorite(); loadPlaylists()
  setOnTogglePlay(() => handleTogglePlay())
  window.addEventListener('keydown', onKeydown)
})
onUnmounted(() => { window.removeEventListener('keydown', onKeydown) })
</script>
