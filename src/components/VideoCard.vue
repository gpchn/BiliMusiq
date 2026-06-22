<template>
  <div
    ref="cardRef"
    @contextmenu="showContextMenu"
    class="group cursor-pointer p-3 rounded-lg hover:bg-[var(--bg-tertiary)] transition-colors"
  >
    <div @click="$emit('play', video)" class="relative aspect-video rounded-lg overflow-hidden mb-2 bg-[var(--bg-tertiary)]">
      <div v-if="!loaded" class="absolute inset-0 flex items-center justify-center">
        <div class="w-6 h-6 border-2 border-[var(--text-secondary)] border-t-transparent rounded-full animate-spin"></div>
      </div>
      <img
        :src="imgSrc"
        :alt="video.title"
        class="w-full h-full object-cover"
        :class="{ 'opacity-0': !loaded }"
        @load="loaded = true"
      />
      <div class="absolute bottom-1 right-1 px-1.5 py-0.5 bg-black/70 text-white text-xs rounded">
        {{ formatDuration(video.duration) }}
      </div>
      <button
        @click.stop="showContextMenu"
        class="absolute top-2 right-2 w-7 h-7 rounded-full bg-black/60 flex items-center justify-center opacity-0 group-hover:opacity-100 transition-opacity hover:bg-black/80"
      >
        <font-awesome-icon :icon="['fas', 'ellipsis-vertical']" class="w-4 h-4 text-white" />
      </button>
    </div>
    <h3 @click="$emit('play', video)" class="text-sm font-medium line-clamp-2 mb-1 hover:text-[var(--accent)]">
      {{ video.title }}
    </h3>
    <div @click="$emit('play', video)" class="flex items-center text-xs text-[var(--text-secondary)]">
      <span>{{ video.author }}</span>
    </div>

    <ContextMenu ref="contextMenu">
      <MenuItem @click="$emit('play', video)">播放</MenuItem>
      <MenuItem v-if="removable" @click="$emit('remove', video)">从歌单移除</MenuItem>
      <MenuItem v-else @click="$emit('favorite', video)">收藏</MenuItem>
      <div class="border-t border-[var(--bg-tertiary)] my-1"></div>
      <MenuItem @click="showPlaylistPicker = true">添加到歌单</MenuItem>
    </ContextMenu>

    <Modal v-model="showPlaylistPicker" title="添加到歌单" size="sm">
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
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import type { Video, Playlist } from '../types'
import { useImage } from '../composables/useImage'
import { useDatabase } from '../composables/useDatabase'
import ContextMenu from './ContextMenu.vue'
import MenuItem from './MenuItem.vue'
import Modal from './Modal.vue'

const props = withDefaults(defineProps<{
  video: Video
  removable?: boolean
  favorited?: boolean
}>(), {
  removable: false,
  favorited: false,
})

const emit = defineEmits<{
  play: [video: Video]
  favorite: [video: Video]
  remove: [video: Video]
  addToPlaylist: [{ video: Video; playlistId: number }]
}>()

const { loadImage } = useImage()
const { getPlaylists } = useDatabase()
const imgSrc = ref('')
const loaded = ref(false)
const cardRef = ref<HTMLElement | null>(null)
const contextMenu = ref<InstanceType<typeof ContextMenu>>()
const showPlaylistPicker = ref(false)
const playlists = ref<Playlist[]>([])

const loadImageSrc = async () => {
  if (props.video.pic) {
    imgSrc.value = await loadImage(props.video.pic)
  }
}

const loadPlaylists = async () => {
  playlists.value = await getPlaylists()
}

let observer: IntersectionObserver | null = null

onMounted(() => {
  // Lazy load: only load image when card enters viewport (with 300px buffer)
  observer = new IntersectionObserver(
    ([entry]) => {
      if (entry.isIntersecting) {
        loadImageSrc()
        observer?.disconnect()
      }
    },
    { rootMargin: '300px' }
  )
  if (cardRef.value) observer.observe(cardRef.value)
  loadPlaylists()
})

onUnmounted(() => {
  observer?.disconnect()
})

const showContextMenu = (event: MouseEvent) => {
  contextMenu.value?.show(event)
}

const handleAddToPlaylist = (playlistId: number) => {
  showPlaylistPicker.value = false
  emit('addToPlaylist', { video: props.video, playlistId })
}

const formatDuration = (duration: string) => {
  if (!duration) return '0:00'
  const parts = duration.split(':')
  if (parts.length === 2 && parts[1].length === 1) {
    return `${parts[0]}:0${parts[1]}`
  }
  return duration
}

</script>
