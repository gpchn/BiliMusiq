<template>
  <div
    v-if="currentVideo"
    class="h-24 bg-[var(--bg-secondary)] border-t border-[var(--bg-tertiary)] flex items-center px-4 gap-4"
  >
    <!-- Video Info -->
    <div class="flex items-center gap-3 w-64">
      <img
        :src="currentVideo.pic"
        :alt="currentVideo.title"
        class="w-14 h-14 rounded object-cover"
      />
      <div class="flex-1 min-w-0">
        <h4 class="text-sm font-medium truncate">{{ currentVideo.title }}</h4>
        <p class="text-xs text-[var(--text-secondary)] truncate">{{ currentVideo.author }}</p>
      </div>
    </div>

    <!-- Controls -->
    <div class="flex items-center gap-4">
      <button
        @click="playPrevious"
        :disabled="currentIndex <= 0"
        class="text-[var(--text-secondary)] hover:text-white disabled:opacity-30"
      >
        <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
          <path d="M6 6h2v12H6zm3.5 6l8.5 6V6z"/>
        </svg>
      </button>

      <button
        @click="togglePlay"
        class="w-10 h-10 rounded-full bg-[var(--accent)] hover:bg-[var(--accent-hover)] flex items-center justify-center text-white"
      >
        <svg v-if="isPlaying" class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
          <path d="M6 19h4V5H6v14zm8-14v14h4V5h-4z"/>
        </svg>
        <svg v-else class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
          <path d="M8 5v14l11-7z"/>
        </svg>
      </button>

      <button
        @click="playNext"
        :disabled="currentIndex >= queue.length - 1"
        class="text-[var(--text-secondary)] hover:text-white disabled:opacity-30"
      >
        <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
          <path d="M6 18l8.5-6L6 6v12zM16 6v12h2V6h-2z"/>
        </svg>
      </button>
    </div>

    <!-- Favorite -->
    <button
      @click="toggleFavorite"
      class="text-[var(--text-secondary)] hover:text-[var(--accent)]"
    >
      <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
        <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
      </svg>
    </button>

    <!-- Hidden iframe for playback -->
    <iframe
      v-if="iframeUrl"
      :src="iframeUrl"
      class="hidden"
      allowfullscreen
    ></iframe>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { usePlayer } from '../composables/usePlayer'

const {
  currentVideo,
  isPlaying,
  queue,
  currentIndex,
  iframeUrl,
  playNext,
  playPrevious,
  toggleFavorite,
} = usePlayer()

const playing = ref(true)

const togglePlay = () => {
  playing.value = !playing.value
}
</script>
