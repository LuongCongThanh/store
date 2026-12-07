/**
 * One-file Tickets (workspace ADR 0008): `tasks/<state>/NN-slug.md` with the sections `## Yêu cầu`,
 * `## Kế hoạch` and `## Kết quả`. Agents still write plan.md/report.md in a work directory; the runner
 * copies them into the ticket file here, leaving every other byte of the file as it was.
 * Legacy folder Tickets (`NN-slug/spec.md`) stay readable until the Storefront migration.
 */
import { existsSync, statSync } from 'node:fs';
import { join } from 'node:path';

export const REQUIREMENTS_SECTION = '## Yêu cầu';
export const PLAN_SECTION = '## Kế hoạch';
export const RESULT_SECTION = '## Kết quả';
export const METRIC_HEADING = '### Số đo';
const ORDER = [REQUIREMENTS_SECTION, PLAN_SECTION, RESULT_SECTION];

export interface TicketEntry {
  /** `NN-slug`, without `.md` */
  name: string;
  /** The file that holds the frontmatter: `NN-slug.md`, or `NN-slug/spec.md` for a legacy folder */
  file: string;
  oneFile: boolean;
}

/** The Ticket behind one entry of a `tasks/<state>/` directory, or null when the entry is not a Ticket. */
export function ticketEntry(base: string, entry: string): TicketEntry | null {
  const path = join(base, entry);
  if (/^\d+-.+\.md$/.test(entry) && statSync(path).isFile()) return { name: entry.slice(0, -3), file: path, oneFile: true };
  const spec = join(path, 'spec.md');
  if (statSync(path).isDirectory() && existsSync(spec)) return { name: entry, file: spec, oneFile: false };
  return null;
}

/** A fence line (CommonMark 4.5): up to 3 spaces, then 3+ backticks or 3+ tildes, then the rest (info string). */
const FENCE = /^ {0,3}(`{3,}|~{3,})(.*)$/;

/**
 * Heading level of each line (0 = not a heading); lines inside code fences never count.
 * A fence closes only on a line of the same character, at least as long as the opener, with nothing
 * after it, so a ```` block may show ``` lines and `## ` headings as examples.
 */
function headingLevels(lines: string[]): number[] {
  let open: { char: string; length: number } | null = null;
  return lines.map((line) => {
    const fence = FENCE.exec(line);
    const marker = fence?.[1] ?? '';
    const rest = fence?.[2] ?? '';
    if (open) {
      if (fence && marker[0] === open.char && marker.length >= open.length && !rest.trim()) open = null;
      return 0;
    }
    // A backtick fence's info string may not contain a backtick (that line is inline code).
    if (fence && !(marker[0] === '`' && rest.includes('`'))) {
      open = { char: marker[0] ?? '', length: marker.length };
      return 0;
    }
    return /^(#{1,6})\s/.exec(line)?.[1]?.length ?? 0;
  });
}

/** [start, end) line range of the `## ` section named `heading` (body only), or null when absent. */
function sectionRange(lines: string[], levels: number[], heading: string): [number, number] | null {
  const at = lines.findIndex((line, i) => levels[i] === 2 && line.trimEnd() === heading);
  if (at < 0) return null;
  let end = at + 1;
  while (end < lines.length && !((levels[end] ?? 0) > 0 && (levels[end] ?? 0) <= 2)) end++;
  return [at + 1, end];
}

/** Body of a `## ` section, trimmed; null when the section is absent. */
export function sectionBody(text: string, heading: string): string | null {
  const lines = text.split('\n');
  const range = sectionRange(lines, headingLevels(lines), heading);
  return range
    ? lines
        .slice(...range)
        .join('\n')
        .trim()
    : null;
}

/** Replace the body of a `## ` section, or add the section before the next one of ADR 0008's order (else at the end). */
export function replaceSection(text: string, heading: string, body: string): string {
  const lines = text.replace(/\n+$/, '').split('\n');
  const levels = headingLevels(lines);
  const block = ['', ...body.trim().split('\n'), ''];
  const range = sectionRange(lines, levels, heading);
  if (range) {
    const last = range[1] === lines.length;
    lines.splice(range[0], range[1] - range[0], ...(last ? block.slice(0, -1) : block));
    return `${lines.join('\n')}\n`;
  }
  const next = ORDER.slice(ORDER.indexOf(heading) + 1)
    .map((h) => lines.findIndex((line, i) => levels[i] === 2 && line.trimEnd() === h))
    .find((i) => i >= 0);
  if (next === undefined) return `${[...lines, '', heading, ...block.slice(0, -1)].join('\n')}\n`;
  lines.splice(next, 0, heading, ...block);
  return `${lines.join('\n')}\n`;
}

/** Shift the headings of a document so its highest heading becomes `level` (capped at 6). Code fences are left alone. */
export function nestHeadings(text: string, level: number): string {
  const lines = text.split('\n');
  const levels = headingLevels(lines);
  const top = Math.min(...levels.filter((l) => l > 0));
  if (!Number.isFinite(top)) return text;
  return lines
    .map((line, i) => {
      const l = levels[i] ?? 0;
      return l > 0 ? `${'#'.repeat(Math.min(6, l - top + level))}${line.slice(l)}` : line;
    })
    .join('\n');
}
