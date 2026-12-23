#!/usr/bin/env node
// Lock version 2 hash of a skill folder, as `computedHash` in skills-lock.json.
// Usage: node lock-hash.mjs <skill folder>            → prints the hash
//        node lock-hash.mjs --check <skills-lock.json> → compares every entry with .agents/skills/<name>
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';

const SKIPPED_DIRS = new Set(['.git', '__pycache__', '__pypackages__']);
const SKIPPED_FILES = new Set(['metadata.json']);

function listFiles(root, dir = root) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return SKIPPED_DIRS.has(entry.name) ? [] : listFiles(root, path);
    if (SKIPPED_FILES.has(entry.name)) return [];
    return [relative(root, path).split(sep).join('/')];
  });
}

export function lockHash(root) {
  const files = listFiles(root).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  const hash = createHash('sha256');
  for (const file of files) {
    let content = readFileSync(join(root, file));
    if (!content.includes(0)) content = Buffer.from(content.toString('utf8').replace(/\r\n/g, '\n'));
    hash.update(file);
    hash.update('\0');
    hash.update(String(content.length));
    hash.update('\0');
    hash.update(content);
  }
  return hash.digest('hex');
}

const [flag, target] = process.argv.slice(2);
if (flag === '--check') {
  const lockPath = resolve(target);
  const { skills } = JSON.parse(readFileSync(lockPath, 'utf8'));
  let failed = 0;
  for (const [name, entry] of Object.entries(skills)) {
    const actual = lockHash(join(dirname(lockPath), '.agents', 'skills', name));
    const ok = actual === entry.computedHash;
    if (!ok) failed += 1;
    console.log(`${ok ? 'OK  ' : 'DIFF'} ${name}${ok ? '' : ` ${actual}`}`);
  }
  process.exitCode = failed ? 1 : 0;
} else if (flag) {
  console.log(lockHash(resolve(flag)));
} else {
  console.error('Usage: node lock-hash.mjs <skill folder> | --check <skills-lock.json>');
  process.exitCode = 2;
}
