<template>
  <aside class="w-56 bg-[var(--bg-secondary)] border-r border-[var(--bg-tertiary)] flex flex-col">
    <!-- Logo -->
    <div class="p-4 border-b border-[var(--bg-tertiary)] flex items-center gap-3">
      <img src="/logo.jpg" alt="BiliMusiq" class="w-10 h-10 rounded-lg object-cover" />
      <h1 class="text-xl font-bold text-[var(--accent)]">BiliMusiq</h1>
    </div>

    <!-- Scrollable content -->
    <div class="flex-1 overflow-auto">
      <!-- Search Section -->
      <div class="p-2">
        <div class="px-3 py-1.5">
          <span class="text-xs text-[var(--text-secondary)] uppercase tracking-wide">播放</span>
        </div>
        <button
          @click="$emit('navigate', 'player')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'player' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-white'"
        >
          <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
            <path d="M8 5v14l11-7z"/>
          </svg>
          <span>正在播放</span>
        </button>
      </div>

      <!-- Search Section -->
      <div class="p-2">
        <div class="px-3 py-1.5">
          <span class="text-xs text-[var(--text-secondary)] uppercase tracking-wide">搜索</span>
        </div>
        <button
          @click="$emit('navigate', 'search')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'search' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-white'"
        >
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"/>
          </svg>
          <span>搜索音乐</span>
        </button>
        <button
          @click="$emit('navigate', 'batch')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'batch' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-white'"
        >
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 10h16M4 14h16M4 18h16"/>
          </svg>
          <span>批量搜索</span>
        </button>
      </div>

      <!-- My Music Section -->
      <div class="p-2">
        <div class="px-3 py-1.5">
          <span class="text-xs text-[var(--text-secondary)] uppercase tracking-wide">我的音乐</span>
        </div>
        <button
          @click="$emit('navigate', 'favorites')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'favorites' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-white'"
        >
          <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
            <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
          </svg>
          <span>收藏</span>
        </button>
        <button
          @click="$emit('navigate', 'history')"
          class="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors"
          :class="activeView === 'history' ? 'bg-[var(--accent)] text-white' : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-white'"
        >
          <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z"/>
          </svg>
          <span>播放历史</span>
        </button>
      </div>

      <!-- Collections Section -->
      <div class="p-2">
        <div class="flex items-center justify-between px-3 py-1.5">
          <span class="text-xs text-[var(--text-secondary)] uppercase tracking-wide">歌单</span>
          <button
            @click="$emit('createPlaylist')"
            class="text-[var(--text-secondary)] hover:text-white p-1 rounded hover:bg-[var(--bg-tertiary)]"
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
            class="w-full flex items-center gap-2 px-3 py-2 rounded-lg text-sm transition-colors"
            :class="activeView === 'playlist' && selectedPlaylistId === playlist.id 
              ? 'bg-[var(--accent)]/20 text-[var(--accent)]' 
              : 'text-[var(--text-secondary)] hover:bg-[var(--bg-tertiary)] hover:text-white'"
          >
            <svg class="w-4 h-4 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 19V6l12-3v13M9 19c0 1.105-1.343 2-3 2s-3-.895-3-2 1.343-2 3-2 3 .895 3 2zm12-3c0 1.105-1.343 2-3 2s-3-.895-3-2 1.343-2 3-2 3 .895 3 2zM9 10l12-3"/>
            </svg>
            <span class="truncate">{{ playlist.name }}</span>
          </button>
          <div v-if="playlists.length === 0" class="px-3 py-2 text-xs text-[var(--text-secondary)]">
            暂无歌单
          </div>
        </div>
      </div>
    </div>
  </aside>
</template>

<script setup lang="ts">
import type { Playlist } from '../types'

defineProps<{
  activeView: string
  playlists: Playlist[]
  selectedPlaylistId: number | null
}>()

defineEmits<{
  navigate: [view: string]
  createPlaylist: []
  selectPlaylist: [id: number]
}>()
</script>
