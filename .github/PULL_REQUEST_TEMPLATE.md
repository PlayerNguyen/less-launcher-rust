<!-- Please write all of this in English otherwise your Pull request or Issue will not be considered -->
<!-- The # Summary section below is used to generate release notes. Keep each "## <Area>" heading
     as a business area and write one concise top-level bullet per user-facing change.
     Release notes are always in English. -->

# Summary

## <Area in business>
- Write in simple, concise words.

# Tests
<!-- Commands run and results. -->

-

# AI checklist
- [ ] Diff is scoped to the task; no unrelated, speculative, or leftover debug changes.
- [ ] I reviewed all generated code and comments for accuracy.
- [ ] No secrets, credentials, or machine-specific paths are included.
- [ ] `cargo test --workspace --lib --bins` passes.
- [ ] `bun run test:e2e` passes (if desktop UI, startup, or scene rendering changed).
- [ ] `bun run check:duplicates` passes (under 1% threshold).
- [ ] Docs (`README.md`, `AGENTS.md`, comments) updated for behavior or workflow changes.
- [ ] New or changed user-facing text is updated in all i18n locales (`packages/i18n`).
- [ ] Icons (if any) were added via `bun run gen:icons`; `packages/ui/src/lucide.rs` was not hand-edited.

# Screenshots
<!-- Required for any View / UI changes (new views, layout, components, visual states or themes).
     If this PR changes any View / UI, you must fill in this section with screenshots and push
     them to the current PR description before merging. -->
