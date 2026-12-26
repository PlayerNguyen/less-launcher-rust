# Less Launcher

A native desktop launcher for Minecraft, written in Rust.

![Less Launcher main screen](docs/images/main-screen.png)

## Features

- Simple first-run onboarding: pick a username and start playing
- **Play**: selected instance overview and quick switcher
- **Instances**: create, search and manage Minecraft instances
- **Discover**: browse and install modpacks
- **Accounts**: switch accounts or add an offline/Microsoft account
- **Console**: live launcher logs with level filters
- **Settings**: launcher-wide General settings (language, theme, Updates, About) with a section sidebar, plus per-instance settings for RAM, Java, resolution and launch behaviour
- **Auto-update**: checks GitHub Releases, shows an update indicator in the title bar with circular download progress, installs the selected Windows/macOS archive on click, and shows a release notes popup after updating
- **Java profiles**: manage multiple Java runtimes per profile, detect installed JDK/JRE, download JREs (Adoptium) and configure JVM arguments
- Per-profile settings: theme, Java profiles, JVM arguments, resolution and console behaviour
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

### Release

Pushing a `v*` tag runs `.github/workflows/release.yml`:

- verifies the workspace tests and e2e smoke test;
- generates `release-notes.md` and `release-notes.json` from merged PR descriptions
  (`# Summary` → `## <Area>` → top-level bullets);
- builds `less-launcher-<tag>-windows-x64.zip` and
  `less-launcher-<tag>-macos-universal.zip` with `LESS_LAUNCHER_BUILD_ENV=production`;
- publishes a GitHub Release with both archives, `SHA256SUMS.txt` and `release-notes.json`.

Tags with a suffix (for example `v0.1.0-rc.1`) are published as prereleases. The macOS bundle is
ad-hoc signed only; Developer ID signing and notarization are follow-up work.

Preview release notes locally:

```sh
bun run gen:release-notes --version v0.2.0
```

## UI design tokens and components

The shared UI layer lives in `packages/ui`:

- `less_ui::tokens` holds Tailwind-style scales (`spacing::S4`, `radius::R2XL`, `color`,
  `text_style`, `control`, `elevation`, `motion`) plus the semantic `Palette`.
- Themes are selected by `less_core::ThemeId` (`Dark`, `Oled`, `Light`) and resolved with
  `Palette::for_theme(theme)`. All views receive `&Palette`, so tokens stay theme-agnostic.
- `less_ui::components` holds the reusable Rune components: cards/panels, buttons, icon buttons,
  section headers, empty states, stats, form fields, text/search inputs, selects/dropdowns,
  modals/popovers, list rows, segmented controls, switches and sliders.
- `less_ui::themed_kit` maps the palette, radii, typography and elevation into `rune-kit` so
  kit controls match the launcher look.

When adding or changing views, compose these components and reference tokens instead of
hardcoding radii, paddings, colors or typography. Representative states are rendered by the
headless e2e snapshot scenes (`home-empty`, `settings`, `settings-light`, `settings-oled`,
`settings-language-select`, `create-dialog`, `create-dialog-select`, `empty-console`,
and others).

## License

MIT — see [LICENSE](LICENSE). Third-party notices (including Lucide icons) are in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
