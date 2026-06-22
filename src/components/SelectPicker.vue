<template>
  <div class="relative" ref="containerRef">
    <button
      @click="handleClick"
      ref="buttonRef"
      class="appearance-none w-full flex items-center justify-between bg-[var(--bg-tertiary)] text-[var(--text-primary)] rounded-lg px-3 py-1.5 text-sm border border-[var(--border)] focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent)] transition-all duration-200 cursor-pointer"
    >
      <span>{{ displayValue }}</span>
      <svg class="w-3 h-3 text-[var(--text-secondary)] ml-2 flex-shrink-0" fill="currentColor" viewBox="0 0 12 12"><path d="M6 8L1 3h10z"/></svg>
    </button>
    <Transition name="fade">
      <div
        v-if="open"
        class="absolute z-50 top-full mt-1 left-0 right-0 bg-[var(--bg-secondary)] border border-[var(--border)] rounded-lg shadow-xl py-1 overflow-hidden"
      >
        <button
          v-for="opt in options"
          :key="opt.value"
          @click="select(opt.value)"
          class="w-full px-3 py-2 text-left text-sm transition-colors"
          :class="opt.value === modelValue ? 'text-[var(--accent)] bg-[var(--accent)]/10' : 'text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)]'"
        >
          {{ opt.label }}
        </button>
      </div>
    </Transition>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'

const props = defineProps<{
  modelValue: string | number
  options: { value: string | number; label: string }[]
}>()

const emit = defineEmits<{
  'update:modelValue': [v: string | number]
}>()

const open = ref(false)
const containerRef = ref<HTMLElement>()
const buttonRef = ref<HTMLElement>()

function handleClick() {
  open.value = !open.value
  if (!open.value) buttonRef.value?.blur()
}

const displayValue = computed(() => {
  const opt = props.options.find(o => o.value === props.modelValue)
  return opt ? opt.label : ''
})

function select(val: string | number) {
  emit('update:modelValue', val)
  open.value = false
}

function onClickOutside(e: MouseEvent) {
  if (containerRef.value && !containerRef.value.contains(e.target as Node)) {
    open.value = false
  }
}

onMounted(() => document.addEventListener('click', onClickOutside))
onUnmounted(() => document.removeEventListener('click', onClickOutside))
</script>

<style scoped>
.fade-enter-active { transition: opacity 0.15s ease, transform 0.15s ease; }
.fade-leave-active { transition: none; }
.fade-enter-from { opacity: 0; transform: translateY(-4px); }
.fade-leave-to { opacity: 0; }
</style>