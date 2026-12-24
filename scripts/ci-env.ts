import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { isAbsolute } from 'node:path';
import { pathToFileURL } from 'node:url';

export const CI_WORKFLOW = '.github/workflows/ci.yml';

const JOB_INDENT = 2;
const KEY_INDENT = 4;

function indentOf(line: string): number {
  return line.length - line.trimStart().length;
}

function unquote(value: string): string {
  const trimmed = value.replace(/\s+#.*$/, '').trim();
  const quoted = /^(['"])(.*)\1$/.exec(trimmed);
  return quoted ? (quoted[2] ?? '') : trimmed;
}

/**
 * The job-level `env:` of `job` in a GitHub Actions workflow, so local gates run with the same variables as CI.
 * Reads only the block form the repository uses (`env:` with `KEY: value` lines one level deeper).
 */
export function ciJobEnv(workflow: string, job: string): Record<string, string> {
  const lines = workflow.split(/\r?\n/);
  const start = lines.findIndex((line) => indentOf(line) === JOB_INDENT && line.trim() === `${job}:`);
  if (start === -1) throw new Error(`Job "${job}" not found in ${CI_WORKFLOW}.`);

  const env: Record<string, string> = {};
  let inEnv = false;
  for (const line of lines.slice(start + 1)) {
    if (line.trim() === '' || line.trimStart().startsWith('#')) continue;
    const indent = indentOf(line);
    if (indent <= JOB_INDENT) break;
    if (indent === KEY_INDENT) {
      inEnv = line.trim() === 'env:';
      continue;
    }
    if (!inEnv) continue;
    const match = /^([A-Za-z_][A-Za-z0-9_]*):\s*(.*)$/.exec(line.trim());
    if (match?.[1]) env[match[1]] = unquote(match[2] ?? '');
  }
  if (Object.keys(env).length === 0) throw new Error(`Job "${job}" in ${CI_WORKFLOW} has no job-level env.`);
  return env;
}

const PLAIN_ARG = /^[\w@%+=:,./-]+$/;

function quote(arg: string, platform: NodeJS.Platform): string {
  if (PLAIN_ARG.test(arg)) return arg;
  // cmd.exe has no single quotes; POSIX single quotes keep `$` and backslashes literal.
  if (platform === 'win32') return `"${arg.replace(/(["\\])/g, '\\$1')}"`;
  return `'${arg.replace(/'/g, `'\\''`)}'`;
}

/** One shell command line; each argument is quoted, so the shell keeps `-t "a b"` as one argument (Windows included). */
export function shellCommand(args: readonly string[], platform: NodeJS.Platform = process.platform): string {
  return args.map((arg) => quote(arg, platform)).join(' ');
}

function main(): void {
  const [job, separator, ...command] = process.argv.slice(2);
  if (!job || separator !== '--' || command.length === 0) {
    process.stderr.write('Usage: tsx scripts/ci-env.ts <ci job> -- <command> [args...]\n');
    process.exitCode = 2;
    return;
  }
  const env = ciJobEnv(readFileSync(CI_WORKFLOW, 'utf8'), job);
  process.stdout.write(`CI env (${CI_WORKFLOW} → ${job}): ${Object.keys(env).join(', ')}\n`);
  const result = spawnSync(shellCommand(command), { stdio: 'inherit', shell: true, env: { ...process.env, ...env } });
  process.exitCode = result.status ?? 1;
}

if (isAbsolute(process.argv[1] ?? '') && import.meta.url === pathToFileURL(process.argv[1] ?? '').href) main();
