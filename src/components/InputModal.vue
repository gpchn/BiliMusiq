<template>
  <Modal v-model="visible" :title="title" size="sm">
    <input
      ref="inputRef"
      v-model="inputValue"
      type="text"
      :placeholder="placeholder"
      class="w-full px-4 py-2 bg-[var(--bg-tertiary)] rounded-lg text-[var(--text-primary)] placeholder-[var(--text-secondary)] transition-all duration-200 focus:outline-none focus:ring-2 focus:ring-[var(--accent)]"
      @keyup.enter="confirm"
    />
    <template #footer>
      <button
        @click="cancel"
        class="px-4 py-2 rounded-lg bg-[var(--bg-tertiary)] hover:bg-[var(--text-secondary)]/20 text-[var(--text-secondary)] hover:text-[var(--text-primary)] transition-colors"
      >
        取消
      </button>
      <button
        @click="confirm"
        :disabled="!inputValue.trim()"
        class="px-4 py-2 rounded-lg bg-[var(--accent)] hover:bg-[var(--accent-hover)] text-white transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
      >
        确定
      </button>
    </template>
  </Modal>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick } from 'vue'
import Modal from './Modal.vue'

const props = withDefaults(defineProps<{
  modelValue: boolean
  title?: string
  placeholder?: string
  defaultValue?: string
}>(), {
  title: '输入',
  placeholder: '请输入...',
  defaultValue: '',
})

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  confirm: [value: string]
  cancel: []
}>()

const inputRef = ref<HTMLInputElement>()
const inputValue = ref(props.defaultValue)

const visible = computed({
  get: () => props.modelValue,
  set: (val) => emit('update:modelValue', val),
})

watch(() => props.modelValue, (val) => {
  if (val) {
    inputValue.value = props.defaultValue
    nextTick(() => inputRef.value?.focus())
  }
})

const confirm = () => {
  if (inputValue.value.trim()) {
    emit('confirm', inputValue.value.trim())
    emit('update:modelValue', false)
  }
}

const cancel = () => {
  emit('cancel')
  emit('update:modelValue', false)
}
</script>
