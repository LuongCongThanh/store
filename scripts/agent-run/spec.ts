/** Minimal reader for the `spec.md` frontmatter (docs/supporting/plan/README.md). Only flat `key: value` lines. */
import { readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

export const TASK_KINDS = ['ui', 'logic', 'refactor', 'docs'] as const;
export type TaskKind = (typeof TASK_KINDS)[number];

export const isTaskKind = (value: unknown): value is TaskKind => (TASK_KINDS as readonly unknown[]).includes(value);

export function parseFrontmatter(text: string): Record<string, string> {
  const match = /^---\r?\n([\s\S]*?)\r?\n---/.exec(text);
  const out: Record<string, string> = {};
  if (!match?.[1]) return out;
  for (const line of match[1].split(/\r?\n/)) {
    const m = /^([A-Za-z][\w-]*):\s*(.*?)\s*(?:#.*)?$/.exec(line);
    if (m?.[1]) out[m[1]] = m[2] ?? '';
  }
  return out;
}

export interface SpecInfo {
  kind: TaskKind | null;
  /** `allow-test-changes: true` lets a refactor task modify/delete existing tests (D38). */
  allowTestChanges: boolean;
}

/** `ticket` is the ticket file (`NN-slug.md`, AGENT_TASK_FILE) or a legacy task folder holding `spec.md`. */
export function readSpecInfo(ticket: string): SpecInfo {
  try {
    const file = statSync(ticket).isDirectory() ? join(ticket, 'spec.md') : ticket;
    const fm = parseFrontmatter(readFileSync(file, 'utf8'));
    const kind = isTaskKind(fm.kind) ? fm.kind : null;
    return { kind, allowTestChanges: fm['allow-test-changes'] === 'true' };
  } catch {
    return { kind: null, allowTestChanges: false }; // no readable ticket: unknown kind, no test rule
  }
}
