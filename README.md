# Less Launcher

A native, 100% Rust desktop launcher for Minecraft built on [Rune](https://github.com/anomalyco/rune) (pinned to `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`). This is the first MVP implementing the `less_launcher_ui_skeleton.html` design.

## Workspace

```
apps/
  desktop/        Rune desktop app (window, state, views, widgets)
packages/
  config/         Launcher config persistence (JSON), defaults and path layout helpers
  core/           Pure domain model: instances, modpacks, accounts, logs, seed data
  error/          Shared error type (less-error)
  i18n/           Language catalogs (vi/en), localized labels and seed content
  instance/       Concrete loader instances (Vanilla now; Fabric/Quilt/Forge options later)
  launch/         Timed launch state machine (preparing → resources → JVM → running)
  minecraft/      Vanilla Minecraft API resolver: manifest, version JSON, rules, libraries, assets, launch args
  profile/        Player profiles persisted at <app data>/LessLauncher/profile.json
  ui/             Palette, typography, vector icons and reusable Rune widgets
```

No JavaScript, HTML, CSS or webview runtime is shipped. The UI is built from Rune elements, layout and embedded SVG path icons drawn by Rune.

## MVP features

- First-run **Onboarding** screen: editorial split layout, enter a username, live profile preview with initials, validation (3–16 letters, digits, underscores), creates the local Offline profile and enters the app
- Quiet graphite theme with a single meadow-green accent, hairline separators, vector icons/watermarks and refined typography
- Custom title bar, sidebar navigation and active-account mini card
- **Play**: hero banner for the selected instance, technical stats, release feed, quick switcher
- **Instances**: search, card grid, create-instance dialog with validation, loader cycling and selection
- **Discover**: modpack search, loader/performance filter pills, mock download queue
- **Accounts**: active account switching, add Offline/Microsoft account dialog (simulated OAuth)
- **Console**: live log stream, ALL/INFO/WARN/ERROR filters, clear button, auto-follow bottom
- **Settings**: per-instance RAM slider, Java path, resolution fields, JVM arguments, auto-open console toggle, interface language selectbox (Tiếng Việt / English)
- **Launch bar**: instance picker popup, progress line, four-step launch sequence with English logs, stop/cancel support
- Toast notifications with timed expiry

## Run

With Bun (recommended task runner):

```sh
bun install
bun run dev
```

Or run Cargo directly:

```sh
cargo run -p less-launcher
```

### Bun scripts

| Script | Action |
|---|---|
| `bun run dev` | Run the desktop app (`cargo run -p less-launcher`) |
| `bun run build` | Build the workspace |
| `bun run check` | Type-check the workspace |
| `bun run test` | Run workspace tests |
| `bun run test:e2e` | Run headless end-to-end smoke tests (real binary + PNG snapshot per scene) |
| `bun run check:duplicates` | Check copy/paste duplication with `jscpd` (threshold 1%) |

`jscpd` is configured in `.jscpd.json` with a 1% threshold and enforced in CI by
`.github/workflows/ci.yml`.

Headless snapshot (works without a display server):

```sh
cargo run -p less-launcher -- --scene default --snap .tmp/home.png --size 1360x860
```

Scenes: `default` / `onboarding`, `onboarding-error`, `home`, `instances`, `discover`, `accounts`, `console`,
`settings`, `create-dialog`, `add-account-dialog`, `launching`, `running`, `menu-open`, `empty-console`.
`--scene default` shows onboarding; the other scenes start with the demo profile already created.

## Test

```sh
cargo test --workspace
```

The headless tests drive the real Rune runtime with pointer input and timers.

## Notes

- All console log lines are in English. User-facing UI text lives in `packages/i18n` (Vietnamese and English); the selected language switches instantly from Settings.
- Launching and Microsoft sign-in are simulated state machines in this MVP; hooking a real
  `java` process and OAuth device flow into `packages/launch` and `packages/core` is the next step.
