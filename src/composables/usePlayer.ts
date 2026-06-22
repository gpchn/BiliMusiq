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

export function usePlayer() {
  const { addHistory, saveVideoMeta } = useDatabase()

  const setOnPlayCallback = (callback: (video: Video) => void) => {
    onPlayCallback.value = callback
  }

  const play = async (video: Video, source?: PlaySource) => {
    currentVideo.value = video
    isPlaying.value = true

    await addHistory(video)

    if (source) {
      currentSourceItems.value = source.items
      currentSourceIndex.value = source.currentIndex
      currentSourceName.value = source.playlistName || ''
    } else {
      currentSourceItems.value = []
      currentSourceIndex.value = -1
      currentSourceName.value = ''
    }

    // cache metadata
    if (video.duration || video.play || video.danmaku) {
      saveVideoMeta(video)
    }

    if (onPlayCallback.value) {
      onPlayCallback.value(video)
    }
  }

  const playNext = () => {
    const items = currentSourceItems.value
    if (items.length === 0) return

    const nextIdx = currentSourceIndex.value + 1
    if (nextIdx < items.length) {
      currentSourceIndex.value = nextIdx
      currentVideo.value = items[nextIdx]
      isPlaying.value = true
      saveVideoMeta(items[nextIdx])
    } else if (loopMode.value === 'all') {
      // restart from beginning
      currentSourceIndex.value = 0
      currentVideo.value = items[0]
      isPlaying.value = true
      saveVideoMeta(items[0])
    } else if (loopMode.value === 'one') {
      // replay current — reassign to trigger iframe reload
      const cur = currentVideo.value
      if (cur) {
        currentVideo.value = null
        // Use next tick to reset
        setTimeout(() => {
          currentVideo.value = { ...cur }
          isPlaying.value = true
        }, 0)
      }
    }
    // loopMode === 'none' with no next item → stop
  }

  const playPrevious = () => {
    const items = currentSourceItems.value
    if (items.length === 0) return

    const prevIdx = currentSourceIndex.value - 1
    if (prevIdx >= 0) {
      currentSourceIndex.value = prevIdx
      currentVideo.value = items[prevIdx]
      isPlaying.value = true
      saveVideoMeta(items[prevIdx])
    } else if (loopMode.value === 'all') {
      currentSourceIndex.value = items.length - 1
      currentVideo.value = items[items.length - 1]
      isPlaying.value = true
      saveVideoMeta(items[items.length - 1])
    }
  }

  const setLoopMode = (mode: LoopMode) => {
    loopMode.value = mode
  }

  const cycleLoopMode = () => {
    const modes: LoopMode[] = ['none', 'all', 'one']
    const idx = modes.indexOf(loopMode.value)
    loopMode.value = modes[(idx + 1) % modes.length]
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
    playNext,
    playPrevious,
    setOnPlayCallback,
    setLoopMode,
    cycleLoopMode,
  }
}
