import { ref } from 'vue'
import type { Video, LoopMode, PlaySource } from '../types'
import { useDatabase } from './useDatabase'

const currentVideo = ref<Video | null>(null)
const isPlaying = ref(false)
const onPlayCallback = ref<((video: Video) => void) | null>(null)
const onTogglePlayCallback = ref<(() => void) | null>(null)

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

  const setOnTogglePlay = (callback: () => void) => {
    onTogglePlayCallback.value = callback
  }

  const triggerTogglePlay = () => {
    onTogglePlayCallback.value?.()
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
      currentSourceItems.value = [video]
      currentSourceIndex.value = 0
      currentSourceName.value = ''
    }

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
    isPlaying.value = true

    if (loopMode.value === 'shuffle') {
      const nextIdx = Math.floor(Math.random() * items.length)
      currentSourceIndex.value = nextIdx
      currentVideo.value = items[nextIdx]
      saveMeta(items[nextIdx])
      return
    }

    const nextIdx = currentSourceIndex.value + 1
    if (nextIdx < items.length) {
      currentSourceIndex.value = nextIdx
      currentVideo.value = items[nextIdx]
      saveMeta(items[nextIdx])
    } else if (loopMode.value === 'all') {
      currentSourceIndex.value = 0
      currentVideo.value = items[0]
      saveMeta(items[0])
    } else if (loopMode.value === 'one') {
      const cur = currentVideo.value
      if (cur) {
        currentVideo.value = null
        setTimeout(() => {
          currentVideo.value = { ...cur }
          isPlaying.value = true
        }, 0)
      }
    }
  }

  const playPrevious = () => {
    const items = currentSourceItems.value
    if (items.length === 0) return
    isPlaying.value = true

    if (loopMode.value === 'shuffle') {
      const prevIdx = Math.floor(Math.random() * items.length)
      currentSourceIndex.value = prevIdx
      currentVideo.value = items[prevIdx]
      saveMeta(items[prevIdx])
      return
    }

    const prevIdx = currentSourceIndex.value - 1
    if (prevIdx >= 0) {
      currentSourceIndex.value = prevIdx
      currentVideo.value = items[prevIdx]
      saveMeta(items[prevIdx])
    } else if (loopMode.value === 'all') {
      currentSourceIndex.value = items.length - 1
      currentVideo.value = items[items.length - 1]
      saveMeta(items[items.length - 1])
    }
  }

  const setLoopMode = (mode: LoopMode) => {
    loopMode.value = mode
  }

  const cycleLoopMode = () => {
    const modes: LoopMode[] = ['none', 'all', 'one', 'shuffle']
    const idx = modes.indexOf(loopMode.value)
    loopMode.value = modes[(idx + 1) % modes.length]
  }

  return {
    currentVideo,
    isPlaying,
    currentSourceItems,
    currentSourceIndex,
    currentSourceName,
    loopMode,
    play,
    playNext,
    playPrevious,
    setOnPlayCallback,
    setOnTogglePlay,
    triggerTogglePlay,
    setLoopMode,
    cycleLoopMode,
  }
}

function saveMeta(video: Video) {
  if (video.duration || video.play || video.danmaku) {
    const { saveVideoMeta } = useDatabase()
    saveVideoMeta(video)
  }
}
