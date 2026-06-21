<template>
  <div class="p-4 border-b border-[var(--bg-tertiary)]">
    <div class="flex items-center gap-3">
      <div class="flex-1 relative">
        <input
          v-model="keyword"
          type="text"
          placeholder="搜索B站音乐..."
          class="w-full px-4 py-2 bg-[var(--bg-tertiary)] rounded-lg text-[var(--text-primary)] placeholder-[var(--text-secondary)] focus:outline-none focus:ring-2 focus:ring-[var(--accent)]"
          @keyup.enter="handleSearch"
        />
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
const { search, loading } = useSearch()

const handleSearch = () => {
  search(keyword.value)
}
</script>
