<template>
  <div
    @click="$emit('play', video)"
    class="group cursor-pointer p-3 rounded-lg hover:bg-[var(--bg-tertiary)] transition-colors"
  >
    <div class="relative aspect-video rounded-lg overflow-hidden mb-2">
      <img
        :src="video.pic"
        :alt="video.title"
        class="w-full h-full object-cover"
      />
      <div class="absolute bottom-1 right-1 px-1.5 py-0.5 bg-black/70 text-white text-xs rounded">
        {{ formatDuration(video.duration) }}
      </div>
    </div>
    <h3 class="text-sm font-medium line-clamp-2 mb-1 group-hover:text-[var(--accent)]">
      {{ video.title }}
    </h3>
    <div class="flex items-center justify-between text-xs text-[var(--text-secondary)]">
      <span>{{ video.author }}</span>
      <span>{{ formatPlayCount(video.play) }}播放</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Video } from '../types'

defineProps<{
  video: Video
}>()

defineEmits<{
  play: [video: Video]
}>()

const formatDuration = (seconds: number) => {
  const mins = Math.floor(seconds / 60)
  const secs = seconds % 60
  return `${mins}:${secs.toString().padStart(2, '0')}`
}

const formatPlayCount = (count: number) => {
  if (count >= 10000) {
    return `${(count / 10000).toFixed(1)}万`
  }
  return count.toString()
}
</script>
