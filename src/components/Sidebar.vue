<template>
  <aside class="w-56 bg-[var(--bg-secondary)] border-r border-[var(--border)] flex flex-col">
    <div class="flex-1 overflow-auto">
      <div class="p-2 space-y-1">
        <button
          @click="$emit('navigate', 'player')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'player' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]'"
        >
          <font-awesome-icon :icon="['fas', 'play']" class="w-5 h-5" />
          <span>正在播放</span>
        </button>
      </div>

      <div class="mx-3 border-t border-[var(--border)]"></div>

      <div class="p-2 space-y-1">
        <button
          @click="$emit('navigate', 'search')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'search' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]'"
        >
          <font-awesome-icon :icon="['fas', 'magnifying-glass']" class="w-5 h-5" />
          <span>搜索音乐</span>
        </button>
        <button
          @click="$emit('navigate', 'batch')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'batch' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]'"
        >
          <font-awesome-icon :icon="['fas', 'bars']" class="w-5 h-5" />
          <span>批量搜索</span>
        </button>
      </div>

      <div class="mx-3 border-t border-[var(--border)]"></div>

      <div class="p-2 space-y-1">
        <button
          @click="$emit('navigate', 'history')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'history' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]'"
        >
          <font-awesome-icon :icon="['fas', 'clock-rotate-left']" class="w-5 h-5" />
          <span>播放历史</span>
        </button>
      </div>

      <div class="mx-3 border-t border-[var(--border)]"></div>

      <div class="p-2 space-y-1">
        <button
          @click="$emit('createPlaylist')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]"
        >
          <font-awesome-icon :icon="['fas', 'plus']" class="w-5 h-5" />
          <span>新建歌单</span>
        </button>
        <!-- 收藏 as first playlist item -->
        <button
          v-if="defaultPlaylist"
          @click="handleSelectDefault"
          class="w-full flex items-center gap-2 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'playlist' && selectedPlaylistId === defaultPlaylist.id 
            ? 'bg-[var(--accent)]/20 text-[var(--accent)]' 
            : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]'"
        >
          <font-awesome-icon :icon="['fas', 'heart']" class="w-4 h-4 flex-shrink-0 text-red-400" />
          <span class="truncate">{{ defaultPlaylist.name }}</span>
        </button>
        <button
          v-for="playlist in userPlaylists"
          :key="playlist.id"
          @click="$emit('selectPlaylist', playlist.id)"
          class="w-full flex items-center gap-2 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'playlist' && selectedPlaylistId === playlist.id 
            ? 'bg-[var(--accent)]/20 text-[var(--accent)]' 
            : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]'"
        >
          <font-awesome-icon :icon="['fas', 'music']" class="w-4 h-4 flex-shrink-0" />
          <span class="truncate">{{ playlist.name }}</span>
        </button>
        <div v-if="userPlaylists.length === 0" class="px-3 py-2 text-xs text-[var(--text-secondary)]">
          暂无歌单
        </div>
      </div>
    </div>

    <!-- Bottom -->
    <div class="p-2 border-t border-[var(--border)] space-y-1">
      <button
        @click="$emit('navigate', 'settings')"
        class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
        :class="activeView === 'settings' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]'"
      >
        <font-awesome-icon :icon="['fas', 'gear']" class="w-5 h-5" />
        <span>设置</span>
      </button>
      <button
        @click="$emit('navigate', 'about')"
        class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
        :class="activeView === 'about' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-[var(--text-primary)]'"
      >
        <font-awesome-icon :icon="['fas', 'circle-info']" class="w-5 h-5" />
        <span>关于</span>
      </button>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { Playlist } from '../types'

const props = defineProps<{
  activeView: string
  playlists: Playlist[]
  selectedPlaylistId: number | null
  defaultPlaylist: Playlist | null
}>()

const emit = defineEmits<{
  navigate: [view: string]
  createPlaylist: []
  selectPlaylist: [id: number]
}>()

const userPlaylists = computed(() => props.playlists.filter(p => !p.is_builtin))

const handleSelectDefault = () => {
  if (props.defaultPlaylist) {
    emit('selectPlaylist', props.defaultPlaylist.id)
  }
}
</script>
