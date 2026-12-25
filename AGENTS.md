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

## Build version and environment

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

## Icons

UI icons are [Lucide](https://lucide.dev) glyphs. `lucide-static` is pinned in `package.json` and
`packages/ui/src/lucide.rs` is generated from it by a Bun script.

- Whenever a user or agent asks for an icon, first check that it exists in Lucide
  (`node_modules/lucide-static/icons/<slug>.svg` or <https://lucide.dev/icons>). If no matching
  icon exists, stop and ask before using anything else.
- Add or change icons only through the generator: update the mapping in
  `scripts/gen-lucide-icons.ts`, add the `less_ui::Icon` variant and `Icon::glyph()` arm in
  `packages/ui/src/lib.rs`, then run `bun run gen:icons`.
- Never edit `packages/ui/src/lucide.rs` or paste SVG path data into Rust files by hand.
- Use `icon(Icon::Name, size, color)` in views (`watermark(...)` for decorative watermarks).
- Follow the `lucide-icons` skill at `.opencode/skills/lucide-icons/SKILL.md` for the full workflow.

## Third-party notices

`THIRD_PARTY_NOTICES.md` is generated from `Cargo.lock` and `lucide-static`. After adding, removing,
or updating a Rust dependency or `lucide-static`, regenerate it and commit the result:

```sh
bun run gen:notices
```

Never edit `THIRD_PARTY_NOTICES.md` by hand.
