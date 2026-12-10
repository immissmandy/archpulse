# Development

Use the root Cargo workspace and `apps/desktop` npm package. `Cargo.lock` and `package-lock.json` are part of source. Rust editions are 2024; runtime is Tokio. Tauri uses stable 2.x and WebKitGTK 4.1. Frontend: React/TypeScript/Vite, Zustand, Motion, Lucide, Recharts and i18next. CSS uses central custom-property design tokens; Tailwind was not added because existing CSS is small and explicit.

Official references consulted: [Tauri 2 capabilities](https://v2.tauri.app/security/capabilities/), [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/), [React versions](https://react.dev/versions), [Vite guide](https://vite.dev/guide/), [zbus](https://docs.rs/zbus/6.6.0/zbus/). zbus 6.6 replaced the initial 5.x adapter after RustSec reported unmaintained split type crates. The v6 Variant type and deferred-error connection builder are used; there is no need to migrate the application to Tauri 3 alpha. Resolved stable dependency versions are recorded by lockfiles.

`npm run tauri dev` starts the Vite server and native app. For a standalone binary, first build frontend then cargo with `--features tauri/custom-protocol`. Running plain cargo debug without that feature expects the dev server. The browser-only Vite page intentionally has no native bridge.

Use `scripts/check.sh` for format, Clippy, tests, lint, typecheck, frontend and native builds. Use a private XDG environment for native mutation tests. See TESTING.md for the E2E fixture protocol. Never point a fixture cleaner at the real user cache.

Release source and PKGBUILD: `scripts/source-package.sh`, then `makepkg` in packaging/arch. Do not run install hooks or maintenance on the host as part of tests. CI uses a disposable Arch container and installs dependencies there; it does not test the actual KDE/GNOME/Wayland matrix.
