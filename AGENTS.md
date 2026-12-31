# Agent Guidelines

## Code organization and tests

- Test files must live beside the `.rs` source file they test, using the `test_<name>.rs` naming
  convention. For example, `main.rs` is tested by `test_main.rs` in the same directory.
- A `.rs` source file must not exceed 150 lines, except for test files and `mod.rs` / index
  barrel files. If a file exceeds the limit, review the logic and single responsibility, then split
  it into smaller focused files.
- Before creating a new file, consider whether the code belongs in another package instead. Check
  whether `packages/<name>` already exists; if not, create the package and import it. Avoid circular
  dependencies between packages.

## Scripts

Repository automation scripts live under `scripts/<script-name>/index.ts`. Each script folder keeps
its tests beside the implementation (for example `index.test.ts` or `<helper>.test.ts`). Follow the
`create-script` skill at `.opencode/skills/create-script/SKILL.md` when adding or moving scripts.
Run script tests with:

```sh
bun test scripts
```

## Rust documentation

Every production Rust function (`fn`, including trait methods and impl methods) must have a
[rustdoc](https://doc.rust-lang.org/rustdoc/what-is-rustdoc.html) comment in English. Test files
(`test_*.rs` and files under `tests/`) and test items (`#[test]`, `#[cfg(test)]`) are excluded.

Each function doc comment must contain:

- a short summary describing what the function does;
- an `# Arguments` section listing every input and its expected shape/semantics (write
  `No arguments.` when there are none);
- a `# Returns` section explaining the output and its meaning (for `()` functions, describe the
  side effect and state that nothing is returned);
- an `# Examples` section with a fenced Rust code block.

Use ` ```rust,ignore ` for examples that need private/app/UI state, filesystem/network access, or
would depend on the full launcher environment; use plain ` ```rust ` only for self-contained
examples that compile.

Check all Rust documentation with:

```sh
bun run check:rust-docs
```

During development you can scope the check to specific files or directories with
`bun scripts/check-rust-docs/index.ts --path <file-or-dir>`.

## Build version and environment

The version shown in onboarding is resolved at compile time by the `less-version` package:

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

## Icons

UI icons are [Lucide](https://lucide.dev) glyphs. `lucide-static` is pinned in `package.json` and
`packages/ui/src/lucide.rs` is generated from it by a Bun script.

- Whenever a user or agent asks for an icon, first check that it exists in Lucide
  (`node_modules/lucide-static/icons/<slug>.svg` or <https://lucide.dev/icons>). If no matching
  icon exists, stop and ask before using anything else.
- Add or change icons only through the generator: update the mapping in
  `scripts/gen-lucide-icons/index.ts`, add the `less_ui::Icon` variant and `Icon::glyph()` arm in
  `packages/ui/src/lib.rs`, then run `bun run gen:icons`.
- Never edit `packages/ui/src/lucide.rs` or paste SVG path data into Rust files by hand.
- Use `icon(Icon::Name, size, color)` in views (`watermark(...)` for decorative watermarks).
- Follow the `lucide-icons` skill at `.opencode/skills/lucide-icons/SKILL.md` for the full workflow.

## Issues

GitHub issues are written in English with a sentence-style title matching existing issues (no
`feat:`, `fix:`, or similar prefixes) and the body template in
`.opencode/skills/create-issue/references/issue-template.md`. Follow the `create-issue` skill at
`.opencode/skills/create-issue/SKILL.md` when drafting or filing issues.

## Pull requests

Pull requests are written in English using `.github/PULL_REQUEST_TEMPLATE.md` (`# Summary` with
business-area headings and release-note bullets, `# Tests`, `# AI checklist`, and `# Screenshots`
for UI changes). Follow the `create-pr` skill at `.opencode/skills/create-pr/SKILL.md` when drafting,
creating, or editing pull requests.

## Third-party notices

`THIRD_PARTY_NOTICES.md` is generated from `Cargo.lock` and `lucide-static`. After adding, removing,
or updating a Rust dependency or `lucide-static`, regenerate it and commit the result:

```sh
bun run gen:notices
```

Never edit `THIRD_PARTY_NOTICES.md` by hand.

## Release

Pushing a `v*` tag runs `.github/workflows/release.yml`:

- verifies the workspace tests and e2e smoke test;
- generates `release-notes.md` and `release-notes.json` from merged PR descriptions
  (`# Summary` → `## <Area>` → top-level bullets);
- installs NSIS and builds `less-launcher-<tag>-windows-x64-setup.exe` — a per-user installer
  (default `%LOCALAPPDATA%\Programs\Less Launcher`, Start Menu shortcut, optional desktop
  shortcut, Add/Remove Programs entry, uninstaller that keeps `%APPDATA%\LessLauncher` data) from
  `apps/desktop/installer/windows.nsi` — plus `less-launcher-<tag>-windows-x64.zip` (portable)
  and `less-launcher-<tag>-macos-universal.zip` with `LESS_LAUNCHER_BUILD_ENV=production`;
- publishes a GitHub Release with the archives, the Windows installer, `SHA256SUMS.txt` and
  `release-notes.json`.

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
