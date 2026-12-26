//! Parses PR descriptions into release notes and renders the output files.
//!
//! Rules (see the issue/PR template):
//! - Only the `# Summary` section is used; `# Tests` and `# AI checklist` are ignored.
//! - Each `## <Area>` heading is a business area.
//! - Only top-level bullets (`- ...`) inside an area become release note lines.
//! - Placeholders, HTML comments and nested bullets are ignored.
//! - PRs without a valid Summary fall back to their title under `Other changes`.

export type ReleaseArea = {
  title: string;
  items: string[];
};

export type ReleaseNotes = {
  version: string;
  areas: ReleaseArea[];
};

const PLACEHOLDER_ITEMS = new Set([
  "write in simple, concise words.",
  "write in simple, concise words",
]);

const FALLBACK_AREA = "Other changes";

function collapseWhitespace(value: string): string {
  return value.replace(/\s+/g, " ").trim();
}

function stripHtmlComments(body: string): string {
  return body.replace(/<!--[\s\S]*?-->/g, "");
}

function isPlaceholder(value: string): boolean {
  const normalized = collapseWhitespace(value).toLowerCase();
  return (
    normalized.length === 0 ||
    normalized.startsWith("<") ||
    PLACEHOLDER_ITEMS.has(normalized)
  );
}

function summaryLines(body: string): string[] | null {
  const lines = stripHtmlComments(body).split(/\r?\n/);
  const start = lines.findIndex((line) => /^#\s+summary\s*$/i.test(line.trim()));
  if (start === -1) {
    return null;
  }
  const section: string[] = [];
  for (let index = start + 1; index < lines.length; index += 1) {
    if (/^#\s+\S/.test(lines[index])) {
      break;
    }
    section.push(lines[index]);
  }
  return section;
}

/** Parses one PR body. Never returns empty areas: falls back to the PR title. */
export function parsePrNotes(body: string | null | undefined, title: string): ReleaseArea[] {
  const fallback: ReleaseArea[] = [
    { title: FALLBACK_AREA, items: [collapseWhitespace(title) || "Untitled change"] },
  ];
  if (!body || !body.trim()) {
    return fallback;
  }
  const section = summaryLines(body);
  if (!section) {
    return fallback;
  }

  const areas: ReleaseArea[] = [];
  let current: ReleaseArea | null = null;
  for (const rawLine of section) {
    const heading = rawLine.match(/^##\s+(.+?)\s*$/);
    if (heading) {
      const areaTitle = collapseWhitespace(heading[1]);
      if (isPlaceholder(areaTitle)) {
        current = null;
        continue;
      }
      current = { title: areaTitle, items: [] };
      areas.push(current);
      continue;
    }
    // Top-level bullets only: indented lines are nested sub-bullets and ignored.
    const bullet = rawLine.match(/^[-*]\s+(.+?)\s*$/);
    if (!bullet || !current) {
      continue;
    }
    const item = collapseWhitespace(bullet[1]);
    if (isPlaceholder(item)) {
      continue;
    }
    current.items.push(item);
  }

  const populated = areas.filter((area) => area.items.length > 0);
  return populated.length > 0 ? populated : fallback;
}

/** Merges parsed PR areas into one release note document. */
export function mergeReleaseNotes(versionTag: string, contributions: ReleaseArea[][]): ReleaseNotes {
  const byKey = new Map<string, ReleaseArea>();
  const seenItems = new Map<string, Set<string>>();

  for (const areas of contributions) {
    for (const area of areas) {
      const key = area.title.toLowerCase();
      let target = byKey.get(key);
      if (!target) {
        target = { title: area.title, items: [] };
        byKey.set(key, target);
        seenItems.set(key, new Set());
      }
      const seen = seenItems.get(key)!;
      for (const item of area.items) {
        const normalized = collapseWhitespace(item);
        if (!normalized || seen.has(normalized)) {
          continue;
        }
        seen.add(normalized);
        target.items.push(normalized);
      }
    }
  }

  const areas = [...byKey.values()]
    .filter((area) => area.items.length > 0)
    .sort((left, right) => left.title.localeCompare(right.title, "en", { sensitivity: "base" }));

  const version = versionTag.trim().replace(/^[vV]/, "") || "0.0.0";
  return { version, areas };
}

/** Renders the human-readable release note format:
 *
 * ```
 * ## Area
 *  - item
 * ```
 */
export function renderMarkdown(notes: ReleaseNotes): string {
  if (notes.areas.length === 0) {
    return "";
  }
  const blocks = notes.areas.map((area) =>
    [`## ${area.title}`, ...area.items.map((item) => ` - ${item}`)].join("\n"),
  );
  return `${blocks.join("\n\n")}\n`;
}

/** Renders the `release-notes.json` asset consumed by the launcher updater. */
export function renderJson(notes: ReleaseNotes): string {
  return `${JSON.stringify(notes, null, 2)}\n`;
}

/** Returns non-ASCII strings so the CLI can warn about non-English notes. */
export function findNonAscii(notes: ReleaseNotes): string[] {
  const offenders: string[] = [];
  for (const area of notes.areas) {
    for (const value of [area.title, ...area.items]) {
      if (/[^\x00-\x7F]/.test(value)) {
        offenders.push(value);
      }
    }
  }
  return offenders;
}
