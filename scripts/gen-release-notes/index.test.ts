import { describe, expect, test } from "bun:test";

import { parseArgs, prNumbersFromMessage, usage } from "./index";

describe("parseArgs", () => {
  test("parses all flags", () => {
    expect(
      parseArgs(
        [
          "--version",
          "v0.2.0",
          "--previous",
          "v0.1.0",
          "--repo",
          "owner/repo",
          "--out-dir",
          ".tmp/notes",
        ],
        {},
      ),
    ).toEqual({
      version: "v0.2.0",
      previous: "v0.1.0",
      repo: "owner/repo",
      outDir: ".tmp/notes",
    });
  });

  test("falls back to environment values and defaults", () => {
    expect(
      parseArgs([], {
        GITHUB_REF_NAME: "v0.3.0",
        GITHUB_REPOSITORY: "PlayerNguyen/less-launcher-rust",
      }),
    ).toEqual({
      version: "v0.3.0",
      previous: undefined,
      repo: "PlayerNguyen/less-launcher-rust",
      outDir: ".tmp/release-notes",
    });
  });

  test("rejects missing and malformed arguments", () => {
    expect(() => parseArgs([], {})).toThrow("--version is required");
    expect(() => parseArgs(["--version", "v1.0.0", "extra"], {})).toThrow("unexpected argument");
    expect(() => parseArgs(["--version"], {})).toThrow("--version requires a value");
    expect(() => parseArgs(["--version", "--previous", "v0.1.0"], {})).toThrow(
      "--version requires a value",
    );
  });

  test("documents the new script path in usage", () => {
    expect(usage()).toContain("bun scripts/gen-release-notes/index.ts");
  });
});

describe("prNumbersFromMessage", () => {
  test("extracts squash-merge PR numbers", () => {
    expect(prNumbersFromMessage("feat: add thing (#42)\n\nBody")).toEqual([42]);
    expect(prNumbersFromMessage("fix: something (#7) and follow-up (#9)")).toEqual([7, 9]);
  });

  test("extracts merge-commit PR numbers", () => {
    expect(prNumbersFromMessage("Merge pull request #123 from owner/branch\n\nTitle")).toEqual([
      123,
    ]);
  });

  test("returns an empty list when no PR reference exists", () => {
    expect(prNumbersFromMessage("chore: direct commit")).toEqual([]);
  });
});
