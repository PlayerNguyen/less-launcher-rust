## Summary
<!-- What changed and why, in 1–3 sentences. -->

## Changes
<!-- Bullet list grouped by area, e.g. packages/profile, apps/desktop/tests/e2e.rs, .github/workflows/ci.yml. -->

-

## Tests
<!-- Commands run and results. -->

-

## AI checklist
- [ ] Diff is scoped to the task; no unrelated, speculative, or leftover debug changes.
- [ ] I reviewed all generated code and comments for accuracy.
- [ ] No secrets, credentials, or machine-specific paths are included.
- [ ] `cargo test --workspace --lib --bins` passes.
- [ ] `bun run test:e2e` passes (if desktop UI, startup, or scene rendering changed).
- [ ] `bun run check:duplicates` passes (under 1% threshold).
- [ ] Docs (`README.md`, `AGENTS.md`, comments) updated for behavior or workflow changes.
- [ ] New or changed user-facing text is updated in all i18n locales (`packages/i18n`).
- [ ] Icons (if any) were added via `bun run gen:icons`; `packages/ui/src/lucide.rs` was not hand-edited.
