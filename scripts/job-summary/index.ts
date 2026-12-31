//! Writes a Markdown job summary for GitHub Actions (`$GITHUB_STEP_SUMMARY`).
//!
//! Usage: `bun scripts/job-summary/index.ts`
//!
//! Environment variables:
//! - `SUMMARY_TITLE`        Job display name (required).
//! - `SUMMARY_STATUS`       Job status such as `success`, `failure`, `cancelled`.
//! - `SUMMARY_STEPS`        Newline-separated `Step name=outcome` entries.
//! - `SUMMARY_METRICS`      Newline-separated `Key=Value` entries; empty values are skipped.
//! - `SUMMARY_DETAILS`      Optional inline Markdown.
//! - `SUMMARY_FILES`        Newline-separated `Label=path` entries rendered as collapsible logs.
//! - `GITHUB_STEP_SUMMARY`  Runner-provided output path; prints to stdout when unset.
//!
//! Standard `GITHUB_*` variables add workflow, run, ref, commit and actor context.

import { appendFileSync, existsSync, readFileSync } from "node:fs";

const MAX_LOG_LINES = 80;
const MAX_LOG_CHARS = 8000;
const MAX_DETAILS_CHARS = 8000;

export type Pair = [string, string];

export type SummaryFile = {
  label: string;
  content: string;
};

export type JobContext = {
  workflow?: string;
  runId?: string;
  runNumber?: string;
  runAttempt?: string;
  serverUrl?: string;
  repository?: string;
  ref?: string;
  refName?: string;
  sha?: string;
  actor?: string;
  eventName?: string;
};

export type JobSummaryModel = {
  title?: string;
  status?: string;
  steps?: Pair[];
  metrics?: Pair[];
  details?: string;
  files?: SummaryFile[];
  context?: JobContext;
};

const STATUS_EMOJI: Record<string, string> = {
  success: "✅",
  failure: "❌",
  cancelled: "⏹️",
  skipped: "⏭️",
  neutral: "➖",
};

export function stripAnsi(value: unknown): string {
  return String(value ?? "")
    .replace(/\u001b\][^\u0007]*(?:\u0007|\u001b\\)/g, "")
    .replace(/\u001b\[[0-?]*[ -/]*[@-~]/g, "");
}

export function parsePairs(value: unknown): Pair[] {
  const pairs: Pair[] = [];
  for (const rawLine of String(value ?? "").split(/\r?\n/)) {
    const line = rawLine.trim();
    const separator = line.indexOf("=");
    if (separator <= 0) continue;
    const key = line.slice(0, separator).trim();
    const pairValue = line.slice(separator + 1).trim();
    if (key) pairs.push([key, pairValue]);
  }
  return pairs;
}

export function badge(status: unknown): string {
  const normalized = String(status ?? "").trim().toLowerCase();
  if (!normalized) return "➖ not run";
  return `${STATUS_EMOJI[normalized] ?? "➖"} ${normalized}`;
}

function escapeCell(value: unknown): string {
  return String(value ?? "")
    .replace(/\r?\n/g, "<br>")
    .replace(/\|/g, "\\|")
    .trim();
}

function escapeHtml(value: unknown): string {
  return String(value ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

export function truncateLog(
  content: unknown,
  maxLines = MAX_LOG_LINES,
  maxChars = MAX_LOG_CHARS,
): string {
  const lines = stripAnsi(content).replace(/\r\n?/g, "\n").replace(/\s+$/, "").split("\n");
  let selected = lines;
  if (lines.length > maxLines) {
    const head = lines.slice(0, 10);
    const tail = lines.slice(lines.length - (maxLines - 10));
    selected = [...head, `… (${lines.length - maxLines} lines omitted) …`, ...tail];
  }
  let text = selected.join("\n");
  if (text.length > maxChars) {
    text = `… (truncated) …\n${text.slice(text.length - maxChars)}`;
  }
  return text;
}

function fenceFor(content: string): string {
  const runs = Array.from(content.matchAll(/`+/g), (match) => match[0].length);
  return "`".repeat(Math.max(3, ...runs.map((length) => length + 1)));
}

export function renderContext(context: JobContext, status: string): string {
  const rows: Pair[] = [["Status", badge(status)]];
  const server = context.serverUrl ?? "";
  const repo = context.repository ?? "";
  const workflow = context.workflow ?? "";
  const runId = context.runId ?? "";
  const runNumber = context.runNumber ?? "";
  if (workflow) {
    const label = runNumber ? `${workflow} #${runNumber}` : workflow;
    const url = server && repo && runId ? `${server}/${repo}/actions/runs/${runId}` : "";
    rows.push(["Workflow", url ? `[${escapeCell(label)}](${url})` : label]);
  }
  const attempt = Number(context.runAttempt ?? "1");
  if (attempt > 1) rows.push(["Attempt", String(attempt)]);
  const ref = context.refName || context.ref || "";
  const event = context.eventName ?? "";
  if (ref) {
    rows.push(["Ref", `\`${escapeCell(ref)}\`` + (event ? ` (\`${escapeCell(event)}\`)` : "")]);
  }
  const pr = String(context.ref ?? "").match(/^refs\/pull\/(\d+)\//);
  if (pr && server && repo) {
    rows.push(["Pull request", `[#${pr[1]}](${server}/${repo}/pull/${pr[1]})`]);
  }
  const sha = context.sha ?? "";
  if (sha) {
    const short = sha.slice(0, 7);
    const url = server && repo ? `${server}/${repo}/commit/${sha}` : "";
    rows.push(["Commit", url ? `[\`${short}\`](${url})` : `\`${short}\``]);
  }
  if (context.actor) rows.push(["Actor", `@${escapeCell(context.actor)}`]);
  const lines = ["| Field | Value |", "| --- | --- |"];
  for (const [field, value] of rows) lines.push(`| ${field} | ${escapeCell(value)} |`);
  return lines.join("\n");
}

export function renderJobSummary(model: JobSummaryModel): string {
  const {
    title,
    status = "success",
    steps = [],
    metrics = [],
    details = "",
    files = [],
    context = {},
  } = model;
  const normalizedStatus = String(status).trim().toLowerCase();
  const emoji = STATUS_EMOJI[normalizedStatus] ?? "➖";
  const lines = [`## ${emoji} ${escapeCell(title || "Job summary")}`, ""];
  lines.push(renderContext(context, status), "");

  const visibleMetrics = metrics.filter(([, value]) => String(value ?? "").trim().length > 0);
  if (visibleMetrics.length > 0) {
    lines.push("### Highlights", "", "| Metric | Value |", "| --- | --- |");
    for (const [key, value] of visibleMetrics) {
      lines.push(`| ${escapeCell(key)} | ${escapeCell(value)} |`);
    }
    lines.push("");
  }

  if (steps.length > 0) {
    lines.push("### Steps", "", "| Step | Outcome |", "| --- | --- |");
    for (const [name, outcome] of steps) lines.push(`| ${escapeCell(name)} | ${badge(outcome)} |`);
    lines.push("");
  }

  const trimmedDetails = String(details ?? "").trim();
  if (trimmedDetails) {
    const clipped =
      trimmedDetails.length > MAX_DETAILS_CHARS
        ? `${trimmedDetails.slice(0, MAX_DETAILS_CHARS)}\n\n… (truncated) …`
        : trimmedDetails;
    lines.push("### Details", "", clipped, "");
  }

  for (const file of files) {
    const content = truncateLog(file.content);
    if (!content.trim()) continue;
    const fence = fenceFor(content);
    lines.push(
      "<details>",
      `<summary>📄 ${escapeHtml(file.label || "Output")}</summary>`,
      "",
      `${fence}text`,
      content,
      fence,
      "",
      "</details>",
      "",
    );
  }

  return `${lines.join("\n").trimEnd()}\n`;
}

export function readSummaryFiles(
  pairs: Pair[],
  readFile: (path: string) => string = (path) => readFileSync(path, "utf8"),
  exists: (path: string) => boolean = existsSync,
): SummaryFile[] {
  const files: SummaryFile[] = [];
  for (const [label, path] of pairs) {
    if (!path || !exists(path)) continue;
    try {
      files.push({ label, content: readFile(path) });
    } catch {
      // Optional logs are best-effort; a missing file must not break the summary.
    }
  }
  return files;
}

export function modelFromEnv(env: Record<string, string | undefined>): JobSummaryModel {
  return {
    title: env.SUMMARY_TITLE || env.GITHUB_JOB || "Job summary",
    status: env.SUMMARY_STATUS || "success",
    steps: parsePairs(env.SUMMARY_STEPS),
    metrics: parsePairs(env.SUMMARY_METRICS),
    details: env.SUMMARY_DETAILS ?? "",
    files: readSummaryFiles(parsePairs(env.SUMMARY_FILES)),
    context: {
      workflow: env.GITHUB_WORKFLOW,
      runId: env.GITHUB_RUN_ID,
      runNumber: env.GITHUB_RUN_NUMBER,
      runAttempt: env.GITHUB_RUN_ATTEMPT,
      serverUrl: env.GITHUB_SERVER_URL,
      repository: env.GITHUB_REPOSITORY,
      ref: env.GITHUB_REF,
      refName: env.GITHUB_REF_NAME,
      sha: env.GITHUB_SHA,
      actor: env.GITHUB_ACTOR,
      eventName: env.GITHUB_EVENT_NAME,
    },
  };
}

export function writeSummary(markdown: string, env = process.env): boolean {
  const target = env.GITHUB_STEP_SUMMARY;
  if (!target) {
    process.stdout.write(markdown);
    return false;
  }
  appendFileSync(target, markdown, "utf8");
  return true;
}

function main(): void {
  const env = process.env;
  const markdown = renderJobSummary(modelFromEnv(env));
  if (writeSummary(markdown, env)) {
    console.log(`Job summary written to ${env.GITHUB_STEP_SUMMARY}`);
  }
}

if (import.meta.main) {
  try {
    main();
  } catch (error) {
    console.error(`job-summary failed: ${error instanceof Error ? error.message : error}`);
    process.exit(1);
  }
}
