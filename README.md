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
- Launch progress bar with stop/cancel support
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

### Build version and environment

The version shown in the title bar and onboarding is resolved at compile time by the
`less-version` package:

- Version source: `LESS_LAUNCHER_VERSION` (for example `1.2.3` or `v1.2.3`), otherwise
  `GITHUB_REF_NAME` when `GITHUB_REF_TYPE=tag`, otherwise the workspace `CARGO_PKG_VERSION`.
- Build environment: `LESS_LAUNCHER_BUILD_ENV` (`development`/`dev`, `staging`,
  `production`/`release`, or a custom label). When unset, Cargo's `PROFILE` is used: `debug`
  maps to `development`, `release` maps to `production`.
- Display format: production shows `v1.2.3`, development shows `v1.2.3-dev`, staging shows
  `v1.2.3-staging`, and custom environments append a normalized slug such as `-qa-preview`.
- The same core version is passed to Minecraft as `${launcher_version}`.

Examples:

```sh
# Local debug build -> v0.0.1-dev
cargo build -p less-launcher

# Release build using the workspace version -> v0.0.1
LESS_LAUNCHER_VERSION=0.0.1 LESS_LAUNCHER_BUILD_ENV=production cargo build --release -p less-launcher

# Release tagged build -> v1.2.3
LESS_LAUNCHER_VERSION=v1.2.3 cargo build --release -p less-launcher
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

## UI design tokens and components

The shared UI layer lives in `packages/ui`:

- `less_ui::tokens` holds Tailwind-style scales (`spacing::S4`, `radius::R2XL`, `color`,
  `text_style`, `control`, `elevation`, `motion`) plus the semantic `Palette`.
- `less_ui::components` holds the reusable Rune components: cards/panels, buttons, icon buttons,
  section headers, empty states, stats, form fields, text/search inputs, selects/dropdowns,
  modals/popovers, list rows, segmented controls, switches and sliders.
- `less_ui::themed_kit` maps the palette, radii, typography and elevation into `rune-kit` so
  kit controls match the launcher look.

When adding or changing views, compose these components and reference tokens instead of
hardcoding radii, paddings, colors or typography. Representative states are rendered by the
headless e2e snapshot scenes (`home-empty`, `settings`, `settings-language-select`,
`create-dialog`, `create-dialog-select`, `empty-console`, and others).

## License

MIT — see [LICENSE](LICENSE). Third-party notices (including Lucide icons) are in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
