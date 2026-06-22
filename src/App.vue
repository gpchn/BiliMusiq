<template>
  <div class="h-screen flex flex-col">
    <!-- Custom title bar -->
    <div class="h-10 flex items-center flex-shrink-0 select-none pl-4 bg-[var(--bg-secondary)]">
      <div data-tauri-drag-region class="flex-1 h-full flex items-center gap-2">
        <img src="/logo.jpg" alt="BiliMusiq" class="w-5 h-5 rounded" />
        <span class="text-sm font-semibold text-[var(--text-primary)] tracking-wide">BiliMusiq</span>
      </div>
      <div class="flex h-full items-stretch">
        <button @click="minimizeWindow" class="w-11 h-full flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[#fbbf24] transition-all rounded-none" title="最小化">
          <font-awesome-icon :icon="['fas', 'minus']" class="w-3.5 h-3.5" />
        </button>
        <button @click="toggleMaximize" class="w-11 h-full flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[#34d399] transition-all rounded-none" title="最大化">
          <font-awesome-icon :icon="['fas', isMaximized ? 'compress' : 'expand']" class="w-3.5 h-3.5" />
        </button>
        <button @click="closeWindow" class="w-11 h-full flex items-center justify-center text-[var(--text-secondary)] hover:text-white hover:bg-[#ef4444] transition-all rounded-none" title="关闭">
          <font-awesome-icon :icon="['fas', 'xmark']" class="w-3.5 h-3.5" />
        </button>
      </div>
    </div>
    <div class="flex flex-1 overflow-hidden relative">
    <Sidebar
      :activeView="activeView"
      :playlists="playlists"
      :selectedPlaylistId="selectedPlaylistId"
      :defaultPlaylist="defaultPlaylist"
      @navigate="handleNavigate"
      @createPlaylist="showCreateCollection = true"
      @selectPlaylist="handleSelectPlaylist"
    />
    <main class="flex-1 flex flex-col overflow-hidden relative">
      <SearchBar v-if="activeView === 'search'" />
      <div class="flex-1 overflow-auto p-4">
        <SearchResults v-if="activeView === 'search'" />
        <HistoryView v-else-if="activeView === 'history'" />
        <BatchSearchView v-else-if="activeView === 'batch'" />
        <PlaylistView
          v-else-if="activeView === 'playlist' && selectedPlaylistId"
          :playlistId="selectedPlaylistId"
          @deleted="handlePlaylistDeleted"
        />
        <AboutView v-else-if="activeView === 'about'" />
        <SettingsView v-else-if="activeView === 'settings'" />
      </div>

      <!-- Player View - absolute positioned, hidden when not active -->
      <div
        v-show="activeView === 'player'"
        class="absolute inset-0 bg-[var(--bg-primary)] z-10 p-4 flex flex-col"
      >
        <PlayerView :isActive="activeView === 'player'" />
      </div>
    </main>

    <ToastContainer />

    <InputModal
      v-model="showCreateCollection"
      title="新建歌单"
      placeholder="输入歌单名称..."
      @confirm="handleCreateCollectionConfirm"
    />
  </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import type { Playlist } from './types'
import { useDatabase } from './composables/useDatabase'
import { usePlayer } from './composables/usePlayer'
import Sidebar from './components/Sidebar.vue'
import SearchBar from './components/SearchBar.vue'
import SearchResults from './components/SearchResults.vue'
import HistoryView from './components/HistoryView.vue'
import PlaylistView from './components/PlaylistView.vue'
import BatchSearchView from './components/BatchSearchView.vue'
import PlayerView from './components/PlayerView.vue'
import AboutView from './components/AboutView.vue'
import SettingsView from './components/SettingsView.vue'
import InputModal from './components/InputModal.vue'
import ToastContainer from './components/ToastContainer.vue'
import { useToast } from './composables/useToast'

const { getPlaylists, createPlaylist, getDefaultPlaylist } = useDatabase()
const { setOnPlayCallback } = usePlayer()
const toast = useToast()

const activeView = ref('search')
const playlists = ref<Playlist[]>([])
const defaultPlaylist = ref<Playlist | null>(null)
const selectedPlaylistId = ref<number | null>(null)
const showCreateCollection = ref(false)

const loadPlaylists = async () => {
  playlists.value = await getPlaylists()
}

onMounted(async () => {
  // Apply saved theme
  try {
    const theme = await invoke<string | null>('get_setting', { key: 'theme' })
    if (theme === 'dark' || (!theme && window.matchMedia('(prefers-color-scheme: dark)').matches)) {
      document.documentElement.classList.add('dark')
    }
  } catch {}

  defaultPlaylist.value = await getDefaultPlaylist()
  loadPlaylists()
  setOnPlayCallback(() => {
    activeView.value = 'player'
  })

  // Tray events
  listen('tray:playpause', () => {
    usePlayer().triggerTogglePlay()
  })
  listen('tray:next', () => {
    usePlayer().playNext()
  })
  listen('tray:prev', () => {
    usePlayer().playPrevious()
  })
})

const appWindow = getCurrentWindow()
const isMaximized = ref(false)

appWindow.isMaximized().then(m => isMaximized.value = m).catch(() => {})
window.addEventListener('resize', () => {
  appWindow.isMaximized().then(m => isMaximized.value = m).catch(() => {})
})

const minimizeWindow = () => { appWindow.minimize() }
const toggleMaximize = () => {
  appWindow.toggleMaximize()
  isMaximized.value = !isMaximized.value
}
const closeWindow = () => { appWindow.close() }

const handleNavigate = (view: string) => {
  activeView.value = view
  selectedPlaylistId.value = null
}

const handleCreateCollectionConfirm = async (name: string) => {
  await createPlaylist(name)
  await loadPlaylists()
  toast.success('歌单已创建')
}

const handleSelectPlaylist = (id: number) => {
  selectedPlaylistId.value = id
  activeView.value = 'playlist'
}

const handlePlaylistDeleted = async () => {
  selectedPlaylistId.value = null
  activeView.value = 'search'
  await loadPlaylists()
}
</script>
