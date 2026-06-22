<template>
  <div class="h-full flex flex-col">
    <!-- Iframe always mounted when video is playing -->
    <div v-if="currentVideo" class="flex-1 bg-black rounded-lg overflow-hidden mb-4">
      <iframe
        ref="iframeRef"
        :src="iframeUrl"
        class="w-full h-full"
        scrolling="no"
        border="0"
        frameborder="no"
        framespacing="0"
        allowfullscreen="true"
      ></iframe>
    </div>

    <!-- Player UI only shown when active -->
    <template v-if="isActive && currentVideo">
      <!-- Video Info + Source indicator -->
      <div class="flex items-center gap-4">
        <img
          :src="currentImgSrc"
          :alt="currentVideo.title"
          class="w-12 h-12 rounded object-cover flex-shrink-0"
        />
        <div class="flex-1 min-w-0">
          <h3 class="text-base font-medium truncate">{{ currentVideo.title }}</h3>
          <p class="text-sm text-[var(--text-secondary)]">
            {{ currentVideo.author }}
            <span v-if="currentSourceItems.length > 0" class="text-xs ml-2">
              <template v-if="currentSourceName === '收藏'">
                <font-awesome-icon :icon="['fas', 'heart']" class="text-red-400 w-3 h-3 inline-block align-text-top" />
              </template>
              <template v-else>{{ currentSourceName }}</template>
              · {{ currentSourceIndex + 1 }} / {{ currentSourceItems.length }}
            </span>
          </p>
        </div>
        <div class="flex items-center gap-2">
          <!-- Add to playlist -->
          <button
            @click="showPlaylistModal = true"
            class="w-8 h-8 rounded-full flex items-center justify-center text-[var(--text-secondary)] hover:text-white transition-colors"
            title="添加到歌单"
          >
            <font-awesome-icon :icon="['fas', 'circle-plus']" class="w-5 h-5" />
          </button>
          <!-- Favorite -->
          <button
            @click="handleToggleFavorite"
            class="w-8 h-8 rounded-full flex items-center justify-center transition-colors"
            :class="isFavorited ? 'text-[var(--accent)]' : 'text-[var(--text-secondary)] hover:text-[var(--accent)]'"
          >
            <font-awesome-icon :icon="['fas', 'heart']" :class="{ 'text-[var(--accent)]': isFavorited }" class="w-5 h-5" />
          </button>
          <!-- Loop mode -->
          <button
            @click="handleCycleLoop"
            class="w-8 h-8 rounded-full flex items-center justify-center transition-colors"
            :class="loopMode === 'none' ? 'text-[var(--text-secondary)]' : 'text-[var(--accent)]'"
            :title="loopModeLabel"
          >
            <template v-if="loopMode === 'none'">
              <font-awesome-icon :icon="['fas', 'ban']" class="w-5 h-5" />
            </template>
            <template v-else-if="loopMode === 'all'">
              <font-awesome-icon :icon="['fas', 'repeat']" class="w-5 h-5" />
            </template>
            <template v-else>
              <span class="relative inline-flex items-center justify-center">
                <font-awesome-icon :icon="['fas', 'repeat']" class="w-5 h-5" />
                <span class="absolute text-[8px] font-bold" style="top:1px">1</span>
              </span>
            </template>
          </button>
        </div>
      </div>

    </template>

    <!-- No video playing -->
    <div v-else-if="isActive && !currentVideo" class="flex-1 flex items-center justify-center">
      <div class="text-center text-[var(--text-secondary)]">
        <font-awesome-icon :icon="['fas', 'play']" size="3x" class="mx-auto mb-4 opacity-50" />
        <p>搜索并播放音乐</p>
      </div>
    </div>
  </div>
  <!-- Add to playlist modal -->
  <Modal v-model="showPlaylistModal" title="添加到歌单" size="sm">
    <div class="space-y-2">
      <button
        v-for="pl in playlists"
        :key="pl.id"
        class="w-full px-4 py-3 rounded-lg text-left text-sm hover:bg-[var(--bg-tertiary)] transition-colors"
        @click="handleAddToPlaylist(pl.id)"
      >
        {{ pl.name }}
      </button>
      <div v-if="playlists.length === 0" class="py-4 text-center text-sm text-[var(--text-secondary)]">
        暂无歌单
      </div>
    </div>
  </Modal>
</template>

<script setup lang="ts">
import { ref, watch, onMounted, onUnmounted, computed } from 'vue'
import type { Playlist, LoopMode } from '../types'
import { usePlayer } from '../composables/usePlayer'
import { useImage } from '../composables/useImage'
import { useDatabase } from '../composables/useDatabase'
import { useToast } from '../composables/useToast'
import Modal from './Modal.vue'

const props = defineProps<{
  isActive?: boolean
}>()

const {
  currentVideo,
  currentSourceItems,
  currentSourceIndex,
  currentSourceName,
  loopMode,
  iframeUrl,
  cycleLoopMode,
} = usePlayer()

const { loadImage } = useImage()
const { getDefaultPlaylist, isInPlaylist, getPlaylists, addToPlaylist, removeFromPlaylistByBvid } = useDatabase()
const toast = useToast()

const iframeRef = ref<HTMLIFrameElement>()
const currentImgSrc = ref('')
const isFavorited = ref(false)
const showPlaylistModal = ref(false)
const playlists = ref<Playlist[]>([])
const defaultPlaylistId = ref<number | null>(null)

const isActive = computed(() => props.isActive ?? true)

const loopModeLabel = computed(() => {
  switch (loopMode.value) {
    case 'none': return '不循环'
    case 'all': return '列表循环'
    case 'one': return '单曲循环'
  }
})

const loadCurrentImage = async () => {
  if (currentVideo.value?.pic) {
    currentImgSrc.value = await loadImage(currentVideo.value.pic)
  }
}

const checkFavorite = async () => {
  if (currentVideo.value && defaultPlaylistId.value) {
    isFavorited.value = await isInPlaylist(defaultPlaylistId.value, currentVideo.value.bvid)
  }
}

const loadPlaylists = async () => {
  playlists.value = await getPlaylists()
  const defaultPl = await getDefaultPlaylist()
  defaultPlaylistId.value = defaultPl.id
}

const handleToggleFavorite = async () => {
  if (!currentVideo.value || !defaultPlaylistId.value) return
  if (isFavorited.value) {
    await removeFromPlaylistByBvid(defaultPlaylistId.value, currentVideo.value.bvid)
    isFavorited.value = false
    toast.success('已取消收藏')
  } else {
    await addToPlaylist(defaultPlaylistId.value, currentVideo.value)
    isFavorited.value = true
    toast.success('已添加到收藏')
  }
}

const handleAddToPlaylist = async (playlistId: number) => {
  if (!currentVideo.value) return
  await addToPlaylist(playlistId, currentVideo.value)
  showPlaylistModal.value = false
  toast.success('已添加到歌单')
}

const handleCycleLoop = () => {
  cycleLoopMode()
  const labels: Record<LoopMode, string> = { none: '不循环', all: '列表循环', one: '单曲循环' }
  toast.success(labels[loopMode.value])
}

// === Auto-next via timer fallback (Bilibili iframe sends no postMessage signals) ===
// Uses video.duration to schedule next track. If user pauses, next track starts
// when the timer fires — this is a known limitation of the iframe-only approach.
const handlePlayerMessage = (_event: MessageEvent) => {
  // Bilibili iframe does not emit ended/pause/play signals — no-op kept for
  // forward compatibility if Bilibili adds postMessage support in the future.
}

watch(() => currentVideo.value?.pic, () => {
  loadCurrentImage()
  checkFavorite()
})

onMounted(() => {
  loadCurrentImage()
  checkFavorite()
  loadPlaylists()
  window.addEventListener('message', handlePlayerMessage)
})

onUnmounted(() => {
  window.removeEventListener('message', handlePlayerMessage)
})
</script>
