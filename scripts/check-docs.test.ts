// @vitest-environment node
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';

import { afterEach, beforeEach, describe, expect, it } from 'vitest';

import { checkDocs } from './check-docs';

let root: string;

function write(path: string, contents: string): void {
  const target = join(root, path);
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, contents);
}

function task(name: string, frontmatter: string, body = ''): void {
  write(`docs/supporting/plan/tasks/todo/${name}/spec.md`, `---\n${frontmatter}\n---\n\nPart of 07-workflow-structure-map\n\n${body}\n`);
}

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), 'docs-check-'));
  write('package.json', '{"scripts":{}}\n');
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

describe('checkDocs local links and anchors', () => {
  it('accepts Unicode/duplicate headings, URL-encoded fragments and reference links', async () => {
    write('docs/guide.md', '# Tổng quan\n\n## Trả hàng\n\n## Trả hàng\n');
    write('README.md', '[một](docs/guide.md#tr%E1%BA%A3-h%C3%A0ng) [hai][second]\n\n[second]: docs/guide.md#trả-hàng-1\n');
    expect(await checkDocs(root, { format: false })).toEqual([]);
  });

  it('builds anchors the way GitHub does for inline code and removed punctuation in headings', async () => {
    write('docs/guide.md', '## Chat & Messaging\n\n### T.3. DTO không đi ra khỏi `api/`\n');
    write('README.md', '[a](docs/guide.md#chat--messaging) [b](docs/guide.md#t3-dto-không-đi-ra-khỏi-api)\n');
    expect(await checkDocs(root, { format: false })).toEqual([]);
  });

  it('checks Markdown formatting except files listed in .prettierignore', async () => {
    const unformatted = '#   Heading\n\n*  item\n';
    write('docs/own.md', unformatted);
    write('docs/agents/synced.md', unformatted);
    write('.prettierignore', 'docs/agents/synced.md\n');
    const problems = await checkDocs(root);
    expect(problems).toEqual(expect.arrayContaining([expect.stringContaining('docs/own.md: not formatted by Prettier')]));
    expect(problems.join('\n')).not.toContain('synced.md');
  });

  it('reports missing files and anchors but ignores examples in fences and inline code', async () => {
    write('README.md', '[bad](docs/missing.md) [anchor](#missing)\n\n`[inline](x.md)`\n\n```md\n[fenced](y.md)\n```\n');
    const problems = await checkDocs(root, { format: false });
    expect(problems).toEqual(expect.arrayContaining([expect.stringContaining('docs/missing.md'), expect.stringContaining('#missing')]));
    expect(problems.join('\n')).not.toContain('x.md');
    expect(problems.join('\n')).not.toContain('y.md');
  });

  it('does not require external or documented sibling-repository targets', async () => {
    write('README.md', '[web](https://example.com) [mail](mailto:a@example.com) [backend](../be-demo/docs/api.md)\n');
    expect(await checkDocs(root, { format: false })).toEqual([]);
  });

  it('resolves parent-relative links from the nested Markdown source before classifying siblings', async () => {
    write('existing.md', '# Existing\n');
    write('docs/guide.md', '[valid](../existing.md) [missing](../missing.md)\n');
    const problems = await checkDocs(root, { format: false });
    expect(problems).toEqual([expect.stringContaining('docs/guide.md: missing local link ../missing.md')]);
    expect(problems.join('\n')).not.toContain('../existing.md');
  });
});

describe('checkDocs file paths in inline code', () => {
  it('reports a maintained doc that names a missing repository file', async () => {
    write('src/shared/api/http.ts', '');
    write('docs/canonical/architecture/README.md', 'Transport: `src/shared/api/http.ts`, old: `src/shared/api/fetcher.ts`.\n');

    expect(await checkDocs(root, { format: false })).toEqual([
      'docs/canonical/architecture/README.md:1: names missing file src/shared/api/fetcher.ts',
    ]);
  });

  it('ignores globs, placeholders, fenced code and history docs', async () => {
    write('docs/canonical/architecture/README.md', 'Globs `src/**/*.test.ts` and `src/app/<route>/_lib/api.ts`.\n\n```\nsrc/gone.ts\n```\n');
    write('docs/canonical/adr/0001-x.md', 'Moved `src/old/env.ts` away.\n');
    write('docs/supporting/research/notes.md', 'Was `src/features/catalog.ts`.\n');

    expect(await checkDocs(root, { format: false })).toEqual([]);
  });
});

describe('checkDocs task graph', () => {
  it('rejects invalid metadata, missing blockers, cycles and mismatched task identity', async () => {
    task('01-one', 'status: made-up\nblocked-by: [02-missing]\nkind: nope', '# Spec 99: wrong');
    task('02-two', 'status: todo\nblocked-by: [03-three]\nkind: docs', '# Spec 02: two');
    task('03-three', 'status: todo\nblocked-by: [02-two]\nkind: docs', '# Spec 03: three');
    const text = (await checkDocs(root, { format: false })).join('\n');
    expect(text).toContain('invalid status');
    expect(text).toContain('invalid kind');
    expect(text).toContain('unknown blocker 02-missing');
    expect(text).toContain('task heading identity');
    expect(text).toContain('blocker cycle');
  });

  it('validates blockers and parent records across status folders', async () => {
    write('docs/supporting/plan/tasks/done/07-workflow-structure-map/spec.md', '---\nstatus: done\nkind: docs\n---\n');
    task('08-child', 'status: todo\nblocked-by: [07-workflow-structure-map]\nkind: docs');
    expect(await checkDocs(root, { format: false })).toEqual([]);
    write('docs/supporting/plan/tasks/wontfix/09-cancelled/spec.md', '---\nstatus: todo\nkind: docs\nblocked-by: [99-missing]\n---\n');
    expect((await checkDocs(root, { format: false })).join('\n')).toContain('unknown blocker 99-missing');
  });

  it('accepts the parser subset including multiline blockers and Wayfinder parent references', async () => {
    task('07-workflow-structure-map', 'status: in-progress\nblocked-by: []\nkind: docs\nlabels: [wayfinder:map]', '# Đồng bộ');
    task('08-child', 'status: review\nblocked-by:\n  - 07-workflow-structure-map\nkind: docs\nlabels:\n  - wayfinder:task', '# Child\n\nType: task');
    expect(await checkDocs(root, { format: false })).toEqual([]);
  });

  it('rejects a status that does not match the status folder', async () => {
    task('08-merged', 'status: done\nkind: docs');
    write('docs/supporting/plan/tasks/done/09-open/spec.md', '---\nstatus: review\nkind: docs\n---\n');

    const text = (await checkDocs(root, { format: false })).join('\n');

    expect(text).toContain('tasks/todo/08-merged/spec.md: status done belongs in tasks/done/');
    expect(text).toContain('tasks/done/09-open/spec.md: status review does not belong in tasks/done/');
  });

  it('requires the plan index to link every ticket at its current folder', async () => {
    task('07-workflow-structure-map', 'status: todo\nkind: docs');
    write('docs/supporting/plan/tasks/done/08-moved/spec.md', '---\nstatus: done\nkind: docs\n---\n');
    write('docs/supporting/plan/README.md', '[07](tasks/todo/07-workflow-structure-map/spec.md)\n');

    expect(await checkDocs(root, { format: false })).toEqual(['docs/supporting/plan/README.md: no link to ticket tasks/done/08-moved/']);
  });

  it('checks one-file Tickets like folders: status, kind, blockers, index link, and one identity per number', async () => {
    write('docs/supporting/plan/tasks/done/07-file.md', '---\nstatus: done\nkind: docs\n---\n\n# Xong\n\n## Yêu cầu\n');
    write('docs/supporting/plan/tasks/todo/08-file.md', '---\nstatus: todo\nkind: docs\nblocked-by: [07-file]\n---\n');
    write('docs/supporting/plan/README.md', '[07](tasks/done/07-file.md) [08](tasks/todo/08-file.md)\n');
    expect(await checkDocs(root, { format: false })).toEqual([]);

    write('docs/supporting/plan/tasks/todo/09-file.md', '---\nstatus: done\nkind: weird\nblocked-by: [99-missing]\n---\n');
    write('docs/supporting/plan/tasks/done/08-file/spec.md', '---\nstatus: done\nkind: docs\n---\n');
    const text = (await checkDocs(root, { format: false })).join('\n');

    expect(text).toContain('tasks/todo/09-file.md: status done belongs in tasks/done/');
    expect(text).toContain('tasks/todo/09-file.md: invalid kind weird');
    expect(text).toContain('tasks/todo/09-file.md: unknown blocker 99-missing');
    expect(text).toContain('no link to ticket tasks/todo/09-file.md');
    expect(text).toContain('duplicate task identity 08-file');
  });
});

describe('checkDocs live consumers', () => {
  it('reports literal links to removed docs in live roles but ignores historical task artifacts', async () => {
    write('.agents/skills/local/SKILL.md', 'Read docs/FRONTEND-GUIDE.md\n');
    write('docs/supporting/plan/tasks/todo/12-history/report.md', 'Removed docs/FRONTEND-GUIDE.md\n');
    const problems = await checkDocs(root, { format: false });
    expect(problems).toHaveLength(1);
    expect(problems[0]).toContain('.agents/skills/local/SKILL.md');
  });

  it('reports removed document paths wrapped in backticks in live source comments', async () => {
    write('src/example.ts', '// See `docs/FRONTEND-GUIDE.md` before editing.\n');
    const problems = await checkDocs(root, { format: false });
    expect(problems).toEqual([expect.stringContaining('src/example.ts: live consumer references removed document docs/FRONTEND-GUIDE.md')]);
  });
});
