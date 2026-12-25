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
