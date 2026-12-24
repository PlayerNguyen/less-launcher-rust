# Less Launcher

A native desktop launcher for Minecraft, written in Rust.

## Features

- Simple first-run onboarding: pick a username and start playing
- **Play**: selected instance overview and quick switcher
- **Instances**: create, search and manage Minecraft instances
- **Discover**: browse and install modpacks
- **Accounts**: switch accounts or add an offline/Microsoft account
- **Console**: live launcher logs with level filters
- **Settings**: RAM, Java path, resolution, JVM arguments, console behaviour and language
- Launch progress bar with stop/cancel support
- Vietnamese and English interface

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

### Icons

UI icons are [Lucide](https://lucide.dev) glyphs, pinned through `lucide-static` and generated into
`packages/ui/src/lucide.rs`:

```sh
bun run gen:icons
```

Add or change icons with the `lucide-icons` skill (`.opencode/skills/lucide-icons/SKILL.md`); do not
edit the generated file by hand.

### Test

```sh
bun run test            # unit tests
bun run test:e2e        # headless end-to-end smoke tests
bun run check:duplicates # duplicate-code check (max 1%)
```

CI runs these checks automatically on pushes and pull requests.

## License

MIT — see [LICENSE](LICENSE).
