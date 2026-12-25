# Less Launcher

A native desktop launcher for Minecraft, written in Rust.

## Features

- Simple first-run onboarding: pick a username and start playing
- **Play**: selected instance overview and quick switcher
- **Instances**: create, search and manage Minecraft instances
- **Discover**: browse and install modpacks
- **Accounts**: switch accounts or add an offline/Microsoft account
- **Console**: live launcher logs with level filters
- **Settings**: RAM, resolution, console behaviour and language
- **Java profiles**: manage multiple Java runtimes per profile, detect installed JDK/JRE, download JREs (Adoptium) and configure JVM arguments
- Per-profile settings: language, Java profiles, JVM arguments, resolution and console behaviour
- Per-profile instances: each profile owns its own instance list and selected instance
- Instance provider wizard: Vanilla Minecraft chooses versions from the Mojang version manifest (Fabric/NeoForge not supported yet)
- Manifest-driven Minecraft launch: fetches the official version manifest and version JSON, resolves inheritance/libraries/natives/assets/log config, prepares the required official Mojang Java runtime (with Adoptium fallback), streams stdout/stderr to Console and reports download bytes, sliding-window speed and ETA with a non-blocking Stop/Cancel
- Optional per-profile **Re-verify game files every launch** setting (off by default) to force full SHA-1 re-checking of cached assets, libraries and runtime files instead of trusting matching file sizes
- Logs from the latest launch (launcher messages + game stdout/stderr) are written to `<AppData>/LessLauncher/logs/client.log`, and Console log text supports mouse selection plus Cmd/Ctrl+C copying
- All launcher downloads and runtimes live under one LessLauncher AppData directory (`%APPDATA%\LessLauncher`, `~/Library/Application Support/LessLauncher`, `$XDG_DATA_HOME/LessLauncher`, override with `LESS_LAUNCHER_DATA_DIR`)
- Microsoft sign-in uses the device-code flow (shown in Console/Logs) and offline accounts launch with offline credentials
- English by default with Vietnamese and English interface options

## Development

### Requirements

- [Rust](https://rustup.rs/) (stable toolchain, edition 2024)
- [Bun](https://bun.sh/) for task scripts and code checks
- Git
- Linux only: Vulkan/lavapipe and window libraries used by the app runtime
  (`libvulkan1`, `mesa-vulkan-drivers`, `libxkbcommon-dev`, `libwayland-dev`)

### Build app

```sh
bun install
bun run build
```

Or with Cargo:

```sh
cargo build --workspace
```

### Run app

```sh
bun run dev
```

Or with Cargo:

```sh
cargo run -p less-launcher
```

### Test

```sh
bun run test            # unit tests
bun run test:e2e        # headless end-to-end smoke tests
bun run check:duplicates # duplicate-code check (max 1%)
```

CI runs these checks automatically on pushes and pull requests.

## License

MIT — see [LICENSE](LICENSE). Third-party notices (including Lucide icons) are in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
