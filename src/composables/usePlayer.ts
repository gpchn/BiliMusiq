import { ref, computed } from 'vue'
import type { Video, LoopMode, PlaySource } from '../types'
import { useDatabase } from './useDatabase'

const currentVideo = ref<Video | null>(null)
const isPlaying = ref(false)
const onPlayCallback = ref<((video: Video) => void) | null>(null)

/** Source items when playing from a playlist — acts as the play queue */
const currentSourceItems = ref<Video[]>([])
const currentSourceIndex = ref(-1)
const currentSourceName = ref('')

const loopMode = ref<LoopMode>('none')

/** Fallback timer: auto-next if iframe postMessage fails */
let fallbackTimer: ReturnType<typeof setTimeout> | null = null

// ── Fallback timer (module-level, no `this` issues) ──

function parseDuration(dur: string): number {
  if (!dur) return 0
  const parts = dur.split(':').map(Number)
  if (parts.length === 2) return parts[0] * 60 + parts[1]
  if (parts.length === 3) return parts[0] * 3600 + parts[1] * 60 + parts[2]
  return 0
}

function clearPlayFallback() {
  if (fallbackTimer !== null) {
    clearTimeout(fallbackTimer)
    fallbackTimer = null
  }
}

function schedulePlayFallback(video: Video) {
  clearPlayFallback()
  const secs = parseDuration(video.duration)
  if (secs <= 0) return
  fallbackTimer = setTimeout(playNextImpl, (secs + 3) * 1000)
}

// ── Core playback logic (module-level, shared by user actions + fallback) ──

function playNextImpl() {
  clearPlayFallback()
  const items = currentSourceItems.value
  if (items.length === 0) return

  const nextIdx = currentSourceIndex.value + 1
  if (nextIdx < items.length) {
    currentSourceIndex.value = nextIdx
    currentVideo.value = items[nextIdx]
    isPlaying.value = true
    saveMeta(items[nextIdx])
    schedulePlayFallback(items[nextIdx])
  } else if (loopMode.value === 'all') {
    currentSourceIndex.value = 0
    currentVideo.value = items[0]
    isPlaying.value = true
    saveMeta(items[0])
    schedulePlayFallback(items[0])
  } else if (loopMode.value === 'one') {
    const cur = currentVideo.value
    if (cur) {
      currentVideo.value = null
      setTimeout(() => {
        currentVideo.value = { ...cur }
        isPlaying.value = true
        schedulePlayFallback(cur)
      }, 0)
    }
  }
}

function playPrevImpl() {
  clearPlayFallback()
  const items = currentSourceItems.value
  if (items.length === 0) return

  const prevIdx = currentSourceIndex.value - 1
  if (prevIdx >= 0) {
    currentSourceIndex.value = prevIdx
    currentVideo.value = items[prevIdx]
    isPlaying.value = true
    saveMeta(items[prevIdx])
    schedulePlayFallback(items[prevIdx])
  } else if (loopMode.value === 'all') {
    currentSourceIndex.value = items.length - 1
    currentVideo.value = items[items.length - 1]
    isPlaying.value = true
    saveMeta(items[items.length - 1])
    schedulePlayFallback(items[items.length - 1])
  }
}

function saveMeta(video: Video) {
  if (video.duration || video.play || video.danmaku) {
    const { saveVideoMeta } = useDatabase()
    saveVideoMeta(video)
  }
}

// ── Composable ──

export function usePlayer() {
  const { addHistory, saveVideoMeta } = useDatabase()

  const setOnPlayCallback = (callback: (video: Video) => void) => {
    onPlayCallback.value = callback
  }

  const play = async (video: Video, source?: PlaySource) => {
    clearPlayFallback()
    currentVideo.value = video
    isPlaying.value = true

    await addHistory(video)

    if (source) {
      currentSourceItems.value = source.items
      currentSourceIndex.value = source.currentIndex
      currentSourceName.value = source.playlistName || ''
    } else {
      // Single play: create a single-item queue so playNext works
      currentSourceItems.value = [video]
      currentSourceIndex.value = 0
      currentSourceName.value = ''
    }

    // cache metadata
    if (video.duration || video.play || video.danmaku) {
      saveVideoMeta(video)
    }

    // Schedule fallback timer for auto-next (in case iframe postMessage fails)
    schedulePlayFallback(video)

    if (onPlayCallback.value) {
      onPlayCallback.value(video)
    }
  }

  const iframeUrl = computed(() => {
    if (!currentVideo.value) return ''
    return `https://player.bilibili.com/player.html?bvid=${currentVideo.value.bvid}&autoplay=1`
  })

  return {
    currentVideo,
    isPlaying,
    currentSourceItems,
    currentSourceIndex,
    currentSourceName,
    loopMode,
    iframeUrl,
    play,
    playNext: playNextImpl,
    playPrevious: playPrevImpl,
    clearPlayFallback,
    scheduleFallback: schedulePlayFallback,
    setOnPlayCallback,
    setLoopMode: (mode: LoopMode) => { loopMode.value = mode },
    cycleLoopMode: () => {
      const modes: LoopMode[] = ['none', 'all', 'one']
      const idx = modes.indexOf(loopMode.value)
      loopMode.value = modes[(idx + 1) % modes.length]
    },
  }
}
