/** Image loading strategy
 *
 * All Bilibili images go through the Tauri bili-img protocol handler:
 *   <img src="http://bili-img.localhost/<encoded_url>">
 *
 * The Rust backend intercepts this via register_asynchronous_uri_scheme_protocol,
 * checks disk cache first (HIT → serve JPEG instantly), then fetches from
 * Bilibili CDN on miss (MISS → download → serve → background thumbnail+cache).
 *
 * No frontend IPC calls are needed — the protocol handler does everything
 * (disk check, network fetch, background write). prefetchImage just creates
 * a hidden Image() element to trigger the protocol handler early.
 */

const seen = new Set<string>()

export function useImage() {
  const loadImage = async (url: string): Promise<string> => {
    if (!url) return ''
    return `http://bili-img.localhost/${encodeURIComponent(url)}`
  }

  const prefetchImage = (url: string) => {
    if (!url || seen.has(url)) return
    seen.add(url)
    const img = new Image()
    img.src = `http://bili-img.localhost/${encodeURIComponent(url)}`
  }

  const clearCache = () => {
    seen.clear()
  }

  return { loadImage, prefetchImage, clearCache }
}
