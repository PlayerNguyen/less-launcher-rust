//! Checks repository Rust files against the rules in `AGENTS.md`.
//!
//! Rules enforced:
//! - Test files are named `test_<source>.rs` and live beside the source file they test
//!   (for example `main.rs` -> `test_main.rs`).
//! - Source `.rs` files are at most 150 lines, excluding test files, `mod.rs` and index barrels
//!   (`lib.rs` / `index.rs`).
//! - Tests are not kept inline in source files; they belong in a sibling `test_<name>.rs` file.
//!
//! Usage:
//!   bun scripts/check-rust-rules/index.ts
//!   bun scripts/check-rust-rules/index.ts --base <git-ref>   # check Rust files added since <git-ref>

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, relative, sep } from "node:path";

const ROOT = join(import.meta.dir, "../..");
const MAX_LINES = 150;
const BARREL_NAMES = new Set(["mod.rs", "lib.rs", "index.rs"]);
const IGNORED_DIRS = new Set(["target", "node_modules", ".git", ".tmp"]);
const TEST_FILE_RE = /^test_.+\.rs$/;
const INLINE_TEST_MODULE_RE =
  /#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\](?:\s*#\s*\[[^\]]*\])*\s*mod\s+\w+\s*\{/;
const TEST_ATTRIBUTE_RE = /#\s*\[\s*test\s*\]/;

export type Violation = { file: string; rule: string; message: string };

export function parseArgs(argv: string[]): { base?: string } {
  let base: string | undefined;
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg === "--base") {
      base = argv[index + 1];
      index += 1;
      if (!base) {
        throw new Error("--base requires a git ref");
      }
    } else if (arg === "--help" || arg === "-h") {
      console.log("Usage: bun scripts/check-rust-rules/index.ts [--base <git-ref>]");
      process.exit(0);
    } else {
      throw new Error(`unknown argument: ${arg}`);
    }
  }
  return { base };
}

function runGit(args: string[]): string {
  const result = Bun.spawnSync(["git", ...args], {
    cwd: ROOT,
    stdout: "pipe",
    stderr: "pipe",
  });
  if (result.exitCode !== 0) {
    const stderr = result.stderr.toString().trim();
    throw new Error(`git ${args.join(" ")} failed: ${stderr}`);
  }
  return result.stdout.toString();
}

function listAllRustFiles(): string[] {
  const files: string[] = [];
  function walk(dir: string): void {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      if (entry.isDirectory()) {
        if (!IGNORED_DIRS.has(entry.name)) {
          walk(join(dir, entry.name));
        }
      } else if (entry.isFile() && entry.name.endsWith(".rs")) {
        files.push(join(dir, entry.name));
      }
    }
  }
  for (const rootDir of ["apps", "packages"]) {
    const full = join(ROOT, rootDir);
    if (existsSync(full)) {
      walk(full);
    }
  }
  return files;
}

function listAddedRustFiles(base: string): string[] {
  const output = runGit([
    "diff",
    "--name-only",
    "--diff-filter=A",
    `${base}...HEAD`,
    "--",
    "*.rs",
  ]);
  return output
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((file) => join(ROOT, file))
    .filter((file) => existsSync(file));
}

export function lineCount(file: string): number {
  const content = readFileSync(file, "utf8");
  if (content.length === 0) {
    return 0;
  }
  const lines = content.split(/\r?\n/);
  return content.endsWith("\n") ? lines.length - 1 : lines.length;
}

function displayPath(file: string): string {
  return relative(ROOT, file).split(sep).join("/");
}

export function checkFile(file: string, violations: Violation[]): void {
  const rel = displayPath(file);
  const name = basename(file);
  const dir = dirname(file);
  const content = readFileSync(file, "utf8");
  const isTestFile = TEST_FILE_RE.test(name);

  if (isTestFile) {
    const sourceName = name.replace(/^test_/, "");
    if (!existsSync(join(dir, sourceName))) {
      violations.push({
        file: rel,
        rule: "test-placement",
        message: `test file must live beside ${sourceName}`,
      });
    }
    return;
  }

  const inTestsDirectory = rel.split("/").includes("tests");
  if (
    (inTestsDirectory && name !== "mod.rs") ||
    (!BARREL_NAMES.has(name) && TEST_ATTRIBUTE_RE.test(content) && !INLINE_TEST_MODULE_RE.test(content))
  ) {
    violations.push({
      file: rel,
      rule: "test-naming",
      message: "test files must be named test_<name>.rs beside the code they test",
    });
  }

  if (INLINE_TEST_MODULE_RE.test(content)) {
    violations.push({
      file: rel,
      rule: "inline-tests",
      message: "move inline #[cfg(test)] mod tests to a sibling test_<name>.rs file",
    });
  }

  if (BARREL_NAMES.has(name)) {
    return;
  }

  const lines = lineCount(file);
  if (lines > MAX_LINES) {
    violations.push({
      file: rel,
      rule: "file-length",
      message: `${lines} lines exceeds the ${MAX_LINES}-line limit; split by responsibility`,
    });
  }
}

export function main(): void {
  const { base } = parseArgs(process.argv.slice(2));
  const usableBase = base && !/^0+$/.test(base) ? base : undefined;
  const files = usableBase ? listAddedRustFiles(usableBase) : listAllRustFiles();
  const violations: Violation[] = [];
  for (const file of files) {
    checkFile(file, violations);
  }

  if (violations.length === 0) {
    console.log(`Rust rules OK (${files.length} files checked).`);
    return;
  }

  console.error(`Found ${violations.length} Rust rule violation(s):`);
  for (const violation of violations) {
    console.error(`- [${violation.rule}] ${violation.file}: ${violation.message}`);
  }
  process.exit(1);
}

if (import.meta.main) {
  main();
}
