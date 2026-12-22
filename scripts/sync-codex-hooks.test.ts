// @vitest-environment node
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { describe, expect, it } from 'vitest';

const root = fileURLToPath(new URL('..', import.meta.url));
const readJson = (path: string): unknown => JSON.parse(readFileSync(join(root, path), 'utf8'));

describe('.codex/hooks.json', () => {
  const codex = readJson('.codex/hooks.json');

  it('registers the same hooks as .claude/settings.json (run pnpm hooks:sync)', () => {
    const settings = readJson('.claude/settings.json');
    expect(settings).toHaveProperty('hooks');
    expect(codex).toEqual({ hooks: (settings as { hooks: unknown }).hooks });
  });

  it('holds no absolute path, so it works in any checkout', () => {
    expect(readFileSync(join(root, '.codex/hooks.json'), 'utf8')).not.toMatch(/\/home\/|\/Users\/|[A-Z]:\\\\/);
  });
});
