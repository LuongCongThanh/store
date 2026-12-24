import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

import { describe, expect, it } from 'vitest';

function namespaces(locale: string): string[] {
  return readdirSync(path.join(__dirname, locale))
    .filter((file) => file.endsWith('.json'))
    .sort();
}

/** Flat `a.b.c` keys of one catalog; an array counts as a single leaf value. */
function flatKeys(value: unknown, prefix = ''): string[] {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return [prefix];
  return Object.entries(value).flatMap(([key, child]) => flatKeys(child, prefix === '' ? key : `${prefix}.${key}`));
}

function readKeys(locale: string, file: string): string[] {
  return flatKeys(JSON.parse(readFileSync(path.join(__dirname, locale, file), 'utf8'))).sort();
}

describe('message catalogs', () => {
  it('[TC-I18N-001] vi and en have the same namespaces', () => {
    expect(namespaces('en')).toEqual(namespaces('vi'));
  });

  it.each(namespaces('vi'))('[TC-I18N-001] en and vi have the same keys in %s', (file) => {
    expect(readKeys('en', file)).toEqual(readKeys('vi', file));
  });
});
