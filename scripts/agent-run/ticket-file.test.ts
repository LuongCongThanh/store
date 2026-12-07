// @vitest-environment node
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { describe, expect, it } from 'vitest';

import { nestHeadings, PLAN_SECTION, replaceSection, RESULT_SECTION, sectionBody, ticketEntry } from './ticket-file';

const TICKET =
  '---\nstatus: ready-for-agent\n---\n\n# Làm X\n\n## Yêu cầu\n\nPhải làm X.\n\n```md\n## Kế hoạch\n```\n\n## Kế hoạch\n\nCũ.\n\n## Kết quả\n';

describe('sectionBody', () => {
  it('returns the trimmed body of a section, ignoring a heading inside a code fence', () => {
    expect(sectionBody(TICKET, PLAN_SECTION)).toBe('Cũ.');
    expect(sectionBody(TICKET, RESULT_SECTION)).toBe('');
    expect(sectionBody('# Chỉ tiêu đề\n', PLAN_SECTION)).toBeNull();
  });
});

describe('replaceSection', () => {
  it('replaces only the body of the section and keeps every other byte', () => {
    const out = replaceSection(TICKET, PLAN_SECTION, '### Bước\n\n- Một.');
    expect(out).toBe(TICKET.replace('## Kế hoạch\n\nCũ.\n', '## Kế hoạch\n\n### Bước\n\n- Một.\n'));
  });

  it('fills the last section of the file', () => {
    expect(replaceSection(TICKET, RESULT_SECTION, 'Đã làm.').endsWith('## Kết quả\n\nĐã làm.\n')).toBe(true);
  });

  it('adds a missing section before the next one in ADR 0008 order, else at the end', () => {
    const noPlan = '# T\n\n## Yêu cầu\n\nA.\n\n## Kết quả\n\nB.\n';
    expect(replaceSection(noPlan, PLAN_SECTION, 'P.')).toBe('# T\n\n## Yêu cầu\n\nA.\n\n## Kế hoạch\n\nP.\n\n## Kết quả\n\nB.\n');
    expect(replaceSection('# T\n\n## Yêu cầu\n\nA.\n', RESULT_SECTION, 'R.')).toBe('# T\n\n## Yêu cầu\n\nA.\n\n## Kết quả\n\nR.\n');
  });
});

describe('nested code fences (CommonMark: a fence closes only on the same character, as long or longer, with no info string)', () => {
  it('a ```` block holding a ```ts line and a `## Kế hoạch` example does not hide or replace the real sections', () => {
    const ticket = '# T\n\n## Yêu cầu\n\nVí dụ:\n\n````md\n```ts\n## Kế hoạch\n\nVí dụ.\n````\n\n## Kế hoạch\n\n## Kết quả\n\nR.\n';

    expect(sectionBody(ticket, PLAN_SECTION)).toBe(''); // the real plan is empty: the planner must run
    expect(sectionBody(ticket, RESULT_SECTION)).toBe('R.');
    expect(sectionBody(ticket, '## Yêu cầu')).toContain('## Kế hoạch\n\nVí dụ.\n````');
    expect(replaceSection(ticket, PLAN_SECTION, 'P.')).toBe(ticket.replace('## Kế hoạch\n\n## Kết quả', '## Kế hoạch\n\nP.\n\n## Kết quả'));
  });

  it('a ~~~ block wrapping ``` does not close on the ``` line, so `## Kết quả` is filled once', () => {
    const ticket = '# T\n\n## Yêu cầu\n\n~~~md\n```\n## Kết quả\n~~~\n\n## Kết quả\n';

    const out = replaceSection(ticket, RESULT_SECTION, 'Đã làm.');
    expect(out).toBe(`${ticket}\nĐã làm.\n`);
    expect(out.match(/^## Kết quả$/gm)).toHaveLength(2); // the example and the real one, no duplicate added
    expect(replaceSection(ticket, PLAN_SECTION, 'P.')).toBe(ticket.replace(/## Kết quả\n$/, '## Kế hoạch\n\nP.\n\n## Kết quả\n'));
  });

  it('a closing line with an info string or a shorter fence does not close the block', () => {
    const ticket = '## Yêu cầu\n\n````\n```\n```` md\n## Kế hoạch\n````\n\n## Kế hoạch\n\nThật.\n';
    expect(sectionBody(ticket, PLAN_SECTION)).toBe('Thật.');
  });
});

describe('nestHeadings', () => {
  it('moves the highest heading to the given level, leaving code fences alone', () => {
    expect(nestHeadings('# Plan\n\n## Bước\n\n```\n# không phải\n```', 3)).toBe('### Plan\n\n#### Bước\n\n```\n# không phải\n```');
    expect(nestHeadings('##### a\n###### b', 5)).toBe('##### a\n###### b');
    expect(nestHeadings('Không có heading.', 3)).toBe('Không có heading.');
  });
});

describe('ticketEntry', () => {
  it('reads a one-file Ticket, a legacy folder, and skips anything else', () => {
    const base = mkdtempSync(join(tmpdir(), 'tickets-'));
    writeFileSync(join(base, '01-one.md'), '# One\n');
    mkdirSync(join(base, '02-folder'));
    writeFileSync(join(base, '02-folder/spec.md'), '# Folder\n');
    mkdirSync(join(base, '03-empty'));
    writeFileSync(join(base, 'README.md'), '# Index\n');

    expect(ticketEntry(base, '01-one.md')).toEqual({ name: '01-one', file: join(base, '01-one.md'), oneFile: true });
    expect(ticketEntry(base, '02-folder')).toEqual({ name: '02-folder', file: join(base, '02-folder/spec.md'), oneFile: false });
    expect(ticketEntry(base, '03-empty')).toBeNull();
    expect(ticketEntry(base, 'README.md')).toBeNull();
  });
});
