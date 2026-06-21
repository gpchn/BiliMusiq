<template>
  <div class="h-full flex flex-col">
    <!-- Iframe always mounted, just hidden -->
    <div class="flex-1 bg-black rounded-lg overflow-hidden mb-4" :class="{ 'hidden': !isActive }">
      <iframe
        v-if="currentVideo"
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
      <!-- Video Info -->
      <div class="flex items-center gap-4">
        <img
          :src="currentImgSrc"
          :alt="currentVideo.title"
          class="w-12 h-12 rounded object-cover"
        />
        <div class="flex-1 min-w-0">
          <h3 class="text-base font-medium truncate">{{ currentVideo.title }}</h3>
          <p class="text-sm text-[var(--text-secondary)]">{{ currentVideo.author }}</p>
        </div>
        <button
          @click="handleToggleFavorite"
          class="w-8 h-8 rounded-full flex items-center justify-center transition-colors"
          :class="isFavorited ? 'text-[var(--accent)]' : 'text-[var(--text-secondary)] hover:text-[var(--accent)]'"
        >
          <svg class="w-5 h-5" :fill="isFavorited ? 'currentColor' : 'none'" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4.318 6.318a4.5 4.5 0 000 6.364L12 20.364l7.682-7.682a4.5 4.5 0 00-6.364-6.364L12 7.636l-1.136-1.136a4.5 4.5 0 00-6.364 0z"/>
          </svg>
        </button>
      </div>

      <!-- Queue -->
      <div v-if="queue.length > 1" class="mt-6">
        <h4 class="text-sm font-medium text-[var(--text-secondary)] mb-3">播放队列</h4>
        <div class="space-y-1 max-h-48 overflow-auto">
          <div
            v-for="(item, index) in queue"
            :key="item.bvid"
            @click="playFromQueue(index)"
            class="flex items-center gap-3 px-3 py-2 rounded-lg cursor-pointer transition-colors"
            :class="index === currentIndex 
              ? 'bg-[var(--accent)]/20 text-[var(--accent)]' 
              : 'hover:bg-[var(--bg-tertiary)] text-[var(--text-secondary)]'"
          >
            <span class="w-5 text-center text-xs">{{ index + 1 }}</span>
            <img
              :src="getQueueImg(item.pic)"
              :alt="item.title"
              class="w-10 h-10 rounded object-cover"
            />
            <div class="flex-1 min-w-0">
              <p class="text-sm truncate">{{ item.title }}</p>
              <p class="text-xs text-[var(--text-secondary)]">{{ item.author }}</p>
            </div>
          </div>
        </div>
      </div>
    </template>

    <!-- No video playing -->
    <div v-else-if="isActive && !currentVideo" class="flex-1 flex items-center justify-center">
      <div class="text-center text-[var(--text-secondary)]">
        <svg class="w-16 h-16 mx-auto mb-4 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z"/>
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1" d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z"/>
        </svg>
        <p>搜索并播放音乐</p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, onMounted, computed } from 'vue'
import { usePlayer } from '../composables/usePlayer'
import { useImage } from '../composables/useImage'
import { useDatabase } from '../composables/useDatabase'
import { useToast } from '../composables/useToast'

const props = defineProps<{
  isActive?: boolean
}>()

const {
  currentVideo,
  queue,
  currentIndex,
  iframeUrl,
  play,
} = usePlayer()

const { loadImage } = useImage()
const { addFavorite, removeFavorite, isFavorite } = useDatabase()
const toast = useToast()

const iframeRef = ref<HTMLIFrameElement>()
const currentImgSrc = ref('')
const queueImgCache = ref<Record<string, string>>({})
const isFavorited = ref(false)

const isActive = computed(() => props.isActive ?? true)

const loadCurrentImage = async () => {
  if (currentVideo.value?.pic) {
    currentImgSrc.value = await loadImage(currentVideo.value.pic)
  }
}

const checkFavorite = async () => {
  if (currentVideo.value) {
    isFavorited.value = await isFavorite(currentVideo.value.bvid)
  }
}

const handleToggleFavorite = async () => {
  if (!currentVideo.value) return
  if (isFavorited.value) {
    await removeFavorite(currentVideo.value.bvid)
    isFavorited.value = false
    toast.success('已取消收藏')
  } else {
    await addFavorite(currentVideo.value)
    isFavorited.value = true
    toast.success('已添加到收藏')
  }
}

const getQueueImg = (pic: string) => {
  return queueImgCache.value[pic] || pic
}

const loadQueueImages = async () => {
  for (const item of queue.value) {
    if (item.pic && !queueImgCache.value[item.pic]) {
      queueImgCache.value[item.pic] = await loadImage(item.pic)
    }
  }
}

watch(() => currentVideo.value?.pic, () => {
  loadCurrentImage()
  checkFavorite()
})

watch(queue, loadQueueImages, { deep: true })

onMounted(() => {
  loadCurrentImage()
  loadQueueImages()
  checkFavorite()
})

const playFromQueue = (index: number) => {
  const video = queue.value[index]
  if (video) {
    play(video)
  }
}
</script>
