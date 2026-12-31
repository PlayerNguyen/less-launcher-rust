import { describe, expect, test } from "bun:test";

import {
  fenceFor,
  hasDesktopDependencyKind,
  isLicenseFile,
  normalizeText,
  reachableThirdParty,
  type CargoMetadata,
  type ResolvedNode,
} from "./index";

function dep(pkg: string, depKinds?: { target?: string | null }[]): ResolvedNode["deps"][number] {
  return { pkg, dep_kinds: depKinds } as ResolvedNode["deps"][number];
}

function pkg(id: string, name: string, version = "1.0.0") {
  return {
    id,
    name,
    version,
    license: "MIT",
    license_file: null,
    manifest_path: `/tmp/${name}/Cargo.toml`,
  };
}

describe("hasDesktopDependencyKind", () => {
  test("accepts unconditional, desktop-targeted and build dependencies", () => {
    expect(hasDesktopDependencyKind(dep("a"))).toBe(true);
    expect(hasDesktopDependencyKind(dep("a", [{ target: null }]))).toBe(true);
    expect(
      hasDesktopDependencyKind(dep("a", [{ target: 'cfg(target_os = "macos")' }])),
    ).toBe(true);
  });

  test("rejects unsupported platform targets", () => {
    expect(
      hasDesktopDependencyKind(dep("a", [{ target: "cfg(target_arch = \"wasm32\")" }])),
    ).toBe(false);
    expect(
      hasDesktopDependencyKind(dep("a", [{ target: 'cfg(target_os = "android")' }])),
    ).toBe(false);
  });
});

describe("reachableThirdParty", () => {
  test("walks desktop-reachable dependencies and excludes workspace members", () => {
    const metadata: CargoMetadata = {
      packages: [
        pkg("launcher", "less-launcher"),
        pkg("core", "less-core"),
        pkg("dep-a", "dep-a", "1.2.0"),
        pkg("dep-b", "dep-b", "2.0.0"),
        pkg("unused", "unused"),
      ],
      workspace_members: ["launcher", "core"],
      resolve: {
        nodes: [
          { id: "launcher", deps: [dep("core"), dep("dep-a")] },
          { id: "core", deps: [dep("dep-a"), dep("dep-b")] },
          {
            id: "dep-a",
            deps: [dep("unused", [{ target: 'cfg(target_os = "android")' }])],
          },
          { id: "dep-b", deps: [] },
          { id: "unused", deps: [] },
        ],
      },
    };
    expect(reachableThirdParty(metadata).map((entry) => entry.id)).toEqual(["dep-a", "dep-b"]);
  });

  test("fails when the launcher package is missing", () => {
    const metadata: CargoMetadata = {
      packages: [pkg("core", "less-core")],
      workspace_members: ["core"],
      resolve: { nodes: [{ id: "core", deps: [] }] },
    };
    expect(() => reachableThirdParty(metadata)).toThrow("less-launcher package not found");
  });
});

describe("license helpers", () => {
  test("detects license-like file names while skipping source/config files", () => {
    expect(isLicenseFile("LICENSE")).toBe(true);
    expect(isLicenseFile("COPYING.md")).toBe(true);
    expect(isLicenseFile("NOTICE")).toBe(true);
    expect(isLicenseFile("license.rs")).toBe(false);
    expect(isLicenseFile("Cargo.toml")).toBe(false);
  });

  test("normalizes line endings, BOM and surrounding whitespace", () => {
    expect(normalizeText("\uFEFFline one\r\nline two\r\n")).toBe("line one\nline two");
  });

  test("chooses a fence longer than any tilde run in the text", () => {
    expect(fenceFor("plain text")).toBe("~~~~");
    expect(fenceFor("contains ~~~~ four tildes")).toBe("~~~~~");
    expect(fenceFor("contains ~~~~~ five")).toBe("~~~~~~");
  });
});
