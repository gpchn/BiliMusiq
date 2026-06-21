<template>
  <div class="h-full flex flex-col">
    <!-- Step 1: Input songs -->
    <div v-if="step === 1" class="flex-1 flex flex-col">
      <div class="mb-4">
        <h2 class="text-lg font-semibold mb-2">批量搜索</h2>
        <p class="text-sm text-[var(--text-secondary)]">每行一首歌，格式：<code class="bg-[var(--bg-tertiary)] px-1 rounded">歌名 - 歌手</code>，歌手可省略</p>
      </div>

      <!-- File upload -->
      <div 
        class="border-2 border-dashed border-[var(--bg-tertiary)] rounded-lg p-4 text-center hover:border-[var(--accent)] transition-colors cursor-pointer mb-3"
        @click="fileInput?.click()"
        @dragover.prevent
        @drop.prevent="handleDrop"
      >
        <p class="text-sm text-[var(--text-secondary)]">拖拽文件到这里，或点击选择 (JSON/TXT)</p>
      </div>
      <input ref="fileInput" type="file" accept=".json,.txt" class="hidden" @change="handleFileSelect" />

      <textarea
        v-model="pasteContent"
        rows="12"
        placeholder="晴天 - 周杰伦&#10;七里香 - 周杰伦&#10;夜曲 - 周杰伦&#10;稻香 - 周杰伦&#10;告白气球 - 周杰伦"
        class="flex-1 w-full px-4 py-3 bg-[var(--bg-tertiary)] rounded-lg text-[var(--text-primary)] placeholder-[var(--text-secondary)] focus:outline-none focus:ring-2 focus:ring-[var(--accent)] resize-none font-mono text-sm"
      ></textarea>

      <div class="mt-4 flex justify-end">
        <button
          @click="handleParse"
          :disabled="loading || !pasteContent.trim()"
          class="px-6 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white transition-colors disabled:opacity-50"
        >
          {{ loading ? '解析中...' : '解析歌曲' }}
        </button>
      </div>
    </div>

    <!-- Step 2: Preview -->
    <div v-else-if="step === 2" class="flex-1 flex flex-col">
      <div class="mb-4 flex items-center justify-between">
        <h2 class="text-lg font-semibold">匹配预览（{{ matchedCount }}/{{ importItems.length }} 已匹配）</h2>
        <button @click="step = 1" class="text-sm text-[var(--accent)] hover:underline">返回编辑</button>
      </div>
      
      <div class="flex-1 overflow-auto">
        <table class="w-full text-sm">
          <thead class="sticky top-0 bg-[var(--bg-secondary)]">
            <tr class="text-left text-[var(--text-secondary)]">
              <th class="pb-2">#</th>
              <th class="pb-2">原歌名</th>
              <th class="pb-2">原歌手</th>
              <th class="pb-2">匹配视频</th>
              <th class="pb-2">状态</th>
              <th class="pb-2"></th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="(item, index) in importItems" :key="index" class="border-t border-[var(--bg-tertiary)]">
              <td class="py-2 text-[var(--text-secondary)]">{{ index + 1 }}</td>
              <td class="py-2">{{ item.original_title }}</td>
              <td class="py-2 text-[var(--text-secondary)]">{{ item.original_artist }}</td>
              <td class="py-2">
                <span v-if="item.status === 'matched'" class="text-[var(--text-secondary)]">{{ item.video_title }}</span>
                <span v-else class="text-red-400">未匹配</span>
              </td>
              <td class="py-2">
                <span v-if="item.status === 'matched'" class="px-2 py-0.5 rounded text-xs bg-green-500/20 text-green-400">已匹配</span>
                <span v-else class="px-2 py-0.5 rounded text-xs bg-red-500/20 text-red-400">未匹配</span>
              </td>
              <td class="py-2">
                <button @click="removeItem(index)" class="text-[var(--text-secondary)] hover:text-red-500">
                  <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12"/>
                  </svg>
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <div class="mt-4 flex justify-between">
        <button
          @click="step = 1"
          class="px-4 py-2 rounded-lg bg-[var(--bg-tertiary)] hover:bg-[var(--text-secondary)]/20 text-[var(--text-secondary)] hover:text-white transition-colors"
        >
          上一步
        </button>
        <button
          @click="handleMatch"
          :disabled="loading || importItems.length === 0"
          class="px-6 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white transition-colors disabled:opacity-50"
        >
          {{ loading ? '匹配中...' : '选择歌单' }}
        </button>
      </div>
    </div>

    <!-- Step 3: Select playlist -->
    <div v-else-if="step === 3" class="flex-1 flex flex-col">
      <div class="mb-4 flex items-center justify-between">
        <h2 class="text-lg font-semibold">选择目标歌单</h2>
        <button @click="step = 2" class="text-sm text-[var(--accent)] hover:underline">返回</button>
      </div>
      
      <div class="space-y-2 mb-4">
        <button
          v-for="playlist in playlists"
          :key="playlist.id"
          @click="selectedPlaylistId = playlist.id"
          class="w-full px-4 py-3 rounded-lg text-left transition-colors"
          :class="selectedPlaylistId === playlist.id
            ? 'bg-[var(--accent)]/20 border border-[var(--accent)]'
            : 'bg-[var(--bg-tertiary)] hover:bg-[var(--bg-tertiary)]/80'"
        >
          {{ playlist.name }}
        </button>
      </div>
      
      <div class="flex items-center gap-2 mb-4">
        <span class="text-sm text-[var(--text-secondary)]">或创建新歌单：</span>
        <input
          v-model="newPlaylistName"
          type="text"
          placeholder="新歌单名称"
          class="flex-1 px-3 py-2 bg-[var(--bg-tertiary)] rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-[var(--accent)]"
        />
      </div>

      <div class="mt-auto flex justify-between">
        <button
          @click="step = 2"
          class="px-4 py-2 rounded-lg bg-[var(--bg-tertiary)] hover:bg-[var(--text-secondary)]/20 text-[var(--text-secondary)] hover:text-white transition-colors"
        >
          上一步
        </button>
        <button
          @click="handleImport"
          :disabled="loading || (!selectedPlaylistId && !newPlaylistName)"
          class="px-6 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white transition-colors disabled:opacity-50"
        >
          {{ loading ? '添加中...' : '确认添加' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import type { ImportItem, Playlist } from '../types'
import { useImport } from '../composables/useImport'
import { useDatabase } from '../composables/useDatabase'
import { useToast } from '../composables/useToast'

const emit = defineEmits<{
  imported: []
}>()

const { parseContent, matchSongs, importItems, loading, error } = useImport()
const { getPlaylists, createPlaylist, addToPlaylist } = useDatabase()
const toast = useToast()

const step = ref(1)
const pasteContent = ref('')
const fileInput = ref<HTMLInputElement>()
const playlists = ref<Playlist[]>([])
const selectedPlaylistId = ref<number | null>(null)
const newPlaylistName = ref('')

const matchedCount = computed(() => importItems.value.filter(i => i.status === 'matched').length)

onMounted(async () => {
  playlists.value = await getPlaylists()
})

const handleFileSelect = async (event: Event) => {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  
  const content = await file.text()
  pasteContent.value = content
  input.value = ''
}

const handleDrop = async (event: DragEvent) => {
  const file = event.dataTransfer?.files[0]
  if (!file) return
  
  const content = await file.text()
  pasteContent.value = content
}

const handleParse = async () => {
  if (!pasteContent.value.trim()) {
    toast.error('请输入歌曲列表')
    return
  }
  
  try {
    const result = await parseContent(pasteContent.value)
    if (result.songs.length === 0) {
      toast.error('未能解析出歌曲，请检查格式')
      return
    }
    step.value = 2
  } catch (e) {
    toast.error(error.value || '解析失败')
  }
}

const handleMatch = async () => {
  try {
    const songs = importItems.value.map(i => ({
      title: i.original_title,
      artist: i.original_artist,
    }))
    await matchSongs(songs)
    step.value = 3
  } catch (e) {
    toast.error(error.value || '匹配失败')
  }
}

const handleImport = async () => {
  try {
    let targetPlaylistId = selectedPlaylistId.value
    
    if (!targetPlaylistId && newPlaylistName.value) {
      targetPlaylistId = await createPlaylist(newPlaylistName.value)
    }
    
    if (!targetPlaylistId) {
      toast.error('请选择或创建歌单')
      return
    }
    
    const matchedItems = importItems.value.filter(i => i.status === 'matched')
    
    for (const item of matchedItems) {
      await addToPlaylist(targetPlaylistId, {
        bvid: item.bvid,
        title: item.video_title,
        author: item.video_author,
        pic: item.video_pic,
        duration: '',
        play: '',
        danmaku: '',
      }, item.original_title, item.original_artist)
    }
    
    toast.success(`成功添加 ${matchedItems.length} 首歌曲`)
    emit('imported')
    
    step.value = 1
    pasteContent.value = ''
    importItems.value = []
    selectedPlaylistId.value = null
    newPlaylistName.value = ''
    playlists.value = await getPlaylists()
  } catch (e) {
    toast.error('添加失败')
  }
}

const removeItem = (index: number) => {
  importItems.value.splice(index, 1)
}
</script>
