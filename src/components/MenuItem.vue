<template>
  <button
    class="w-full px-4 py-2 text-left text-sm hover:bg-[var(--bg-tertiary)] transition-colors flex items-center gap-2"
    :class="{ 'text-red-500': danger }"
    @click="$emit('click')"
  >
    <slot></slot>
  </button>
</template>

<script setup lang="ts">
withDefaults(defineProps<{
  danger?: boolean
}>(), {
  danger: false,
})

defineEmits<{
  click: []
}>()
</script>
