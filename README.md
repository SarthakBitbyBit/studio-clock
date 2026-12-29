# Studio Clock (Rust + Yew + WebAssembly PWA)

Offline-first, cross-device synced Progressive Web App for a writer-director who also practices acting, rebuilt completely in **Rust (Yew 0.21 CSR + WebAssembly + Trunk)** with zero Node/npm build requirements.

## Architecture

- **Frontend**: Pure Rust (`yew = "0.21"` CSR, `wasm-bindgen`, `web-sys`, `js-sys`, `gloo-storage`, `gloo-timers`, `serde`, `serde_json`).
- **Styling**: Handwritten OLED matte dark CSS (`styles.css`) — zero Tailwind/PostCSS/Node needed.
- **Icons**: Inline Lucide-matched SVG components (`src/icons.rs`) + standalone pure-Rust PNG icon generator (`tools/gen-icons/`, runs automatically via `Trunk.toml` `pre_build` hook).
- **Offline PWA**: `manifest.webmanifest` + `sw.js` (caches app shell, WASM, JS, CSS, icons, Google Fonts, and Firebase SDK modules with offline navigation fallback).
- **Cross-Device Sync**: Thin dynamic ES module bridge (`firebase-bridge.js`) loading Firebase v11.2.0 Auth (`signInWithPopup` + `browserLocalPersistence` + `signInWithRedirect` fallback) and Cloud Firestore (`persistentLocalCache` + `persistentMultipleTabManager`). Because SDK imports are dynamic inside `try/catch`, cold offline launches still boot straight into local mode.
- **Firestore Security**: `firestore.rules` scopes all 14 paths strictly to `users/{uid}/...` with schema validation and default deny. All Rust structs serialize with exact matching camelCase/snake_case keys.

## Private Account-Linked Roadmap Pack

Personal 104-week roadmap tasks and Career Hub seed data are **never** compiled into the public Rust/WASM bundle or committed to GitHub. Instead:

1. Generate your local gitignored pack from the legacy TypeScript data files:
   ```powershell
   node private/build-pack.mjs
   ```
   This writes `private/my-roadmap-pack.json` (gitignored via `private/`).
2. Deploy the updated Firestore rules so `users/{uid}/careerState/roadmapPack` and the roadmap/hub collections are allowed:
   ```powershell
   npx -y firebase-tools@latest deploy --only firestore:rules
   ```
3. Push to `main` so GitHub Actions deploys the updated Rust/WASM PWA to GitHub Pages.
4. Open the live app, sign in with your Google account, go to **Settings → Private Roadmap Pack → Import Pack JSON**, and select `private/my-roadmap-pack.json`.
   - The pack is stored exclusively at `users/{uid}/careerState/roadmapPack` (`request.auth.uid == uid`).
   - It syncs offline across all devices signed into your Google ID and clears automatically on Sign Out.
5. After confirming the import works, remove `src/data/*.ts` from your repo if the repository is public so your personal plan is not exposed in GitHub.

## Prerequisites

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

## Build & Run

```bash
# Optional: generate PWA PNG icons manually (also runs automatically during trunk pre_build)
cargo run --release --manifest-path tools/gen-icons/Cargo.toml

# Local development server (http://127.0.0.1:8080)
trunk serve

# Optimized production build -> dist/
trunk build --release
```

## Enable Firebase Cross-Device Sync (Optional)

By default, `firebase-config.js` contains empty keys so Studio Clock runs immediately in offline local-only storage. To sync across laptop and phone:

1. Copy credentials from `firebase-config.example.js` into `firebase-config.js` (do not commit real keys to public repos).
2. In Firebase Console, enable **Authentication → Google** and **Cloud Firestore**.
3. Validate and deploy `firestore.rules`:
   ```bash
   firebase deploy --only firestore:rules --dry-run
   firebase deploy --only firestore:rules
   ```

## Optional Cleanup of Legacy TypeScript / Vite Files

If you want to delete the earlier React/Vite scaffold files left on disk:

```powershell
Remove-Item -Recurse -Force package.json, tsconfig.json, vite.config.ts, postcss.config.js, tailwind.config.js, .env.example, scripts, src\App.tsx, src\main.tsx, src\index.css, src\vite-env.d.ts, src\types.ts, src\constants.ts, src\hooks, src\lib, src\views\*.tsx, src\components\*.tsx -ErrorAction SilentlyContinue
```
