//! Checks that every production Rust function has rustdoc documentation.
//!
//! Rules enforced:
//! - Test files (`test_*.rs`, files under `tests/`) and test items (`#[test]`, `#[cfg(test)]`)
//!   are ignored.
//! - Every `fn` (free function, trait method and impl method) has a `///` doc comment.
//! - The doc comment has a non-empty summary, `# Arguments`, `# Returns` and `# Examples`
//!   sections, and `# Examples` contains a fenced Rust code block.
//!
//! Usage:
//!   bun scripts/check-rust-docs/index.ts
//!   bun scripts/check-rust-docs/index.ts --path packages/core
//!   bun scripts/check-rust-docs/index.ts --base <git-ref>   # check changed Rust files since <git-ref>

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join, relative, sep } from "node:path";

const ROOT = join(import.meta.dir, "../..");
const IGNORED_DIRS = new Set(["target", "node_modules", ".git", ".tmp"]);
const TEST_FILE_RE = /^test_.+\.rs$/;

export type Violation = { file: string; line: number; fnName: string; rule: string; message: string };

export type ParsedArgs = { base?: string; paths: string[] };

export function parseArgs(argv: string[]): ParsedArgs {
  const paths: string[] = [];
  let base: string | undefined;
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg === "--base") {
      base = argv[index + 1];
      index += 1;
      if (!base) {
        throw new Error("--base requires a git ref");
      }
    } else if (arg === "--path") {
      const path = argv[index + 1];
      index += 1;
      if (!path) {
        throw new Error("--path requires a file or directory");
      }
      paths.push(path);
    } else if (arg === "--help" || arg === "-h") {
      console.log(
        "Usage: bun scripts/check-rust-docs/index.ts [--path <file-or-dir>]... [--base <git-ref>]",
      );
      process.exit(0);
    } else {
      throw new Error(`unknown argument: ${arg}`);
    }
  }
  return { base, paths };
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

function walkRustFiles(target: string, files: string[]): void {
  if (!existsSync(target)) {
    return;
  }
  if (target.endsWith(".rs")) {
    files.push(target);
    return;
  }
  let entries;
  try {
    entries = readdirSync(target, { withFileTypes: true });
  } catch {
    return;
  }
  for (const entry of entries) {
    if (entry.isDirectory()) {
      if (!IGNORED_DIRS.has(entry.name)) {
        walkRustFiles(join(target, entry.name), files);
      }
    } else if (entry.isFile() && entry.name.endsWith(".rs")) {
      files.push(join(target, entry.name));
    }
  }
}

function listAllRustFiles(): string[] {
  const files: string[] = [];
  for (const rootDir of ["apps", "packages"]) {
    const full = join(ROOT, rootDir);
    if (existsSync(full)) {
      walkRustFiles(full, files);
    }
  }
  return files;
}

function listChangedRustFiles(base: string): string[] {
  const output = runGit([
    "diff",
    "--name-only",
    "--diff-filter=ACMR",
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

function listRequestedRustFiles(paths: string[]): string[] {
  const files: string[] = [];
  for (const path of paths) {
    const target = join(ROOT, path);
    if (!existsSync(target)) {
      throw new Error(`path does not exist: ${path}`);
    }
    walkRustFiles(target, files);
  }
  return files;
}

function isTestFile(file: string): boolean {
  const rel = displayPath(file);
  const name = basename(file);
  return TEST_FILE_RE.test(name) || rel.split("/").includes("tests");
}

function displayPath(file: string): string {
  return relative(ROOT, file).split(sep).join("/");
}

/**
 * Returns source lines with comments and string/character literal contents blanked out.
 * Braces and keywords inside literals or comments no longer confuse the scanner.
 */
export function maskRustLines(content: string): string[] {
  const lines = content.split(/\r?\n/);
  const masked: string[] = [];
  let inBlockComment = false;
  let rawStringHashes: number | null = null;

  for (const line of lines) {
    let out = "";
    let index = 0;
    while (index < line.length) {
      if (inBlockComment) {
        const end = line.indexOf("*/", index);
        if (end === -1) {
          out += " ".repeat(line.length - index);
          index = line.length;
        } else {
          out += " ".repeat(end + 2 - index);
          index = end + 2;
          inBlockComment = false;
        }
        continue;
      }
      if (rawStringHashes !== null) {
        const closing = `"${"#".repeat(rawStringHashes)}`;
        const end = line.indexOf(closing, index);
        if (end === -1) {
          out += " ".repeat(line.length - index);
          index = line.length;
        } else {
          out += " ".repeat(end + closing.length - index);
          index = end + closing.length;
          rawStringHashes = null;
        }
        continue;
      }
      const rest = line.slice(index);
      if (rest.startsWith("//")) {
        out += " ".repeat(rest.length);
        break;
      }
      if (rest.startsWith("/*")) {
        inBlockComment = true;
        out += "  ";
        index += 2;
        continue;
      }
      const rawMatch = rest.match(/^r(#*)"/);
      if (rawMatch) {
        rawStringHashes = rawMatch[1].length;
        out += " ".repeat(rawMatch[0].length);
        index += rawMatch[0].length;
        continue;
      }
      const ch = line[index];
      if (ch === '"') {
        out += " ";
        index += 1;
        while (index < line.length) {
          if (line[index] === "\\") {
            out += "  ";
            index += 2;
            continue;
          }
          if (line[index] === '"') {
            out += " ";
            index += 1;
            break;
          }
          out += " ";
          index += 1;
        }
        continue;
      }
      if (ch === "'") {
        const charLiteral = rest.match(
          /^'(?:\\u\{[0-9a-fA-F]+\}|\\x[0-9a-fA-F]{2}|\\.|[^'\\])'/,
        );
        if (charLiteral) {
          out += " ".repeat(charLiteral[0].length);
          index += charLiteral[0].length;
          continue;
        }
      }
      out += ch;
      index += 1;
    }
    masked.push(out);
  }
  return masked;
}

export function findTestModuleRanges(masked: string[]): Array<[number, number]> {
  const ranges: Array<[number, number]> = [];
  let pendingCfgTest = false;
  for (let lineIndex = 0; lineIndex < masked.length; lineIndex += 1) {
    const code = masked[lineIndex];
    const hasCfgTest = /#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]/.test(code);
    if (hasCfgTest) {
      pendingCfgTest = true;
    }
    if (!pendingCfgTest) {
      continue;
    }
    if (hasCfgTest && !/\bmod\s+\w+\s*\{/.test(code)) {
      const withoutAttr = code.replace(/#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]/, "");
      if (withoutAttr.trim() === "" || /^\s*#/.test(withoutAttr)) {
        continue;
      }
    }
    if (!hasCfgTest && (/^\s*#/.test(code) || code.trim() === "")) {
      continue;
    }
    pendingCfgTest = false;
    if (/\bmod\s+\w+\s*\{/.test(code)) {
      let depth = 0;
      let started = false;
      let end = lineIndex;
      for (let i = lineIndex; i < masked.length; i += 1) {
        for (const char of masked[i]) {
          if (char === "{") {
            depth += 1;
            started = true;
          } else if (char === "}") {
            depth -= 1;
          }
        }
        if (started && depth === 0) {
          end = i;
          break;
        }
      }
      ranges.push([lineIndex, end]);
      lineIndex = end;
    }
  }
  return ranges;
}

function inRanges(lineIndex: number, ranges: Array<[number, number]>): boolean {
  return ranges.some(([start, end]) => lineIndex >= start && lineIndex <= end);
}

type DocInfo = {
  lines: string[];
  attributes: string[];
};

function collectDoc(lines: string[], fnLine: number): DocInfo {
  const docLines: string[] = [];
  const attributes: string[] = [];
  let index = fnLine - 1;
  let attributeDepth = 0;
  while (index >= 0) {
    const raw = lines[index];
    const trimmed = raw.trim();
    if (attributeDepth > 0) {
      attributes.unshift(trimmed);
      if (trimmed.includes("[")) {
        attributeDepth -= 1;
      }
      index -= 1;
      continue;
    }
    if (trimmed.startsWith("///")) {
      docLines.unshift(trimmed.slice(3).replace(/^ ?/, ""));
      index -= 1;
      continue;
    }
    if (trimmed.startsWith("#[") || trimmed.startsWith("#![")) {
      attributes.unshift(trimmed);
      if (!trimmed.endsWith("]")) {
        attributeDepth += 1;
      }
      index -= 1;
      continue;
    }
    if (trimmed.startsWith("//") && !trimmed.startsWith("///")) {
      index -= 1;
      continue;
    }
    break;
  }
  return { lines: docLines, attributes };
}

function isSkippedFunction(attributes: string[]): boolean {
  return attributes.some(
    (attribute) =>
      /#\s*\[\s*test\s*\]/.test(attribute) ||
      /#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]/.test(attribute),
  );
}

function sectionBody(docLines: string[], heading: string): string | null {
  const index = docLines.findIndex(
    (line) => line.trim().toLowerCase() === `# ${heading}`.toLowerCase(),
  );
  if (index === -1) {
    return null;
  }
  const body: string[] = [];
  for (let i = index + 1; i < docLines.length; i += 1) {
    const trimmed = docLines[i].trim();
    if (trimmed.startsWith("#")) {
      break;
    }
    body.push(trimmed);
  }
  return body.join("\n").trim();
}

function hasRustExample(docLines: string[]): boolean {
  const index = docLines.findIndex((line) => line.trim().toLowerCase() === "# examples");
  if (index === -1) {
    return false;
  }
  for (let i = index + 1; i < docLines.length; i += 1) {
    const trimmed = docLines[i].trim();
    if (trimmed.startsWith("```")) {
      const info = trimmed.slice(3).trim().toLowerCase();
      if (info.startsWith("rust") || info === "" || info === "ignore" || info === "no_run") {
        for (let j = i + 1; j < docLines.length; j += 1) {
          if (docLines[j].trim().startsWith("```")) {
            return j > i + 1;
          }
        }
      }
      return false;
    }
  }
  return false;
}

export function checkDoc(
  fnName: string,
  docLines: string[],
  line: number,
  file: string,
): Violation[] {
  const rel = displayPath(file);
  const violations: Violation[] = [];
  if (docLines.length === 0) {
    violations.push({
      file: rel,
      line,
      fnName,
      rule: "missing-doc",
      message: "function is missing a /// doc comment",
    });
    return violations;
  }

  const firstHeading = docLines.findIndex((docLine) => docLine.trim().startsWith("#"));
  const summaryLines = (firstHeading === -1 ? docLines : docLines.slice(0, firstHeading))
    .map((docLine) => docLine.trim())
    .filter(Boolean);
  if (summaryLines.length === 0) {
    violations.push({
      file: rel,
      line,
      fnName,
      rule: "missing-summary",
      message: "doc comment needs a summary before the first section heading",
    });
  }

  for (const heading of ["Arguments", "Returns", "Examples"]) {
    const body = sectionBody(docLines, heading);
    if (body === null) {
      violations.push({
        file: rel,
        line,
        fnName,
        rule: `missing-${heading.toLowerCase()}`,
        message: `doc comment needs a # ${heading} section`,
      });
    } else if (body.length === 0) {
      violations.push({
        file: rel,
        line,
        fnName,
        rule: `empty-${heading.toLowerCase()}`,
        message: `# ${heading} section must explain its content`,
      });
    }
  }

  if (!hasRustExample(docLines)) {
    violations.push({
      file: rel,
      line,
      fnName,
      rule: "missing-example-code",
      message: "# Examples needs a fenced Rust code block",
    });
  }
  return violations;
}

const FN_RE =
  /^\s*(?:pub(?:\s*\([^)]*\))?\s+)?(?:default\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern(?:\s+"[^"]*")?\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)/;

export function checkFile(file: string, violations: Violation[]): void {
  if (isTestFile(file)) {
    return;
  }
  const content = readFileSync(file, "utf8");
  const lines = content.split(/\r?\n/);
  const masked = maskRustLines(content);
  const testRanges = findTestModuleRanges(masked);

  for (let lineIndex = 0; lineIndex < masked.length; lineIndex += 1) {
    if (inRanges(lineIndex, testRanges)) {
      continue;
    }
    const match = masked[lineIndex].match(FN_RE);
    if (!match) {
      continue;
    }
    const { lines: docLines, attributes } = collectDoc(lines, lineIndex);
    if (isSkippedFunction(attributes)) {
      continue;
    }
    violations.push(...checkDoc(match[1], docLines, lineIndex + 1, file));
  }
}

export function main(): void {
  const { base, paths } = parseArgs(process.argv.slice(2));
  const usableBase = base && !/^0+$/.test(base) ? base : undefined;
  let files: string[];
  if (paths.length > 0) {
    files = listRequestedRustFiles(paths);
  } else if (usableBase) {
    files = listChangedRustFiles(usableBase);
  } else {
    files = listAllRustFiles();
  }
  files = [...new Set(files)].filter((file) => !isTestFile(file)).sort();

  const violations: Violation[] = [];
  for (const file of files) {
    checkFile(file, violations);
  }

  if (violations.length === 0) {
    console.log(`Rust docs OK (${files.length} files checked).`);
    return;
  }

  console.error(`Found ${violations.length} Rust doc violation(s):`);
  for (const violation of violations) {
    console.error(
      `- [${violation.rule}] ${violation.file}:${violation.line} fn ${violation.fnName}: ${violation.message}`,
    );
  }
  process.exit(1);
}

if (import.meta.main) {
  main();
}
