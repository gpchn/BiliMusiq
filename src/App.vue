<template>
  <div class="h-screen flex">
    <Sidebar
      :activeView="activeView"
      :playlists="playlists"
      @navigate="handleNavigate"
      @createPlaylist="handleCreatePlaylist"
      @selectPlaylist="handleSelectPlaylist"
    />
    <main class="flex-1 flex flex-col overflow-hidden">
      <SearchBar v-if="activeView === 'search'" />
      <div class="flex-1 overflow-auto p-4">
        <SearchResults v-if="activeView === 'search'" />
        <FavoritesView v-else-if="activeView === 'favorites'" />
        <HistoryView v-else-if="activeView === 'history'" />
        <PlaylistView
          v-else-if="activeView === 'playlist' && selectedPlaylistId"
          :playlistId="selectedPlaylistId"
          @deleted="handlePlaylistDeleted"
        />
      </div>
    </main>
    <Player />
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import type { Playlist } from './types'
import { useDatabase } from './composables/useDatabase'
import Sidebar from './components/Sidebar.vue'
import SearchBar from './components/SearchBar.vue'
import SearchResults from './components/SearchResults.vue'
import FavoritesView from './components/FavoritesView.vue'
import HistoryView from './components/HistoryView.vue'
import PlaylistView from './components/PlaylistView.vue'
import Player from './components/Player.vue'

const { getPlaylists, createPlaylist } = useDatabase()

const activeView = ref('search')
const playlists = ref<Playlist[]>([])
const selectedPlaylistId = ref<number | null>(null)

const loadPlaylists = async () => {
  playlists.value = await getPlaylists()
}

onMounted(loadPlaylists)

const handleNavigate = (view: string) => {
  activeView.value = view
  selectedPlaylistId.value = null
}

const handleCreatePlaylist = async () => {
  const name = prompt('输入播放列表名称：')
  if (name) {
    await createPlaylist(name)
    await loadPlaylists()
  }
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
