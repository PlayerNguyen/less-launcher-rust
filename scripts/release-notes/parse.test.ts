import { describe, expect, test } from "bun:test";

import {
  findNonAscii,
  mergeReleaseNotes,
  parsePrNotes,
  renderJson,
  renderMarkdown,
} from "./parse";

describe("parsePrNotes", () => {
  test("parses Summary areas and top-level bullets, ignoring other sections", () => {
    const body = [
      "<!-- comment -->",
      "# Summary",
      "",
      "## Instances",
      "- Edit and delete instances",
      "- Show loader version",
      "",
      "## Java",
      "- Detect installed runtimes",
      "",
      "# Tests",
      "- cargo test",
      "",
      "## Ignored area",
      "- Should not appear",
      "# AI checklist",
      "- [ ] Reviewed",
    ].join("\n");
    expect(parsePrNotes(body, "PR title")).toEqual([
      { title: "Instances", items: ["Edit and delete instances", "Show loader version"] },
      { title: "Java", items: ["Detect installed runtimes"] },
    ]);
  });

  test("ignores placeholders, nested bullets and HTML comments", () => {
    const body = [
      "# Summary",
      "## <Area in business>",
      "- Write in simple, concise words.",
      "",
      "## Launcher",
      "<!-- hidden -->",
      "- Real change",
      "  - nested detail",
      "    - deeper detail",
      "- Another change",
    ].join("\n");
    expect(parsePrNotes(body, "PR title")).toEqual([
      { title: "Launcher", items: ["Real change", "Another change"] },
    ]);
  });

  test("falls back to PR title when Summary is missing or has no items", () => {
    expect(parsePrNotes(undefined, "Add update check")).toEqual([
      { title: "Other changes", items: ["Add update check"] },
    ]);
    expect(parsePrNotes("# Summary\n\n## Launcher\n- Write in simple, concise words.", "Title")).toEqual([
      { title: "Other changes", items: ["Title"] },
    ]);
  });
});

describe("mergeReleaseNotes", () => {
  test("merges areas case-insensitively, sorts areas and dedupes items", () => {
    const notes = mergeReleaseNotes("v0.2.0", [
      [
        { title: "Instances", items: ["First", "Shared"] },
        { title: "Launcher", items: ["Update check"] },
      ],
      [
        { title: "instances", items: ["Shared", "Second"] },
        { title: "Java", items: ["Detect runtime"] },
      ],
    ]);
    expect(notes).toEqual({
      version: "0.2.0",
      areas: [
        { title: "Instances", items: ["First", "Shared", "Second"] },
        { title: "Java", items: ["Detect runtime"] },
        { title: "Launcher", items: ["Update check"] },
      ],
    });
  });
});

describe("rendering", () => {
  const notes = {
    version: "0.2.0",
    areas: [
      { title: "Instances", items: ["First", "Second"] },
      { title: "Launcher", items: ["Update check"] },
    ],
  };

  test("renders markdown with business areas and indented bullets", () => {
    expect(renderMarkdown(notes)).toBe(
      "## Instances\n - First\n - Second\n\n## Launcher\n - Update check\n",
    );
  });

  test("renders json matching the release-notes asset schema", () => {
    expect(JSON.parse(renderJson(notes))).toEqual(notes);
  });

  test("reports non-ASCII text", () => {
    expect(findNonAscii(notes)).toEqual([]);
    expect(findNonAscii({ version: "0.2.0", areas: [{ title: "Launcher", items: ["Cập nhật"] }] })).toEqual([
      "Cập nhật",
    ]);
  });
});
