<template>
  <Teleport to="body">
    <div
      v-if="visible"
      class="fixed z-50 bg-[var(--bg-secondary)] border border-[var(--bg-tertiary)] rounded-lg shadow-xl py-1 min-w-[160px]"
      :style="{ left: `${x}px`, top: `${y}px` }"
      @click.stop
    >
      <slot></slot>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'

const visible = ref(false)
const x = ref(0)
const y = ref(0)

const show = (event: MouseEvent) => {
  event.preventDefault()
  x.value = event.clientX
  y.value = event.clientY
  visible.value = true
}

const hide = () => {
  visible.value = false
}

onMounted(() => {
  document.addEventListener('click', hide)
  document.addEventListener('contextmenu', hide)
})

onUnmounted(() => {
  document.removeEventListener('click', hide)
  document.removeEventListener('contextmenu', hide)
})

defineExpose({ show, hide })
</script>
