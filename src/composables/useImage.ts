import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const imageCache = new Map<string, string>()

export function useImage() {
  const loadImage = async (url: string): Promise<string> => {
    if (imageCache.has(url)) {
      return imageCache.get(url)!
    }

    try {
      const base64 = await invoke<string>('fetch_image', { url })
      const dataUrl = `data:image/jpeg;base64,${base64}`
      imageCache.set(url, dataUrl)
      return dataUrl
    } catch (e) {
      console.error('Failed to load image:', url, e)
      return ''
    }
  }

  return { loadImage }
}
