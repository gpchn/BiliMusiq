<template>
  <div class="p-4 border-b border-[var(--bg-tertiary)]">
    <div class="flex items-center gap-3">
      <div class="flex-1 relative">
        <input
          v-model="keyword"
          type="text"
          placeholder="搜索B站音乐..."
          class="w-full px-4 py-2 bg-[var(--bg-tertiary)] rounded-lg text-[var(--text-primary)] placeholder-[var(--text-secondary)] transition-all duration-200 focus:outline-none focus:ring-2 focus:ring-[var(--accent)]"
          @keyup.enter="handleSearch"
          @focus="showHistory = true"
          @blur="hideHistory"
        />
        <div
          v-if="showHistory && searchHistory.length > 0"
          class="absolute top-full left-0 right-0 mt-1 z-50 bg-[var(--bg-secondary)] border border-[var(--bg-tertiary)] rounded-lg shadow-xl py-1 max-h-40 overflow-y-auto"
          @mousedown.prevent
        >
          <div class="flex items-center justify-between px-3 py-1.5">
            <span class="text-xs text-[var(--text-secondary)]">搜索历史</span>
            <button
              @click="clearHistory"
              class="text-xs text-[var(--text-secondary)] hover:text-red-500"
            >
              清除
            </button>
          </div>
          <button
            v-for="item in searchHistory"
            :key="item"
            class="w-full px-3 py-2 text-left text-sm hover:bg-[var(--bg-tertiary)] transition-colors truncate"
            @click="selectHistory(item)"
          >
            {{ item }}
          </button>
        </div>
      </div>
      <button
        @click="handleSearch"
        :disabled="loading"
        class="px-6 py-2 bg-[var(--accent)] hover:bg-[var(--accent-hover)] rounded-lg text-white font-medium transition-colors disabled:opacity-50"
      >
        {{ loading ? '搜索中...' : '搜索' }}
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useSearch } from '../composables/useSearch'

const keyword = ref('')
const { search, loading, searchHistory, clearHistory } = useSearch()
const showHistory = ref(false)

const handleSearch = () => {
  search(keyword.value)
  showHistory.value = false
}

const selectHistory = (item: string) => {
  keyword.value = item
  search(item)
  showHistory.value = false
}

const hideHistory = () => {
  setTimeout(() => { showHistory.value = false }, 200)
}
</script>
