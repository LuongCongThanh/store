'use strict';
// run-hook.cjs — run a repository hook script for any agent that reads .claude/settings.json.
//
// Hook registrations call this through one `node -e` command string, never `command` + `args`.
// Copilot ignores `args`: it runs a bare `node`, which parses the hook payload on stdin as
// JavaScript, exits 1 ("hook errored"), and Copilot then blocks the tool call.
//
// The registration finds the repository root with `git rev-parse --show-toplevel`, not
// CLAUDE_PROJECT_DIR: in a multi-root VS Code workspace Copilot runs every folder's hooks with
// that folder as cwd but sets CLAUDE_PROJECT_DIR to a single folder for all of them. This module
// resets CLAUDE_PROJECT_DIR to the real root for the script it runs.
//
// Exit code: the script's own, or 1 when the script cannot start. Copilot treats 1 as an error
// and blocks a pre-tool call; Claude Code reports it without blocking, so a Stop hook never wedges.

const { spawnSync } = require('node:child_process');
const { existsSync } = require('node:fs');
const { join, resolve } = require('node:path');

const ROOT = resolve(__dirname, '..');

/** Run `script` (relative to `root`) with the hook payload on inherited stdin; return its exit code. */
function runHook(script, { root = ROOT, env = process.env } = {}) {
  const file = join(root, script);
  if (!existsSync(file)) {
    process.stderr.write(`Hook script not found: ${file}\n`);
    return 1;
  }

  let args = [file];
  if (file.endsWith('.ts')) {
    try {
      args = [require.resolve('tsx/cli', { paths: [root] }), file];
    } catch {
      process.stderr.write(`Cannot run ${script}: tsx is not installed. Install dependencies first.\n`);
      return 1;
    }
  }

  const result = spawnSync(process.execPath, args, { stdio: 'inherit', env: { ...env, CLAUDE_PROJECT_DIR: root } });
  if (result.error) {
    process.stderr.write(`Cannot run ${script}: ${result.error.message}\n`);
    return 1;
  }
  return result.status ?? 1;
}

module.exports = (script) => {
  process.exitCode = runHook(script);
};
module.exports.runHook = runHook;
