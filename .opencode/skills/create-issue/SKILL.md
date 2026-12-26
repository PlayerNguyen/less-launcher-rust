---
name: create-issue
description: Use whenever the user or an agent wants to create, draft, or edit a GitHub issue for Less Launcher. Enforces English-only content, the repository's sentence-style issue titles, the standard issue description template, duplicate search, and publishing through GitHub CLI.
---

# Create Issue

Every Less Launcher issue is written in English, uses a searchable sentence-style title that matches
existing issues, and follows the issue description template.

## Workflow

1. **Search existing issues first**

   ```sh
   gh issue list --repo PlayerNguyen/less-launcher-rust --state all --limit 50 --search "<keywords>"
   ```

   If one matches, share its URL and offer to add the new details there instead of opening a
   duplicate.

2. **Collect the facts** - what the user was doing, what happened, expected behavior, numbered
   reproduction steps, environment (version/build environment, OS, platform, area), frequency,
   workarounds, suspected cause, and relevant logs or file paths. Use `Not provided` or
   `Unavailable: <reason>` for missing values; never invent details. Redact secrets, tokens, and
   private paths.

3. **Write the title** matching the existing repo style (see `references/title-style.md`):
   - English only, single line, no trailing period.
   - A short descriptive sentence about the symptom or request, in sentence case (capitalize only
     the first word and proper nouns): `Terminal window appears when launching Minecraft on Windows`.
   - Never add prefixes or tags such as `feat:`, `fix:`, `bug:`, `windows:`, or `[bug]`.
   - Put specifics (versions, file paths, error text) in the body, not in the title.

4. **Fill in the description template** from `references/issue-template.md`:
   - Keep every section heading exactly as written and in order.
   - Replace every HTML comment placeholder; do not leave empty sections or placeholder text.
   - Use short sentences and bullets. Include exact errors, logs (around 40 lines max), or file
     paths only when they help reproduce or fix the issue.
   - For feature requests, describe the current limitation under `Actual Behavior` and the desired
     change under `Expected Behavior`.

5. **Publish with GitHub CLI** after the user asked to create the issue. If the request was only to
   draft it, show the final title and body instead.

   Write the body to a temporary markdown file so newlines and code fences survive, then run:

   ```sh
   gh issue create --repo PlayerNguyen/less-launcher-rust --title "<title>" --body-file <file> --label bug
   ```

   - Check `gh label list --repo PlayerNguyen/less-launcher-rust` before choosing labels; use `bug`
     for defects, `enhancement` for feature requests, and omit labels when unsure.
   - Report the created issue URL to the user.
   - If `gh` is not installed or authenticated, give the exact prepared title and body so the user
     can submit them from an authenticated machine.

## Rules

- Never write an issue in a language other than English.
- Never publish a title with a conventional-commit style prefix or an issue without the template
  sections filled in.
- Do not include secrets, credentials, API keys, or machine-specific absolute paths.
- Keep the issue scoped to one bug or request; split unrelated findings into separate issues.
