// Generates .codex/hooks.json from the `hooks` block of .claude/settings.json.
// Codex reads project hooks from .codex/hooks.json in the same format. Each registration resolves the
// repository root with `git rev-parse` and runs the script through scripts/run-hook.cjs by a relative
// path, so the generated file works in any checkout. scripts/sync-codex-hooks.test.ts fails on drift.
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const SETTINGS = fileURLToPath(new URL('../.claude/settings.json', import.meta.url));
const OUTPUT = fileURLToPath(new URL('../.codex/hooks.json', import.meta.url));

const { hooks } = JSON.parse(await readFile(SETTINGS, 'utf8'));
await writeFile(OUTPUT, `${JSON.stringify({ hooks }, null, 2)}\n`);
