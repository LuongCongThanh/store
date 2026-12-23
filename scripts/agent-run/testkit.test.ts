// @vitest-environment node
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { afterEach, expect, it } from 'vitest';

import { gitTestEnv } from './testkit';

// A Git hook running in a worktree exports GIT_DIR (and other GIT_* variables). A test that
// creates a temporary repository must not let them steer its git commands into the real one.

const dirs: string[] = [];
const tempDir = (prefix: string) => {
  const dir = mkdtempSync(join(tmpdir(), prefix));
  dirs.push(dir);
  return dir;
};
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

const git = (cwd: string, env: NodeJS.ProcessEnv, ...args: string[]) =>
  execFileSync('git', args, { cwd, env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();

function decoyRepo() {
  const decoy = tempDir('git-env-decoy-');
  git(decoy, gitTestEnv({}), 'init', '-q', '-b', 'decoy');
  git(decoy, gitTestEnv({}), '-c', 'user.email=d@e.f', '-c', 'user.name=d', 'commit', '-q', '--allow-empty', '-m', 'decoy');
  return decoy;
}

/** The repo's local `user.*` config; `git config --get-regexp` exits 1 when no key matches. */
const userConfig = (repo: string) => {
  const r = spawnSync('git', ['config', '--local', '--get-regexp', '^user\\.'], { cwd: repo, env: gitTestEnv({}), encoding: 'utf8' });
  expect([0, 1], r.stderr).toContain(r.status);
  return r.stdout.trim();
};

function configureTempRepo(env: NodeJS.ProcessEnv) {
  const repo = tempDir('git-env-repo-');
  git(repo, env, 'init', '-q', '-b', 'dev');
  git(repo, env, 'config', 'user.name', 'Temp test');
  return repo;
}

it('keeps git in the temp repo under a parent GIT_DIR', () => {
  // Without the helper the commands land in the decoy, as they landed in the real repo.
  const decoy = decoyRepo();
  configureTempRepo({ ...process.env, GIT_DIR: join(decoy, '.git') });
  expect(userConfig(decoy)).toBe('user.name Temp test');

  const untouched = decoyRepo();
  const log = git(untouched, gitTestEnv({}), 'log', '--oneline');
  const repo = configureTempRepo(gitTestEnv({ ...process.env, GIT_DIR: join(untouched, '.git') }));
  git(repo, gitTestEnv({}), '-c', 'user.email=t@e.f', 'commit', '-q', '--allow-empty', '-m', 'temp');

  expect(userConfig(untouched)).toBe('');
  expect(git(untouched, gitTestEnv({}), 'log', '--oneline')).toBe(log);
  expect(git(repo, gitTestEnv({}), 'log', '--format=%s')).toBe('temp');
});

it('drops every GIT_ variable and keeps the rest', () => {
  const env = gitTestEnv({
    PATH: '/bin',
    GIT_DIR: '/repo/.git',
    GIT_WORK_TREE: '/repo',
    GIT_INDEX_FILE: '/repo/.git/index',
    GIT_COMMON_DIR: '/repo/.git',
    GIT_OBJECT_DIRECTORY: '/repo/.git/objects',
    GIT_EXEC_PATH: '/git/libexec',
    HOME: '/home/u',
  });
  expect(env).toEqual({ PATH: '/bin', HOME: '/home/u' });
});
