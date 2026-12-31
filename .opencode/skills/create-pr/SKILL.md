---
name: create-pr
description: Use whenever the user or an agent wants to create, draft, or edit a pull request for Less Launcher. Enforces English-only content, the `.github/PULL_REQUEST_TEMPLATE.md` structure, release-note-ready Summary areas, verified AI checklist items, and UI screenshots.
---

# Create Pull Request

Every Less Launcher pull request is written in English and follows
`.github/PULL_REQUEST_TEMPLATE.md`. The `# Summary` section is parsed by
`scripts/gen-release-notes/` to generate release notes, so its heading and bullet format matters.

## Workflow

1. **Inspect the branch first**

   - Confirm the base branch and current branch, then review the complete diff and commit list:

     ```sh
     git status --short --branch
     git log --oneline <base>..HEAD
     git diff --stat <base>...HEAD
     ```

   - Identify user-facing behavior changes, testing impact, documentation changes, and whether any
     View/UI state changed (which requires screenshots).
   - Never create a PR with unresolved merge conflicts or an unexplained dirty working tree.

2. **Run and record verification**

   Run the checks relevant to the change and use their real results in `# Tests`:

   ```sh
   cargo test --workspace --lib --bins
   bun run test:e2e                 # desktop UI, startup, or scene rendering changes
   bun run check:duplicates
   bun test scripts                 # script changes
   bun run check:rust-docs          # Rust doc changes
   ```

   Additional checks such as `bun --bun x tsc --noEmit -p tsconfig.json`,
   `cargo test --workspace --doc`, or `cargo check --workspace` should be included when relevant.
   Only check an AI checklist item after actually verifying it.

3. **Fill out the PR body from the template**

   Start from `.github/PULL_REQUEST_TEMPLATE.md` and keep these sections in order:

   - `# Summary`
     - Group changes under `## <Area>` headings representing business areas, for example
       `## Instances`, `## Launcher`, `## Java`, `## Settings`.
     - Use one concise top-level `- ...` bullet per user-facing change. Only top-level bullets in
       `# Summary` become release notes; nested bullets and other sections are ignored.
     - Write release notes in simple, concise English. Do not leave placeholder text such as
       `- Write in simple, concise words.` or `<Area in business>`.
     - Remove HTML template comments from the final body.
   - `# Tests`
     - List the exact commands run and their results (for example `cargo test --workspace --lib --bins` → pass).
     - Replace the empty `-` placeholder; do not claim commands that were not run.
   - `# AI checklist`
     - Mark an item `[x]` only when verified: scoped diff, reviewed generated output, no secrets or
       machine-specific paths, tests/e2e/duplicates passing, docs updated, i18n locales updated for
       user-facing text, and icons generated through `bun run gen:icons` rather than hand-edited.
   - `# Screenshots`
     - Required for any View/UI change: new views, layout, components, visual states, themes.
     - Push screenshots to the PR branch (for example under `docs/images/pr-<number>/`) and embed
       them in the PR body, or attach them in the PR before merging.
     - For non-UI changes, write `Not applicable (no UI changes).` instead of leaving the section
       blank.

4. **Create or update the PR with GitHub CLI**

   Write the finished body to a temporary Markdown file so newlines and code fences survive.

   ```sh
   gh pr create --repo PlayerNguyen/less-launcher-rust \
     --base main --head <branch> \
     --title "<title>" --body-file <file>
   ```

   - Use a concise English PR title matching repository history, such as
     `feat(discovery): add Modrinth resource browsing`.
   - If the user asked only for a draft, show the final title and body without publishing.
   - To update an existing PR after pushing screenshots or fixes:

     ```sh
     gh pr edit <number> --body-file <file>
     ```

   - Report the PR URL when created or updated.
   - If `gh` is unavailable or unauthenticated, provide the exact title and body so the user can
     create the PR manually.

## Rules

- Never write the PR title or body in a language other than English.
- Never leave template HTML comments, placeholder headings, empty bullets, or unverified checked
  checklist items.
- Do not include secrets, tokens, credentials, or machine-specific absolute paths.
- Keep the PR scoped to one task; call out unrelated changes instead of silently bundling them.
- UI/View PRs without screenshots in the description are not ready to merge.
