<template>
  <div class="h-screen flex">
    <Sidebar
      :activeView="activeView"
      :playlists="playlists"
      :selectedPlaylistId="selectedPlaylistId"
      @navigate="handleNavigate"
      @createPlaylist="showCreateCollection = true"
      @selectPlaylist="handleSelectPlaylist"
    />
    <main class="flex-1 flex flex-col overflow-hidden">
      <SearchBar v-if="activeView === 'search'" />
      <div class="flex-1 overflow-auto p-4">
        <PlayerView :isActive="activeView === 'player'" />
        <SearchResults v-if="activeView === 'search'" />
        <FavoritesView v-else-if="activeView === 'favorites'" />
        <HistoryView v-else-if="activeView === 'history'" />
        <BatchSearchView v-else-if="activeView === 'batch'" />
        <PlaylistView
          v-else-if="activeView === 'playlist' && selectedPlaylistId"
          :playlistId="selectedPlaylistId"
          @deleted="handlePlaylistDeleted"
        />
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
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import type { Playlist } from './types'
import { useDatabase } from './composables/useDatabase'
import { usePlayer } from './composables/usePlayer'
import Sidebar from './components/Sidebar.vue'
import SearchBar from './components/SearchBar.vue'
import SearchResults from './components/SearchResults.vue'
import FavoritesView from './components/FavoritesView.vue'
import HistoryView from './components/HistoryView.vue'
import PlaylistView from './components/PlaylistView.vue'
import BatchSearchView from './components/BatchSearchView.vue'
import PlayerView from './components/PlayerView.vue'
import InputModal from './components/InputModal.vue'
import ToastContainer from './components/ToastContainer.vue'
import { useToast } from './composables/useToast'

const { getPlaylists, createPlaylist } = useDatabase()
const { setOnPlayCallback } = usePlayer()
const toast = useToast()

const activeView = ref('search')
const playlists = ref<Playlist[]>([])
const selectedPlaylistId = ref<number | null>(null)
const showCreateCollection = ref(false)

const loadPlaylists = async () => {
  playlists.value = await getPlaylists()
}

onMounted(() => {
  loadPlaylists()
  setOnPlayCallback(() => {
    activeView.value = 'player'
  })
})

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
