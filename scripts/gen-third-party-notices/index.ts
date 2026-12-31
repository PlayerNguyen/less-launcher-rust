//! Regenerates `THIRD_PARTY_NOTICES.md` from the resolved Cargo dependency graph and
//! `lucide-static`.
//!
//! Usage: `bun run gen:notices`
//!
//! The notice is built from:
//! - `lucide-static`'s LICENSE (ISC + Feather MIT for derived icons)
//! - every third-party crate reachable from the `less-launcher` binary (normal, build and
//!   target-specific dependencies), collecting the copyright/license files shipped inside each
//!   package (including license files nested in asset folders and Rune's workspace notices)

import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

export type CargoPackage = {
  id: string;
  name: string;
  version: string;
  license: string | null;
  license_file: string | null;
  manifest_path: string;
};

export type CargoMetadata = {
  packages: CargoPackage[];
  workspace_members: string[];
  resolve: {
    nodes: { id: string; deps: { pkg: string }[] }[];
  };
};

const root = join(import.meta.dir, "../..");

function readCargoMetadata(): CargoMetadata {
  const cargo = spawnSync("cargo", ["metadata", "--format-version", "1", "--locked"], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (cargo.status !== 0) {
    throw new Error(`cargo metadata failed:\n${cargo.stderr || cargo.stdout}`);
  }
  return JSON.parse(cargo.stdout) as CargoMetadata;
}

/** Package ids reachable from the desktop binary, in the resolved dependency graph. */
export type DependencyKind = { target?: string | null };
export type ResolvedNode = CargoMetadata["resolve"]["nodes"][number] & {
  deps: (CargoMetadata["resolve"]["nodes"][number]["deps"][number] & {
    dep_kinds?: DependencyKind[];
  })[];
};

/** Target-specific dependencies for unsupported platforms (UEFI, WASM, mobile/console, ...). */
export function hasDesktopDependencyKind(dep: ResolvedNode["deps"][number]): boolean {
  const kinds = (dep as { dep_kinds?: DependencyKind[] }).dep_kinds ?? [];
  if (kinds.length === 0) return true;
  if (kinds.some((kind) => !kind.target)) return true;
  return kinds.some((kind) => {
    const target = kind.target ?? "";
    if (/uefi|wasm|wasi|emscripten|unknown|none/i.test(target)) return false;
    const unsupportedOs =
      /target_os = "(android|ios|visionos|tvos|watchos|xous|fuchsia|redox|haiku|aix|hurd|illumos|cygwin|dragonfly|freebsd|netbsd|openbsd|solaris|horizon|nuttx|vita|psp|vxworks)"/i;
    return !unsupportedOs.test(target);
  });
}

export function reachableThirdParty(meta: CargoMetadata): CargoPackage[] {
  const byId = new Map(meta.packages.map((pkg) => [pkg.id, pkg]));
  const workspace = new Set(meta.workspace_members);
  const nodes = new Map(meta.resolve.nodes.map((node) => [node.id, node]));

  const launcher = meta.packages.find((pkg) => pkg.name === "less-launcher");
  if (!launcher) throw new Error("less-launcher package not found in cargo metadata");

  const seen = new Set<string>();
  const stack = [launcher.id];
  while (stack.length > 0) {
    const id = stack.pop()!;
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dep of nodes.get(id)?.deps ?? []) {
      if (!hasDesktopDependencyKind(dep)) continue;
      stack.push(dep.pkg);
    }
  }

  return [...seen]
    .map((id) => byId.get(id)!)
    .filter((pkg) => !workspace.has(pkg.id))
    .sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
}

const LICENSE_FILE = /licen[cs]e|copying|unlicense|notice|\bofl\b/i;
const NOT_LICENSE_EXT = /\.(rs|toml|json|lock)$/i;

export function isLicenseFile(name: string): boolean {
  return LICENSE_FILE.test(name) && !NOT_LICENSE_EXT.test(name);
}

function scanLicenseFiles(dir: string, depth: number, out: string[]): void {
  let entries;
  try {
    entries = readdirSync(dir, { withFileTypes: true });
  } catch {
    return;
  }
  for (const entry of entries) {
    if (entry.name.startsWith(".") || entry.name === "target" || entry.name === "node_modules") {
      continue;
    }
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (depth > 0) scanLicenseFiles(full, depth - 1, out);
    } else if (entry.isFile() && isLicenseFile(entry.name)) {
      out.push(full);
    }
  }
}

/** Workspace members may carry their LICENSE at the workspace root (e.g. Rune crates). */
function workspaceRootOf(pkgDir: string): string | null {
  let current = dirname(pkgDir);
  for (let i = 0; i < 4; i++) {
    const manifest = join(current, "Cargo.toml");
    if (existsSync(manifest)) {
      const text = readFileSync(manifest, "utf8");
      if (/^\s*\[workspace\]\s*$/m.test(text)) return current;
    }
    const parent = dirname(current);
    if (parent === current) break;
    current = parent;
  }
  return null;
}

function licenseFilesFor(pkg: CargoPackage): string[] {
  const dir = dirname(pkg.manifest_path);
  const files: string[] = [];
  // Package-local license files, including notices nested in bundled asset folders.
  scanLicenseFiles(dir, 3, files);
  if (pkg.license_file) {
    const explicit = resolve(dir, pkg.license_file);
    if (existsSync(explicit) && statSync(explicit).isFile() && !files.includes(explicit)) {
      files.push(explicit);
    }
  }
  const workspaceRoot = workspaceRootOf(dir);
  if (workspaceRoot) scanLicenseFiles(workspaceRoot, 0, files);
  return [...new Set(files)];
}

export function normalizeText(text: string): string {
  return text.replace(/^\uFEFF/, "").replace(/\r\n?/g, "\n").trim();
}

/** Fence long enough that the license text cannot terminate it. */
export function fenceFor(text: string): string {
  let length = 4;
  while (text.includes("~".repeat(length))) length++;
  return "~".repeat(length);
}

export function main(): void {
  const meta = readCargoMetadata();
  const deps = reachableThirdParty(meta);

  type Notice = { text: string; packages: Set<string>; licenses: Set<string> };
  const notices = new Map<string, Notice>();
  for (const pkg of deps) {
    const files = licenseFilesFor(pkg);
    if (files.length === 0) {
      throw new Error(`no license file found for ${pkg.name} ${pkg.version}`);
    }
    for (const file of files) {
      const text = normalizeText(readFileSync(file, "utf8"));
      if (!text) continue;
      let notice = notices.get(text);
      if (!notice) {
        notice = { text, packages: new Set(), licenses: new Set() };
        notices.set(text, notice);
      }
      notice.packages.add(`${pkg.name} ${pkg.version}`);
      if (pkg.license) notice.licenses.add(pkg.license);
    }
  }

  const lucideVersion = (
    JSON.parse(readFileSync(join(root, "node_modules/lucide-static/package.json"), "utf8")) as {
      version: string;
    }
  ).version;
  const lucideNotice = normalizeText(readFileSync(join(root, "node_modules/lucide-static/LICENSE"), "utf8"));

  const ordered = [...notices.values()].sort((a, b) => {
    const aFirst = [...a.packages].sort()[0];
    const bFirst = [...b.packages].sort()[0];
    return aFirst.localeCompare(bFirst) || a.text.localeCompare(b.text);
  });

  const lines: string[] = [
    "# Third-Party Notices",
    "",
    "Less Launcher incorporates the third-party software and assets listed below. Each entry",
    "reproduces the copyright notices and license text shipped with the upstream package.",
    "",
    "Generated by `bun run gen:notices` from `Cargo.lock` and `lucide-static` " +
      `v${lucideVersion}. Do not edit by hand.`,
    "",
    `## Lucide Icons (\`lucide-static\` ${lucideVersion})`,
    "",
    "Applies to: `lucide-static` " + lucideVersion + ".",
    "",
    fenceFor(lucideNotice) + "text",
    lucideNotice,
    fenceFor(lucideNotice),
    "",
    "## Rust Dependencies",
    "",
    "The following third-party crates are linked into the launcher binary. License texts are",
    "grouped when identical and deduplicated across crates.",
    "",
  ];

  ordered.forEach((notice, index) => {
    const packages = [...notice.packages].sort();
    const licenses = [...notice.licenses].sort();
    const label = licenses.length > 0 ? licenses.join(" / ") : "License";
    lines.push(
      `### ${index + 1}. ${label}`,
      "",
      `Applies to: ${packages.map((pkg) => "`" + pkg + "`").join(", ")}.`,
      "",
      fenceFor(notice.text) + "text",
      notice.text,
      fenceFor(notice.text),
      "",
    );
  });

  const out = join(root, "THIRD_PARTY_NOTICES.md");
  writeFileSync(out, lines.join("\n"), "utf8");
  console.log(
    `wrote ${relative(root, out)} (${ordered.length} unique license texts for ${deps.length} crates + lucide-static v${lucideVersion})`,
  );
}

if (import.meta.main) {
  main();
}
