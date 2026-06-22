<template>
  <Modal v-model="visible" :title="title" size="sm">
    <p class="text-[var(--text-secondary)]">{{ message }}</p>
    <template #footer>
      <button
        @click="cancel"
        class="px-4 py-2 rounded-lg bg-[var(--bg-tertiary)] hover:bg-[var(--text-secondary)]/20 text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors"
      >
        {{ cancelText }}
      </button>
      <button
        @click="confirm"
        class="px-4 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white transition-colors"
      >
        {{ confirmText }}
      </button>
    </template>
  </Modal>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import Modal from './Modal.vue'

const props = withDefaults(defineProps<{
  modelValue: boolean
  title?: string
  message?: string
  confirmText?: string
  cancelText?: string
}>(), {
  title: '确认',
  message: '确定要执行此操作吗？',
  confirmText: '确定',
  cancelText: '取消',
})

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  confirm: []
  cancel: []
}>()

const visible = computed({
  get: () => props.modelValue,
  set: (val) => emit('update:modelValue', val),
})

const confirm = () => {
  emit('confirm')
  emit('update:modelValue', false)
}

const cancel = () => {
  emit('cancel')
  emit('update:modelValue', false)
}
</script>
