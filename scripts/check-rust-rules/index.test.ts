import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { checkFile, lineCount, parseArgs, type Violation } from "./index";

function withTempDir(run: (dir: string) => void): void {
  const dir = mkdtempSync(join(tmpdir(), "check-rust-rules-"));
  try {
    run(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

describe("parseArgs", () => {
  test("parses --base and rejects invalid input", () => {
    expect(parseArgs(["--base", "origin/main"])).toEqual({ base: "origin/main" });
    expect(parseArgs([])).toEqual({ base: undefined });
    expect(() => parseArgs(["--base"])).toThrow("--base requires a git ref");
    expect(() => parseArgs(["--other"])).toThrow("unknown argument: --other");
  });
});

describe("lineCount", () => {
  test("counts lines with and without trailing newline", () => {
    withTempDir((dir) => {
      const file = join(dir, "source.rs");
      writeFileSync(file, "fn main() {}\n");
      expect(lineCount(file)).toBe(1);
      writeFileSync(file, "fn main() {}");
      expect(lineCount(file)).toBe(1);
      writeFileSync(file, "");
      expect(lineCount(file)).toBe(0);
    });
  });
});

describe("checkFile", () => {
  test("accepts a short production source file", () => {
    withTempDir((dir) => {
      const file = join(dir, "source.rs");
      writeFileSync(file, "fn production() {}\n");
      const violations: Violation[] = [];
      checkFile(file, violations);
      expect(violations).toEqual([]);
    });
  });

  test("reports files longer than 150 lines", () => {
    withTempDir((dir) => {
      const file = join(dir, "long.rs");
      writeFileSync(file, `${"// filler\n".repeat(151)}fn production() {}\n`);
      const violations: Violation[] = [];
      checkFile(file, violations);
      expect(violations.map((violation) => violation.rule)).toContain("file-length");
    });
  });

  test("reports inline tests and misplaced test files", () => {
    withTempDir((dir) => {
      const inline = join(dir, "inline.rs");
      writeFileSync(inline, "#[cfg(test)]\nmod tests {\n    #[test]\n    fn works() {}\n}\n");
      const inlineViolations: Violation[] = [];
      checkFile(inline, inlineViolations);
      expect(inlineViolations.map((violation) => violation.rule)).toContain("inline-tests");

      const testFile = join(dir, "test_missing.rs");
      writeFileSync(testFile, "#[test]\nfn works() {}\n");
      const placementViolations: Violation[] = [];
      checkFile(testFile, placementViolations);
      expect(placementViolations.map((violation) => violation.rule)).toContain("test-placement");

      writeFileSync(join(dir, "missing.rs"), "fn missing() {}\n");
      const placedViolations: Violation[] = [];
      checkFile(testFile, placedViolations);
      expect(placedViolations).toEqual([]);
    });
  });
});
