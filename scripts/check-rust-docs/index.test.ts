import { describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import {
  checkDoc,
  checkFile,
  findTestModuleRanges,
  maskRustLines,
  parseArgs,
  type Violation,
} from "./index";

const COMPLETE_DOC = [
  "Adds two numbers together.",
  "",
  "# Arguments",
  "",
  "* `left` - First addend.",
  "* `right` - Second addend.",
  "",
  "# Returns",
  "",
  "The sum of both numbers.",
  "",
  "# Examples",
  "",
  "```rust",
  "assert_eq!(add(1, 2), 3);",
  "```",
];

function withTempDir(run: (dir: string) => void): void {
  const dir = mkdtempSync(join(tmpdir(), "check-rust-docs-"));
  try {
    run(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

describe("parseArgs", () => {
  test("collects repeated --path values and --base", () => {
    expect(
      parseArgs(["--path", "packages/core", "--path", "apps/desktop", "--base", "main"]),
    ).toEqual({
      base: "main",
      paths: ["packages/core", "apps/desktop"],
    });
  });

  test("rejects missing values and unknown flags", () => {
    expect(() => parseArgs(["--path"])).toThrow("--path requires a file or directory");
    expect(() => parseArgs(["--base"])).toThrow("--base requires a git ref");
    expect(() => parseArgs(["--unknown"])).toThrow("unknown argument: --unknown");
  });
});

describe("checkDoc", () => {
  test("accepts complete rustdoc sections", () => {
    expect(checkDoc("add", COMPLETE_DOC, 1, "src/lib.rs")).toEqual([]);
  });

  test("reports missing docs", () => {
    expect(checkDoc("add", [], 3, "src/lib.rs")).toEqual([
      {
        file: expect.any(String),
        line: 3,
        fnName: "add",
        rule: "missing-doc",
        message: expect.any(String),
      },
    ]);
  });

  test("reports missing sections and non-code examples", () => {
    const violations = checkDoc(
      "add",
      ["Adds two numbers.", "", "# Arguments", "", "* `left` - First addend.", "", "# Examples", "", "none"],
      5,
      "src/lib.rs",
    );
    const rules = violations.map((violation) => violation.rule);
    expect(rules).toContain("missing-returns");
    expect(rules).toContain("missing-example-code");
  });
});

describe("Rust source scanning", () => {
  test("masks comments, strings and char literals without hiding lifetimes", () => {
    const masked = maskRustLines(
      [
        "/// doc brace }",
        "fn demo<'a>(value: &'a str) {",
        `    let text = "} not a brace";`,
        "    let ch = '}';",
        "}",
      ].join("\n"),
    );
    expect(masked[1]).toContain("'a");
    expect(masked[1]).toContain("{");
    expect(masked[2]).not.toContain("}");
    expect(masked[4]).toContain("}");
  });

  test("finds inline test module ranges through nested braces", () => {
    const source = [
      "fn production() {",
      "}",
      "#[cfg(test)]",
      "mod tests {",
      "    fn helper() {",
      '        let text = "}";',
      "    }",
      "}",
      "fn after_tests() {",
      "}",
    ].join("\n");
    const masked = maskRustLines(source);
    expect(findTestModuleRanges(masked)).toEqual([[3, 7]]);
  });

  test("checks production functions and ignores test modules", () => {
    withTempDir((dir) => {
      const file = join(dir, "demo.rs");
      writeFileSync(
        file,
        [
          "fn documented() {}",
          "",
          "#[cfg(test)]",
          "mod tests {",
          "    fn helper() {}",
          "}",
        ].join("\n"),
      );
      const violations: Violation[] = [];
      checkFile(file, violations);
      expect(violations).toHaveLength(1);
      expect(violations[0]?.fnName).toBe("documented");
    });
  });
});
