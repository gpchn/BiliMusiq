<template>
  <aside class="w-56 bg-[var(--bg-secondary)] border-r border-[var(--bg-tertiary)] flex flex-col">
    <!-- Logo -->
    <div class="p-4 border-b border-[var(--bg-tertiary)]">
      <h1 class="text-xl font-bold text-[var(--accent)]">BiliMusiq</h1>
    </div>

    <!-- Navigation -->
    <nav class="flex-1 p-2">
      <button
        v-for="item in navItems"
        :key="item.id"
        @click="$emit('navigate', item.id)"
        class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
        :class="activeView === item.id ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-white'"
      >
        <span v-html="item.icon"></span>
        <span>{{ item.label }}</span>
      </button>
    </nav>

    <!-- Playlists -->
    <div class="p-2 border-t border-[var(--bg-tertiary)]">
      <div class="flex items-center justify-between px-3 py-2">
        <span class="text-xs text-[var(--text-secondary)] uppercase tracking-wide">播放列表</span>
        <button
          @click="$emit('createPlaylist')"
          class="text-[var(--text-secondary)] hover:text-white"
        >
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4"/>
          </svg>
        </button>
      </div>
      <div class="space-y-1">
        <button
          v-for="playlist in playlists"
          :key="playlist.id"
          @click="$emit('selectPlaylist', playlist.id)"
          class="w-full flex items-center gap-2 px-3 py-2 rounded-lg text-sm text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-white transition-colors"
        >
          <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 19V6l12-3v13M9 19c0 1.105-1.343 2-3 2s-3-.895-3-2 1.343-2 3-2 3 .895 3 2zm12-3c0 1.105-1.343 2-3 2s-3-.895-3-2 1.343-2 3-2 3 .895 3 2zM9 10l12-3"/>
          </svg>
          <span class="truncate">{{ playlist.name }}</span>
        </button>
      </div>
    </div>
  </aside>
</template>

<script setup lang="ts">
import type { Playlist } from '../types'

defineProps<{
  activeView: string
  playlists: Playlist[]
}>()

defineEmits<{
  navigate: [view: string]
  createPlaylist: []
  selectPlaylist: [id: number]
}>()

const navItems = [
  {
    id: 'search',
    label: '搜索',
    icon: '<svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"/></svg>',
  },
  {
    id: 'favorites',
    label: '收藏',
    icon: '<svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24"><path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/></svg>',
  },
  {
    id: 'history',
    label: '播放历史',
    icon: '<svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z"/></svg>',
  },
]
</script>
