import { describe, expect, test } from "bun:test";

import {
  badge,
  modelFromEnv,
  parsePairs,
  readSummaryFiles,
  renderJobSummary,
  stripAnsi,
  truncateLog,
} from "./job-summary.mjs";

describe("parsePairs", () => {
  test("parses key=value lines, keeps equals in values and skips invalid lines", () => {
    const input = ["Checkout=success", "  Test = failure ", "no separator", "=missing key", ""].join(
      "\n",
    );
    expect(parsePairs(input)).toEqual([
      ["Checkout", "success"],
      ["Test", "failure"],
    ]);
    expect(parsePairs("Release URL=https://example.com?tag=v1&draft=0")).toEqual([
      ["Release URL", "https://example.com?tag=v1&draft=0"],
    ]);
    expect(parsePairs(undefined)).toEqual([]);
  });
});

describe("badges and logs", () => {
  test("maps statuses to readable badges and treats empty as not run", () => {
    expect(badge("success")).toBe("✅ success");
    expect(badge("FAILURE")).toBe("❌ failure");
    expect(badge("cancelled")).toBe("⏹️ cancelled");
    expect(badge("skipped")).toBe("⏭️ skipped");
    expect(badge("")).toBe("➖ not run");
  });

  test("strips ANSI codes and keeps head and tail of long logs", () => {
    expect(stripAnsi("\u001b[31merror\u001b[0m")).toBe("error");
    const lines = Array.from({ length: 120 }, (_, index) => `line ${index + 1}`);
    const output = truncateLog(`\u001b[32m${lines.join("\r\n")}\u001b[0m`);
    expect(output).toContain("line 1\n");
    expect(output).toContain("… (40 lines omitted) …");
    expect(output).toContain("line 120");
    expect(output.split("\n")).toHaveLength(81);
    expect(output.length).toBeLessThan(2000);
  });

  test("caps very long log content by characters", () => {
    const output = truncateLog("x".repeat(100) + "TAIL", 80, 40);
    expect(output.startsWith("… (truncated) …")).toBe(true);
    expect(output.endsWith("TAIL")).toBe(true);
    expect(output.length).toBeLessThan(80);
  });
});

describe("renderJobSummary", () => {
  test("renders context, highlights, steps, details and log files", () => {
    const markdown = renderJobSummary({
      title: "Rust workspace tests",
      status: "failure",
      metrics: [
        ["Artifact", "app.zip"],
        ["Empty", "   "],
      ],
      steps: [
        ["Checkout", "success"],
        ["Run workspace unit tests", "failure"],
        ["Upload artifact", "skipped"],
      ],
      details: "Extra **context** here.",
      files: [{ label: "cargo <output>", content: "```inner```\ntest result: FAILED" }],
      context: {
        workflow: "CI",
        runId: "123",
        runNumber: "42",
        runAttempt: "2",
        serverUrl: "https://github.com",
        repository: "PlayerNguyen/less-launcher-rust",
        ref: "refs/pull/7/merge",
        refName: "7/merge",
        sha: "4b1018ccd80572f24113cb2b6668246e5bdf8271",
        actor: "dauda",
        eventName: "pull_request",
      },
    });

    expect(markdown).toContain("## ❌ Rust workspace tests");
    expect(markdown).toContain("| Status | ❌ failure |");
    expect(markdown).toContain(
      "| Workflow | [CI #42](https://github.com/PlayerNguyen/less-launcher-rust/actions/runs/123) |",
    );
    expect(markdown).toContain("| Attempt | 2 |");
    expect(markdown).toContain("| Ref | `7/merge` (`pull_request`) |");
    expect(markdown).toContain(
      "| Pull request | [#7](https://github.com/PlayerNguyen/less-launcher-rust/pull/7) |",
    );
    expect(markdown).toContain(
      "| Commit | [`4b1018c`](https://github.com/PlayerNguyen/less-launcher-rust/commit/4b1018ccd80572f24113cb2b6668246e5bdf8271) |",
    );
    expect(markdown).toContain("| Actor | @dauda |");
    expect(markdown).toContain("### Highlights");
    expect(markdown).toContain("| Artifact | app.zip |");
    expect(markdown).not.toContain("| Empty |");
    expect(markdown).toContain("| Run workspace unit tests | ❌ failure |");
    expect(markdown).toContain("| Upload artifact | ⏭️ skipped |");
    expect(markdown).toContain("### Details\n\nExtra **context** here.");
    expect(markdown).toContain("<summary>📄 cargo &lt;output&gt;</summary>");
    expect(markdown).toContain("````text\n```inner```\ntest result: FAILED\n````");
  });

  test("escapes pipes in table cells and omits empty sections", () => {
    const markdown = renderJobSummary({
      title: "A | B",
      status: "success",
      metrics: [["Key | one", "value | two"]],
    });
    expect(markdown).toContain("## ✅ A \\| B");
    expect(markdown).toContain("| Key \\| one | value \\| two |");
    expect(markdown).not.toContain("### Steps");
    expect(markdown).not.toContain("### Details");
    expect(markdown).not.toContain("### Highlights\n\n| Metric | Value |\n| --- | --- |\n|" + " x");
  });
});

describe("files and environment", () => {
  test("skips missing or unreadable optional log files", () => {
    const files = readSummaryFiles(
      [
        ["present", "ok.log"],
        ["missing", "missing.log"],
        ["broken", "broken.log"],
      ],
      (path) => {
        if (path === "broken.log") throw new Error("boom");
        return "log body";
      },
      (path) => path !== "missing.log",
    );
    expect(files).toEqual([{ label: "present", content: "log body" }]);
  });

  test("builds a model from environment variables", () => {
    const model = modelFromEnv({
      SUMMARY_TITLE: "Build macOS",
      SUMMARY_STATUS: "success",
      SUMMARY_STEPS: "Checkout=success\nBuild=success",
      SUMMARY_METRICS: "Artifact=app.zip",
      GITHUB_JOB: "build-macos",
      GITHUB_WORKFLOW: "Release",
      GITHUB_SHA: "abcdef1234567",
    });
    expect(model.title).toBe("Build macOS");
    expect(model.steps).toEqual([
      ["Checkout", "success"],
      ["Build", "success"],
    ]);
    expect(model.metrics).toEqual([["Artifact", "app.zip"]]);
    expect(model.context.workflow).toBe("Release");
    expect(renderJobSummary(model)).toContain("| Commit | `abcdef1` |");
  });
});
