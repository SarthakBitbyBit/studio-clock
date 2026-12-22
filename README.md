# Studio Clock

Offline-first, cross-device synced Progressive Web App (PWA) for a writer-director who also practices acting.

## Features

- **OLED Matte Dark Bento UI**: `#060608` canvas, subtle elevated charcoal cards, thin tabular progress rings, 3-month dot-matrix consistency heatmap, split weekly goal bar, mobile bottom navigation bar, and slim desktop left icon rail.
- **Cross-Device Active Shift Timer**: Epoch-based timer (`startedAt`, `accumulatedPausedMs`, `pausedAt`, `isPaused`) mirrored to both Cloud Firestore and `localStorage` so laptop and phone stay aligned even while offline.
- **Friday Lock & Sunday Review**: Pin a weekly deliverable with a quick Shipped toggle, and archive 3-question weekly reflections.
- **Custom Tracked Counters**: Track pages written, monologue takes, scenes broken down, or any numeric metric—and optionally increment them right from the 10-second shift Wrap-Up modal.
- **History, Stats & JSON Backups**: Browse/edit/delete shifts by day, compare actual vs. target department splits (40 / 30 / 15 / 15 default), and export/import full JSON backups.
- **Offline-First PWA**: Workbox precaching (`registerType: 'autoUpdate'`) and Firestore `persistentLocalCache` with `persistentMultipleTabManager()`.

## Local Setup

1. Install dependencies:
   ```bash
   npm install
   ```
2. Configure Firebase (optional for local-only mode, required for Google Sign-In & cross-device sync):
   - Copy `.env.example` to `.env` and fill in your Firebase Web App credentials.
   - In the Firebase Console, enable **Authentication → Google** and **Cloud Firestore**.
   - Deploy `firestore.rules` to lock all data strictly under `users/{uid}/...`.
3. Build (automatically runs `prebuild` to generate `public/pwa-192x192.png` and `public/pwa-512x512.png`):
   ```bash
   npm run build
   ```
4. Start dev server or preview production build:
   ```bash
   npm run dev
   npm run preview
   ```

## Regenerating PWA Icons

```bash
npm run icons
```

This runs the zero-dependency `scripts/generate-icons.mjs` script to write `public/pwa-192x192.png` and `public/pwa-512x512.png`.
