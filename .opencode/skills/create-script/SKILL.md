---
name: create-script
description: Use whenever the user or an agent adds or edits an automation script under scripts/ in Less Launcher. Enforces the scripts/<script-name>/index.ts folder layout, colocated Bun unit tests, testable TypeScript structure, reference updates, and verification steps.
---

# Create Script

Every repository automation script lives in its own folder under `scripts/` and ships with
colocated Bun unit tests.

## Required structure

```text
scripts/<script-name>/
  index.ts        # executable CLI entry point and exported helpers
  index.test.ts   # unit tests for index.ts
  <helper>.ts     # optional shared helpers
  <helper>.test.ts
```

- Use kebab-case for the script folder name, for example `scripts/check-rust-docs/index.ts`.
- Never add a loose top-level `scripts/<name>.ts` or `scripts/<name>.mjs` file.
- Keep tests inside the same script folder, beside the code they test.

## Implementation rules

- Write TypeScript. Keep comments and user-facing output in English.
- Resolve the repository root from `import.meta.dir` using the script's folder depth, usually
  `join(import.meta.dir, "../..")`.
- Separate pure/testable helpers from the CLI entry point. Export helpers and parsers needed by
  tests instead of hiding all logic inside `main()`.
- Guard CLI execution so importing the module in tests does not run `main()`:

  ```ts
  if (import.meta.main) {
    main();
  }
  ```

- Throw clear errors for invalid CLI arguments. Use `bun scripts/<script-name>/index.ts` in usage
  strings and help text.
- Avoid real network calls, repository writes, or global environment mutation in tests. Use
  temporary directories (`mkdtempSync(join(tmpdir(), ...))`) and clean them up with
  `rmSync(..., { recursive: true, force: true })`.

## Unit tests

- Add a colocated test file such as `index.test.ts` using `bun:test`
  (`describe`, `expect`, `test`).
- Cover argument parsing, valid cases, error/edge cases, and important pure helpers. Do not only
  smoke-test imports.
- Export whatever the test needs from `index.ts` or a sibling helper module.
- Run tests from the repository root:

  ```sh
  bun test scripts
  ```

## Wiring and references

- Register a new user-facing command in `package.json` `scripts`, pointing at
  `bun scripts/<script-name>/index.ts`.
- Update any workflow, composite action, documentation, skill, or generated-file header that
  references the old or new script path.
- Do not create a separate `tsconfig.json`; root `tsconfig.json` already includes
  `scripts/**/*.ts`, and `bunfig.toml` points Bun tests at `scripts`.

## Verify before finishing

```sh
bun test scripts
bun --bun x tsc --noEmit -p tsconfig.json
```

For scripts that mutate repository files, run the script itself (or its pure render function) and
review that only the intended generated output changed.
