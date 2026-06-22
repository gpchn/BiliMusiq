# BiliMusiq — AGENTS.md

## Stack
- **Frontend**: Vue 3 + TypeScript + Tailwind CSS v4 (with `@tailwindcss/vite` plugin), Font Awesome 6 Solid
- **Backend**: Tauri v2 (Rust), rusqlite (bundled), reqwest (rustls-tls), `log` crate
- **Entrypoints**: `src/main.ts` (frontend), `src-tauri/src/main.rs` → `bilimusiq_lib::run()`

## Commands

| Command | What it does |
|---|---|
| `bun run dev` | Vite dev server (frontend only, port 5173) |
| `bun run build` | `vue-tsc -b && vite build` — typecheck + build |
| `bun run preview` | `vite preview` — preview the built frontend |
| `bun run tauri dev` | Tauri dev (Vite + Rust backend together) |
| `bun run tauri build` | Production build for current platform |
| `cargo build -p bilimusiq_lib` | Rust-only check (faster than full tauri build) |

## Architecture

- **Frontend (`src/`)**: Vue SFCs in `components/`, composables in `composables/`, types in `types/index.ts`
- **Backend (`src-tauri/src/`)**: `lib.rs` (all Tauri commands + `bili-img` protocol handler + app setup), `db.rs` (DB schema + structs), `import.rs` (playlist import parsing), `logging.rs` (file logger)
- **DB**: SQLite via rusqlite, `Connection::open("bilimusiq.db")` (relative to cwd). Schema: `playlists` (has `is_builtin`), `playlist_items`, `history`, `video_meta`, `search_history` tables. No `favorites` table — favorites are a built-in playlist. All `*.db` gitignored.
- **Composables are singletons**: module-level `ref()`/`Map`/`Set` state outside the export function (e.g., `usePlayer`, `useSearch`). The composable function returns the same reactive state every call.
- **No router**: View switching via `activeView` ref in `App.vue` (values: `search`, `player`, `playlist`, `history`, `batch`, `about`). No `favorites` view — favorites is a playlist.
- **Image loading** (Tauri custom URI protocol, zero IPC): `useImage.ts` returns `http://bili-img.localhost/<encoded_url>` instantly — Tauri intercepts via `register_asynchronous_uri_scheme_protocol("bili-img", ...)` in `lib.rs`. Rust applies L1→L2→L3 lookup: memory cache (`OnceLock<HashMap>`, 100 entries), disk cache (JPEG original bytes, no quality loss), network fetch (reqwest from CDN). Background thread (`bili-img-cache`) does disk write. Browser HTTP cache (`max-age=86400`) handles repeat loads. Frontend uses `IntersectionObserver({ rootMargin: '300px' })` for lazy loading. All old IPC commands (`fetch_image`, `load_cached_image`, `save_cached_image`) and the `base64` dependency have been removed.
- **22 Tauri commands** registered in `generate_handler!` at `lib.rs:822` — see the full list there.

## Bilibili CDN / Request rules

- Bilibili CDN (hdslb.com) checks the `Referer` header — always fetch through the Rust backend which sets `Referer: https://www.bilibili.com` + `Origin: https://www.bilibili.com` + Chrome UA.
- All HTTP requests share a single global `reqwest::Client` (via `OnceLock`) with pool up to 32 idle connections.
- CSP in `tauri.conf.json` is wide-open for Bilibili domains — don't tighten without testing image/media loading.

## Key conventions

- **`@/` path alias** in `tsconfig.json` → `./src/*`
- **`noUnusedLocals` / `noUnusedParameters`** in `tsconfig.json` — `npm run build` fails if `vue-tsc` finds type errors
- **Tauri v2 commands**: invoked as `invoke('snake_case_name', { camelCaseArgs })`. Tauri v2 auto-converts camelCase → snake_case on Rust side.
- **No frontend state library** — just Vue 3 `ref()` / `computed()` in composables.
- **No test framework** detected — skip `cargo test` / vitest expectations unless you add them.
- **All icons are Font Awesome 6 Solid** via `<font-awesome-icon :icon="['fas', 'icon-name']">` — no inline SVGs.
- **Window**: `windows_subsystem = "windows"` in release builds (no console). `minWidth: 900, minHeight: 600` in `tauri.conf.json`.

## Image loading evolution (summary for context)

The current zero-IPC approach is the result of 4 refactors:
1. **IPC hard pull** — `invoke('fetch_image')` → Rust download → base64 → data URL. 1 IPC/image, no cache.
2. **IPC with cache** — 3 IPC calls per image (check + download + write). 20 images = 60 invokes. Redundant with protocol handler.
3. **Custom URI protocol** — `bili-img://` protocol handler does everything. Zero IPC. Background thumbnail worker.
4. **Memory cache + lazy load** — `OnceLock<HashMap>` as L1 cache. `IntersectionObserver` in VideoCard for viewport-based loading.

## Import system quirks (`import.rs`)

- `parse_import_content` tries JSON parsers in order: QQ Music → NetEase → Kugou → plain text (`Title - Artist` per line)
- `extract_playlist_id` recognizes URLs from: y.qq.com, music.163.com, kugou.com
- `search_and_match_songs` hits the same Bilibili search API as the frontend — respects rate limits (~1 req/s internally)

## Build notes

- `bun run build` fails if `vue-tsc` finds type errors — it's a blocking typecheck
- `@types/node` is required at build time (`vite.config.ts` references `process.env`)
- `src-tauri/target/` and all `*.db` are gitignored
- `image_cache/` is gitignored — app runtime image cache
- `bilimusiq.log` / `bilimusiq.log.old` are gitignored — app runtime logs
- **No pre-existing type errors** — build currently passes cleanly

## Notes

