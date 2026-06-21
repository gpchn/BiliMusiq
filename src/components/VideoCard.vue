<template>
  <div
    @click="$emit('play', video)"
    @contextmenu="showContextMenu"
    class="group cursor-pointer p-3 rounded-lg hover:bg-[var(--bg-tertiary)] transition-colors"
  >
    <div class="relative aspect-video rounded-lg overflow-hidden mb-2">
      <img
        :src="imgSrc"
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

    <ContextMenu ref="contextMenu">
      <MenuItem @click="$emit('play', video)">播放</MenuItem>
      <MenuItem @click="$emit('favorite', video)">收藏</MenuItem>
      <div class="border-t border-[var(--bg-tertiary)] my-1"></div>
      <MenuItem v-for="playlist in playlists" :key="playlist.id" @click="$emit('addToPlaylist', { video, playlistId: playlist.id })">
        添加到 {{ playlist.name }}
      </MenuItem>
    </ContextMenu>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import type { Video, Playlist } from '../types'
import { useImage } from '../composables/useImage'
import { useDatabase } from '../composables/useDatabase'
import ContextMenu from './ContextMenu.vue'
import MenuItem from './MenuItem.vue'

const props = defineProps<{
  video: Video
}>()

defineEmits<{
  play: [video: Video]
  favorite: [video: Video]
  addToPlaylist: [{ video: Video; playlistId: number }]
}>()

const { loadImage } = useImage()
const { getPlaylists } = useDatabase()
const imgSrc = ref('')
const contextMenu = ref<InstanceType<typeof ContextMenu>>()
const playlists = ref<Playlist[]>([])

const loadImageSrc = async () => {
  if (props.video.pic) {
    imgSrc.value = await loadImage(props.video.pic)
  }
}

const loadPlaylists = async () => {
  playlists.value = await getPlaylists()
}

onMounted(() => {
  loadImageSrc()
  loadPlaylists()
})

watch(() => props.video.pic, loadImageSrc)

const showContextMenu = (event: MouseEvent) => {
  contextMenu.value?.show(event)
}

const formatDuration = (duration: string) => {
  if (!duration) return '0:00'
  return duration
}

const formatPlayCount = (play: string) => {
  if (!play) return '0'
  return play
}
</script>
