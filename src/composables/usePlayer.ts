import { ref, computed } from 'vue'
import type { Video } from '../types'
import { useDatabase } from './useDatabase'

const currentVideo = ref<Video | null>(null)
const isPlaying = ref(false)
const queue = ref<Video[]>([])
const currentIndex = ref(-1)
const onPlayCallback = ref<((video: Video) => void) | null>(null)

export function usePlayer() {
  const { addHistory, addFavorite, removeFavorite, isFavorite } = useDatabase()

  const setOnPlayCallback = (callback: (video: Video) => void) => {
    onPlayCallback.value = callback
  }

  const play = async (video: Video) => {
    currentVideo.value = video
    isPlaying.value = true

    await addHistory(video)

    const existingIndex = queue.value.findIndex((v) => v.bvid === video.bvid)
    if (existingIndex === -1) {
      queue.value.push(video)
      currentIndex.value = queue.value.length - 1
    } else {
      currentIndex.value = existingIndex
    }

    if (onPlayCallback.value) {
      onPlayCallback.value(video)
    }
  }

  const playNext = () => {
    if (currentIndex.value < queue.value.length - 1) {
      currentIndex.value++
      currentVideo.value = queue.value[currentIndex.value]
    }
  }

  const playPrevious = () => {
    if (currentIndex.value > 0) {
      currentIndex.value--
      currentVideo.value = queue.value[currentIndex.value]
    }
  }

  const toggleFavorite = async () => {
    if (!currentVideo.value) return

    const favorited = await isFavorite(currentVideo.value.bvid)
    if (favorited) {
      await removeFavorite(currentVideo.value.bvid)
    } else {
      await addFavorite(currentVideo.value)
    }
  }

  const addToQueue = (video: Video) => {
    if (!queue.value.find((v) => v.bvid === video.bvid)) {
      queue.value.push(video)
    }
  }

  const removeFromQueue = (index: number) => {
    queue.value.splice(index, 1)
    if (index < currentIndex.value) {
      currentIndex.value--
    } else if (index === currentIndex.value) {
      if (currentIndex.value >= queue.value.length) {
        currentIndex.value = queue.value.length - 1
      }
      currentVideo.value = queue.value[currentIndex.value] || null
    }
  }

  const clearQueue = () => {
    queue.value = []
    currentIndex.value = -1
    currentVideo.value = null
    isPlaying.value = false
  }

  const iframeUrl = computed(() => {
    if (!currentVideo.value) return ''
    return `https://player.bilibili.com/player.html?bvid=${currentVideo.value.bvid}&autoplay=1`
  })

  return {
    currentVideo,
    isPlaying,
    queue,
    currentIndex,
    iframeUrl,
    play,
    playNext,
    playPrevious,
    toggleFavorite,
    addToQueue,
    removeFromQueue,
    clearQueue,
    setOnPlayCallback,
  }
}
