//! Generates `release-notes.md` and `release-notes.json` for a tag from merged PR descriptions.
//!
//! Usage: `bun scripts/gen-release-notes/index.ts --version v0.2.0 [--previous v0.1.0]
//! [--repo owner/name] [--out-dir .tmp/release-notes]`
//!
//! Requires `GITHUB_TOKEN` (or `GH_TOKEN`) for API access; without a token requests hit GitHub's
//! unauthenticated rate limit. Previous tag defaults to the most recent published release.

import { mkdirSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";

import {
  findNonAscii,
  mergeReleaseNotes,
  parsePrNotes,
  renderJson,
  renderMarkdown,
  type ReleaseArea,
} from "./parse";

const API_ROOT = "https://api.github.com";
const ROOT = resolve(import.meta.dir, "../..");
const DEFAULT_REPO = "PlayerNguyen/less-launcher-rust";
const DEFAULT_OUT_DIR = ".tmp/release-notes";

export type Options = {
  version: string;
  previous?: string;
  repo: string;
  outDir: string;
};

type GitHubRelease = {
  tag_name: string;
  draft: boolean;
};

type CompareCommit = {
  sha: string;
  commit: { message: string };
};

type CompareResponse = {
  commits: CompareCommit[];
};

type PullRequest = {
  number: number;
  title: string;
  body: string | null;
  merged_at: string | null;
};

export function usage(): string {
  return [
    "Usage: bun scripts/gen-release-notes/index.ts --version <tag> [options]",
    "",
    "Options:",
    "  --version <tag>     Release tag, for example v0.2.0 (default: GITHUB_REF_NAME)",
    "  --previous <tag>    Previous tag (default: latest published GitHub release)",
    "  --repo <owner/name> GitHub repository (default: GITHUB_REPOSITORY or " + DEFAULT_REPO + ")",
    "  --out-dir <dir>     Output directory (default: " + DEFAULT_OUT_DIR + ")",
    "  --help              Show this help",
  ].join("\n");
}

export function parseArgs(
  argv: string[],
  env: Record<string, string | undefined> = process.env,
): Options {
  const values: Record<string, string> = {};
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg === "--help" || arg === "-h") {
      console.log(usage());
      process.exit(0);
    }
    if (!arg.startsWith("--")) {
      throw new Error(`unexpected argument: ${arg}\n\n${usage()}`);
    }
    const value = argv[index + 1];
    if (!value || value.startsWith("--")) {
      throw new Error(`${arg} requires a value`);
    }
    values[arg.slice(2)] = value;
    index += 1;
  }
  const version = values.version ?? env.GITHUB_REF_NAME;
  if (!version) {
    throw new Error(`--version is required (or set GITHUB_REF_NAME)\n\n${usage()}`);
  }
  return {
    version,
    previous: values.previous,
    repo: values.repo ?? env.GITHUB_REPOSITORY ?? DEFAULT_REPO,
    outDir: values["out-dir"] ?? DEFAULT_OUT_DIR,
  };
}

function token(): string | undefined {
  return process.env.GITHUB_TOKEN || process.env.GH_TOKEN || undefined;
}

async function getJson<T>(url: string): Promise<T> {
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
    "X-GitHub-Api-Version": "2022-11-28",
    "User-Agent": "less-launcher-release-notes",
  };
  const auth = token();
  if (auth) {
    headers.Authorization = `Bearer ${auth}`;
  }
  const response = await fetch(url, { headers });
  if (!response.ok) {
    const body = (await response.text()).slice(0, 300);
    throw new Error(`GitHub API ${response.status} for ${url}: ${body}`);
  }
  return (await response.json()) as T;
}

async function findPreviousTag(repo: string, version: string): Promise<string | null> {
  const releases = await getJson<GitHubRelease[]>(
    `${API_ROOT}/repos/${repo}/releases?per_page=100`,
  );
  const previous = releases.find((release) => !release.draft && release.tag_name !== version);
  return previous?.tag_name ?? null;
}

export function prNumbersFromMessage(message: string): number[] {
  const numbers = new Set<number>();
  const firstLine = message.split(/\r?\n/, 1)[0] ?? "";
  const squash = firstLine.match(/\(#(\d+)\)/g) ?? [];
  for (const token of squash) {
    const match = token.match(/\d+/);
    if (match) numbers.add(Number(match[0]));
  }
  const merge = firstLine.match(/^Merge pull request #(\d+)/);
  if (merge) numbers.add(Number(merge[1]));
  return [...numbers];
}

async function pullForCommit(repo: string, sha: string): Promise<number | null> {
  const pulls = await getJson<PullRequest[]>(`${API_ROOT}/repos/${repo}/commits/${sha}/pulls`);
  const merged = pulls.find((pull) => pull.merged_at !== null) ?? null;
  return merged?.number ?? null;
}

async function fetchPull(repo: string, number: number): Promise<PullRequest | null> {
  try {
    const pull = await getJson<PullRequest>(`${API_ROOT}/repos/${repo}/pulls/${number}`);
    return pull.merged_at ? pull : null;
  } catch (error) {
    console.warn(`Skipping PR #${number}: ${(error as Error).message}`);
    return null;
  }
}

async function pullsBetweenTags(
  repo: string,
  previous: string,
  version: string,
): Promise<PullRequest[]> {
  const compare = await getJson<CompareResponse>(
    `${API_ROOT}/repos/${repo}/compare/${encodeURIComponent(previous)}...${encodeURIComponent(version)}`,
  );
  if (compare.commits.length >= 250) {
    console.warn("Compare returned 250 commits; older commits may be truncated by GitHub.");
  }
  const numbers: number[] = [];
  const seen = new Set<number>();
  for (const commit of compare.commits) {
    let found = prNumbersFromMessage(commit.commit.message);
    if (found.length === 0) {
      const associated = await pullForCommit(repo, commit.sha);
      found = associated === null ? [] : [associated];
    }
    for (const number of found) {
      if (!seen.has(number)) {
        seen.add(number);
        numbers.push(number);
      }
    }
  }
  const pulls = await Promise.all(numbers.map((number) => fetchPull(repo, number)));
  return pulls.filter((pull): pull is PullRequest => pull !== null);
}

async function firstReleasePulls(repo: string): Promise<PullRequest[]> {
  const pulls: PullRequest[] = [];
  for (let page = 1; page <= 5; page += 1) {
    const batch = await getJson<PullRequest[]>(
      `${API_ROOT}/repos/${repo}/pulls?state=closed&sort=updated&direction=desc&per_page=100&page=${page}`,
    );
    pulls.push(...batch.filter((pull) => pull.merged_at !== null));
    if (batch.length < 100) break;
  }
  return pulls.sort((left, right) => (left.merged_at ?? "").localeCompare(right.merged_at ?? ""));
}

export async function main(): Promise<void> {
  const options = parseArgs(process.argv.slice(2));
  const previous = options.previous ?? (await findPreviousTag(options.repo, options.version));
  const pulls = previous
    ? await pullsBetweenTags(options.repo, previous, options.version)
    : await firstReleasePulls(options.repo);

  console.log(
    `Collecting ${pulls.length} merged PR(s) for ${options.version}` +
      (previous ? ` since ${previous}` : " (first release)"),
  );

  const contributions: ReleaseArea[][] = pulls.map((pull) =>
    parsePrNotes(pull.body, pull.title),
  );
  const notes = mergeReleaseNotes(options.version, contributions);
  if (notes.areas.length === 0) {
    throw new Error("No release note entries found. Check the PR descriptions and previous tag.");
  }
  const offenders = findNonAscii(notes);
  if (offenders.length > 0) {
    console.warn(
      `Warning: release notes must be in English. Non-ASCII text found: ${offenders.join(" | ")}`,
    );
  }

  const outDir = resolve(ROOT, options.outDir);
  mkdirSync(outDir, { recursive: true });
  const markdownPath = join(outDir, "release-notes.md");
  const jsonPath = join(outDir, "release-notes.json");
  writeFileSync(markdownPath, renderMarkdown(notes), "utf8");
  writeFileSync(jsonPath, renderJson(notes), "utf8");

  const itemCount = notes.areas.reduce((total, area) => total + area.items.length, 0);
  console.log(
    `Generated ${notes.areas.length} area(s), ${itemCount} item(s): ` +
      `${relative(ROOT, markdownPath)}, ${relative(ROOT, jsonPath)}`,
  );
}

if (import.meta.main) {
  main().catch((error) => {
    console.error((error as Error).message);
    process.exit(1);
  });
}
