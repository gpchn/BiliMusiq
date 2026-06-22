<template>
  <div>
    <div class="space-y-6 px-6 pt-4">
      <!-- Theme -->
      <div>
        <h3 class="text-sm font-medium text-[var(--text-secondary)] mb-2">外观</h3>
        <div class="card rounded-xl p-4 flex items-center justify-between">
          <span class="text-sm text-[var(--text-primary)]">深色模式</span>
          <button @click="toggleTheme" class="w-12 h-6 rounded-full transition-colors relative"
            :class="isLight ? 'bg-[var(--bg-tertiary)]' : 'bg-[var(--accent)]'">
            <span class="absolute top-0.5 w-5 h-5 rounded-full bg-white shadow transition-all"
              :class="isLight ? 'left-[2px]' : 'left-[26px]'"></span>
          </button>
        </div>
      </div>

      <!-- Startup -->
      <div>
        <h3 class="text-sm font-medium text-[var(--text-secondary)] mb-2">启动</h3>
        <div class="card rounded-xl p-4 flex items-center justify-between">
          <span class="text-sm text-[var(--text-primary)]">开机自启</span>
          <button @click="toggleAutostart" class="w-12 h-6 rounded-full transition-colors relative"
            :class="autostartEnabled ? 'bg-[var(--accent)]' : 'bg-[var(--bg-tertiary)]'">
            <span class="absolute top-0.5 w-5 h-5 rounded-full bg-white shadow transition-all"
              :class="autostartEnabled ? 'left-[26px]' : 'left-[2px]'"></span>
          </button>
        </div>
      </div>

      <!-- Audio quality -->
      <div>
        <h3 class="text-sm font-medium text-[var(--text-secondary)] mb-2">音质</h3>
        <div class="card rounded-xl p-4">
          <div class="flex items-center justify-between">
            <span class="text-sm text-[var(--text-primary)]">音频质量</span>
            <SelectPicker v-model="audioQuality" :options="qualityOptions" @update:model-value="saveQuality" />
          </div>
        </div>
      </div>

      <!-- Data directory -->
      <div>
        <h3 class="text-sm font-medium text-[var(--text-secondary)] mb-2">存储</h3>
        <div class="card rounded-xl p-4">
          <div class="flex items-center gap-3">
            <span class="text-sm text-[var(--text-primary)] flex-shrink-0">数据目录</span>
            <span class="text-sm text-[var(--text-primary)] font-mono text-xs truncate flex-1">{{ dataDirPath }}</span>
            <button @click="pickDataDir" class="text-sm px-3 py-1.5 rounded-lg border border-[var(--border)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--bg-tertiary)] transition-colors flex-shrink-0">修改</button>
          </div>
          <p class="text-xs text-[var(--text-tertiary)] mt-2">修改后重启应用生效</p>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { isEnabled, enable, disable } from '@tauri-apps/plugin-autostart'
import SelectPicker from './SelectPicker.vue'

const dataDirPath = ref('')
const isLight = ref(true)
const autostartEnabled = ref(false)
const audioQuality = ref(2)
const qualityOptions = [
  { value: 0, label: '低' },
  { value: 1, label: '中' },
  { value: 2, label: '高' },
]

function applyTheme(light: boolean) {
  document.documentElement.classList.toggle('dark', !light)
  invoke('set_setting', { key: 'theme', value: light ? 'light' : 'dark' })
}

function saveQuality() {
  invoke('set_setting', { key: 'audioQuality', value: audioQuality.value.toString() })
}

function toggleTheme() {
  isLight.value = !isLight.value
  applyTheme(isLight.value)
}

async function toggleAutostart() {
  autostartEnabled.value = !autostartEnabled.value
  try {
    if (autostartEnabled.value) await enable()
    else await disable()
  } catch { autostartEnabled.value = !autostartEnabled.value }
}

async function loadSettings() {
  try {
    const theme = await invoke<string | null>('get_setting', { key: 'theme' })
    isLight.value = theme !== 'dark'
    applyTheme(isLight.value)
    const quality = await invoke<string | null>('get_setting', { key: 'audioQuality' })
    if (quality) audioQuality.value = parseInt(quality)
    dataDirPath.value = await invoke<string>('get_data_dir_path')
  } catch {}
}

async function pickDataDir() {
  try {
    const dir = await open({ directory: true, multiple: false, title: '选择数据目录' })
    if (dir) {
      await invoke('set_setting', { key: 'dataDir', value: dir })
      dataDirPath.value = dir
    }
  } catch {}
}

onMounted(async () => {
  await loadSettings()
  try { autostartEnabled.value = await isEnabled() } catch {}
})
</script>