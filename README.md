# Less Launcher

A native desktop launcher for Minecraft, written in Rust.

Built to be fast and light: Less Launcher ships as a single native binary with a GPU-accelerated
Rune UI — no Electron, Chromium or embedded browser runtime. Downloads stream with checksum
verification off the UI thread, the console log is virtualized for long histories, and release
builds use LTO and strip to keep the binary small and the memory footprint low.

![Less Launcher main screen](docs/images/main-screen.png)

## Features

Legend: ✅ available · ⚠️ limited/partial · 🚧 mockup or not wired up yet · ❌ not available

| Feature | Less Launcher | Minecraft Launcher | Prism Launcher |
| --- | --- | --- | --- |
| Footprint & performance | ✅ Native Rust binary, GPU-rendered UI, no browser runtime | ⚠️ Bundled Java runtime | ✅ Native Qt/C++ |
| Onboarding | ✅ Pick a saved profile or create a username; logout keeps profiles | ⚠️ Microsoft sign-in required | ✅ First-run setup wizard |
| Play dashboard | ✅ Selected instance overview and quick switcher | ⚠️ Latest version / quick play | ❌ Launch from instance list |
| Instances | ⚠️ Create, search and manage Vanilla, Fabric, Forge and NeoForge instances | ⚠️ Installations list | ✅ Create, search and manage instances |
| Discover | ⚠️ Modrinth search with cover art, grid/list views, filters, sorting, pagination and installs for the selected instance; CurseForge not wired up yet | ❌ | ✅ Modrinth, CurseForge, FTB, Technic |
| Accounts | ⚠️ Offline accounts and switching work; Microsoft sign-in not usable yet | ⚠️ Microsoft only | ✅ Microsoft and offline |
| Console | ✅ Live logs with level filters and virtualized rows | ❌ Log files only | ✅ Log view |
| Global settings | ✅ Sidebar: language, theme, updates, about | ⚠️ Basic settings | ✅ Global settings |
| Per-instance settings | ✅ RAM, Java, resolution and launch behaviour | ⚠️ Limited | ✅ RAM, Java, resolution and more |
| Java profiles | ✅ Detect JDK/JRE, download Adoptium JREs, configure JVM args | ❌ Managed automatically | ✅ Java management |
| Auto-update | ✅ GitHub Releases, title-bar progress, release notes popup | ✅ Built-in | ✅ Built-in |
| Launch progress | ✅ Progress bar with stop/cancel support | ⚠️ Progress, no cancel | ✅ Progress with cancel |
| Languages | ✅ English default, English and Vietnamese UI | ⚠️ Many languages, no Vietnamese | ✅ Many community translations |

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
