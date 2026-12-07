// @vitest-environment node
import { existsSync, mkdirSync, readFileSync, rmSync, symlinkSync, utimesSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { describe, expect, it } from 'vitest';

import { RUN_LOCK } from './run-lock';
import { runAgent } from './run';
import { isStepDone, readState, recordBlock, updateState } from './state';
import { on } from './testkit';
import { makeWorld, ONE_FILE_TICKET, PR_URL, reply, TASK_SPEC, type World } from './world';
import { canSymlink } from '../testing/can-symlink';

const spec = (w: World, task = '01-demo') => readFileSync(join(w.repo, 'docs/supporting/plan/tasks/todo', task, 'spec.md'), 'utf8');
const inbox = (w: World) => readFileSync(join(w.repo, '.agent-run/AGENT-INBOX.md'), 'utf8');
const roles = (w: World) => w.claudeCalls.map((c) => c.role);
const gatesRed = (failures: number) => {
  let n = 0;
  return on('pnpm exec tsx scripts/verify-gates.ts', () => {
    n++;
    // 1st call is the pre-start check (green); the next `failures` calls are red
    return n === 1 || n > failures + 1
      ? { code: 0, stdout: '{}' }
      : { code: 1, stdout: JSON.stringify({ gates: [{ name: 'lint', status: 'fail', log: 'lint boom' }] }) };
  });
};

describe('happy path (D39: script commits once, pushes, opens PR into dev, never merges)', () => {
  it('runs plan -> implement -> gates -> review -> retro -> metric -> commit -> push -> PR', async () => {
    const w = makeWorld({ tasks: { '01-demo': TASK_SPEC('approved:\n  files: [package.json]\n  commands: ["pnpm add zod"]') } });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toEqual({ kind: 'pr', task: '01-demo', url: PR_URL });
    expect(roles(w)).toEqual(['planner', 'implementer', 'reviewer', 'retro', 'pr-body']);
    const wt = w.wt('01-demo');
    const c = w.runner.calls;
    const at = (p: string) => c.findIndex((x) => x.startsWith(p));
    expect(at('git switch --no-overwrite-ignore -c feature/01-demo')).toBeGreaterThan(-1);
    expect(at(`pnpm tokens all --project-dir ${wt} --out ${join(wt, 'docs/supporting/plan/tasks/todo/01-demo/metric.md')}`)).toBeGreaterThan(-1);
    expect(c.filter((x) => x.startsWith('git commit'))).toEqual(['git commit -m feat(demo): add the thing']);
    expect(at('git commit')).toBeGreaterThan(at('pnpm tokens'));
    expect(at('git push -u origin feature/01-demo')).toBeGreaterThan(at('git commit'));
    expect(at('gh pr create --base dev --head feature/01-demo')).toBeGreaterThan(at('git push'));
    expect(c.some((x) => /\bmerge\b/.test(x) && !x.includes('merge-base'))).toBe(false);
    expect(spec(w)).toMatch(/status: review/);
    expect(readFileSync(join(w.repo, '.agent-run/prs/01-demo'), 'utf8')).toContain(PR_URL);
    expect(readFileSync(join(wt, 'docs/supporting/plan/tasks/todo/01-demo/spec.md'), 'utf8')).toContain('status: review');
    expect(w.notices.some((n) => n.includes(PR_URL))).toBe(true);
  });

  it('runs the next ready task in the same workspace only after the previous PR', async () => {
    const w = makeWorld({
      tasks: { '01-demo': TASK_SPEC(''), '02-next': TASK_SPEC('') },
      handlers: [on('git status --porcelain --untracked-files=all', { stdout: '' })],
    });

    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ kind: 'pr', task: '01-demo' });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ kind: 'pr', task: '02-next' });

    const calls = w.runner.calls;
    expect(calls.some((call) => call.startsWith('git worktree'))).toBe(false);
    expect(calls.indexOf('git switch --no-overwrite-ignore -c feature/02-next origin/dev')).toBeGreaterThan(
      calls.findIndex((call) => call.startsWith('gh pr create')),
    );
    expect(w.claudeCalls.filter(({ role }) => role === 'planner').map(({ req }) => req.cwd)).toEqual([w.wt('01-demo'), w.wt('01-demo')]);
    expect(spec(w, '02-next')).toContain('status: review');
  });

  it('keeps another task ready when the workspace is occupied by unfinished work', async () => {
    const w = makeWorld({ tasks: { '01-demo': TASK_SPEC(''), '02-next': TASK_SPEC('') } });
    w.script.planner = () => reply({ result: 'need_info', reason: 'Missing decision', questions: ['Which option?'] });

    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ kind: 'stopped', task: '01-demo', situation: 5 });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ kind: 'stopped', task: '02-next', situation: 16 });
    expect(spec(w, '02-next')).toContain('status: ready-for-agent');
    expect(roles(w)).toEqual(['planner']);
  });

  it('uses the selected Codex preflight and reuses the recorded implementer session for retro', async () => {
    const w = makeWorld();
    w.cfg.provider = 'codex';
    const checked: string[] = [];
    w.deps.codexPreflight = async (cwd) => {
      checked.push(cwd);
      expect(roles(w)).toEqual([]);
    };
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ kind: 'pr', task: '01-demo' });
    expect(checked).toEqual([w.wt('01-demo')]);
    expect(w.claudeCalls.find(({ role }) => role === 'retro')?.req.resume).toBe('impl-1');
    expect(readState(w.wt('01-demo')).provider).toBe('codex');
    expect(w.runner.calls.some((call) => call.startsWith('pnpm tokens'))).toBe(false);
  });

  it('leaves a legacy Claude task ready if someone attempts to resume it with Codex', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply({ result: 'need_info', reason: 'Missing decision' });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ kind: 'stopped', situation: 5 });
    const specPath = join(w.repo, 'docs/supporting/plan/tasks/todo/01-demo/spec.md');
    writeFileSync(specPath, spec(w).replace('status: needs-info', 'status: ready-for-agent'));
    updateState(w.wt('01-demo'), (state) => {
      delete state.provider;
    });

    w.cfg.provider = 'codex';
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ kind: 'stopped', situation: 16 });
    expect(spec(w)).toContain('status: ready-for-agent');
    expect(roles(w)).toEqual(['planner', 'implementer']);
  });

  it('passes env contract, remaining turns and the approved list to every call (D15, D43)', async () => {
    const w = makeWorld({ tasks: { '01-demo': TASK_SPEC('approved:\n  files: [package.json]\n  commands: ["pnpm add zod"]') } });
    await runAgent(w.deps, w.cfg);
    const [planner, impl, reviewer, retro] = w.claudeCalls.map((x) => x.req);
    expect(planner?.maxTurns).toBe(40);
    expect(impl?.maxTurns).toBe(37); // planner used 3
    expect(reviewer?.maxTurns).toBe(34);
    expect(planner?.env).toMatchObject({ AGENT_RUN: '1', AGENT_PHASE: 'plan' });
    expect(impl?.env).toMatchObject({ AGENT_PHASE: 'implement', AGENT_APPROVED: '{"paths":["package.json"],"commands":["pnpm add zod"]}' });
    expect(impl?.env.AGENT_TASK_DIR).toBe(join(w.wt('01-demo'), 'docs/supporting/plan/tasks/todo/01-demo'));
    expect(reviewer?.env.AGENT_PHASE).toBe('review');
    expect(retro).toMatchObject({ resume: 'impl-1', maxTurns: 5, phase: 'retro' });
    expect(retro?.prompt).toContain('/mattpocock-skills:retro');
    expect(retro?.prompt).toContain('## Đề xuất cho môi trường');
  });

  it('PR body is validated with check-pr-body.sh using BODY, and the PR gets the commit subject as title', async () => {
    const w = makeWorld();
    await runAgent(w.deps, w.cfg);
    const i = w.runner.calls.indexOf('bash scripts/check-pr-body.sh');
    expect(w.runner.opts[i]?.env?.BODY).toBe('body');
    expect(w.runner.calls.find((x) => x.startsWith('gh pr create'))).toContain('--title feat(demo): add the thing');
  });

  it('replaces an invalid commit_message with a safe generated one', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply({ result: 'ok', reason: 'x', commit_message: 'Added Claude hook.' }, { sessionId: 'impl-1' });
    await runAgent(w.deps, w.cfg);
    expect(w.runner.calls.filter((x) => x.startsWith('git commit'))).toEqual(['git commit -m feat: complete task 01 demo']);
  });
});

describe('selection (situations 1, 2)', () => {
  it('1: no ready task -> stopped, inbox line, notification, no worktree', async () => {
    const w = makeWorld({ tasks: { '01-demo': '---\nstatus: todo\n---\n' } });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 1, task: null });
    expect(inbox(w)).toContain('| - | 1 |');
    expect(w.notices).toHaveLength(1);
    expect(w.runner.calls).toEqual([]);
  });
  it('2: skips a task whose blocker is not done and runs the next, without telling the human', async () => {
    const w = makeWorld({
      tasks: { '01-a': '---\nstatus: review\n---\n', '02-b': TASK_SPEC('blocked-by: [01-a]'), '03-c': TASK_SPEC('') },
    });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'pr', task: '03-c' });
    expect(spec(w, '02-b')).toContain('status: ready-for-agent');
    expect(w.logs.some((l) => l.includes('situation 2') && l.includes('02-b'))).toBe(true);
    expect(inbox(w)).not.toContain('02-b');
  });
});

describe('before the agent starts (situations 3, 4, 13)', () => {
  it('3: pre-start gates red -> blocked, no claude call', async () => {
    const w = makeWorld({ handlers: [on('pnpm exec tsx scripts/verify-gates.ts', { code: 1, stdout: '{"gates":[]}' })] });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 3 });
    expect(spec(w)).toContain('status: blocked');
    expect(w.claudeCalls).toHaveLength(0);
  });
  it('3: dev server port busy for a ui task -> blocked, server never counted as stopped twice', async () => {
    const w = makeWorld({ tasks: { '01-demo': TASK_SPEC('').replace('kind: logic', 'kind: ui') } });
    w.devServer.busy = true;
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 3 });
    expect(roles(w)).toEqual(['planner', 'implementer']);
  });
  it('refuses a dirty checkout before switching branches or calling an agent', async () => {
    const w = makeWorld({ handlers: [on('git status --porcelain --untracked-files=all', { stdout: ' M src/a.ts' })] });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 16 });
    expect(spec(w)).toContain('status: ready-for-agent');
    expect(roles(w)).toEqual([]);
    expect(w.runner.calls.some((call) => call.startsWith('git switch'))).toBe(false);
  });
  it('13: the guard hook does not block -> stop before any agent call', async () => {
    const w = makeWorld({
      handlers: [
        (cmd, args) =>
          cmd.replaceAll('\\', '/').endsWith('.bin/tsx') && args[0]?.endsWith('agent-guard.ts') ? { code: 1, stderr: 'crash' } : undefined,
      ],
    });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 13 });
    expect(w.claudeCalls).toHaveLength(0);
  });
  it('13: any unexpected exception is a catch-all stop with the raw error', async () => {
    const w = makeWorld();
    w.script.planner = () => {
      throw new Error('kaboom raw');
    };
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 13 });
    expect(out.kind === 'stopped' && out.action).toContain('kaboom raw');
    expect(inbox(w)).toContain('| 01-demo | 13 |');
  });
});

describe('agent asks or is denied (situations 5, 6)', () => {
  it('5: planner need_info -> needs-info and the questions are written into the spec', async () => {
    const w = makeWorld();
    w.script.planner = () => reply({ result: 'need_info', reason: 'unclear', questions: ['Giá có VAT không?', 'Tối đa mấy ảnh?'] });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 5 });
    expect(spec(w)).toContain('status: needs-info');
    expect(spec(w)).toMatch(/## Câu hỏi cho người duyệt \(planner, 2026-11-16 09:30\)\n\n- Giá có VAT không\?\n- Tối đa mấy ảnh\?/);
    expect(roles(w)).toEqual(['planner']);
  });
  it('6: planner needs_approval -> needs-info', async () => {
    const w = makeWorld();
    w.script.planner = () => reply({ result: 'blocked', reason: 'needs_approval: package.json' });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 6 });
    expect(spec(w)).toContain('status: needs-info');
  });
  it('6: implementer needs_approval lists what it asked for', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply({ result: 'blocked', reason: 'needs_approval', requested: { paths: ['next.config.ts'], commands: [] } });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ situation: 6 });
    expect(out.kind === 'stopped' && out.action).toContain('next.config.ts');
  });
  it('13: structured output that is not valid is a catch-all stop', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply({ result: 'maybe' });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 13 });
  });
});

describe('fix loop (situations 7, 14; D19)', () => {
  it('red gate -> resumes the implementer session to fix; green afterwards', async () => {
    const w = makeWorld({ handlers: [gatesRed(1)] });
    const out = await runAgent(w.deps, w.cfg);
    expect(out.kind).toBe('pr');
    const fixes = w.claudeCalls.filter((c) => c.role === 'implementer');
    expect(fixes).toHaveLength(2);
    expect(fixes[1]?.req.resume).toBe('impl-1');
    expect(fixes[1]?.req.prompt).toContain('lint boom');
    expect(fixes[1]?.req.prompt).toContain('mattpocock-skills:diagnosing-bugs');
    expect(readState(w.wt('01-demo')).fixAttempts).toBe(1);
  });
  it('7: still red after 3 fixes -> blocked', async () => {
    const w = makeWorld({ handlers: [gatesRed(99)] });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 7 });
    expect(w.claudeCalls.filter((c) => c.role === 'implementer')).toHaveLength(4); // 1 build + 3 fixes
    expect(spec(w)).toContain('status: blocked');
    expect(roles(w)).not.toContain('reviewer');
  });
  it('the fix counter is shared with the Stop hook: 2 hook blocks leave only 1 fix', async () => {
    const w = makeWorld({ handlers: [gatesRed(99)] });
    w.script.implementer = (req, n) => {
      if (n === 1) updateState(req.cwd, (s) => (s.fixAttempts = 2));
    };
    await runAgent(w.deps, w.cfg);
    expect(w.claudeCalls.filter((c) => c.role === 'implementer')).toHaveLength(2);
  });
  it('14: bundle regression -> needs-info, no fix call', async () => {
    const report = { bundle: { regressions: [{ route: '/', baseline: 100, current: 130, increasePct: 30 }] } };
    const w = makeWorld({
      tasks: { '01-demo': TASK_SPEC('').replace('kind: logic', 'kind: ui') },
      handlers: [
        (() => {
          let n = 0;
          return on('pnpm exec tsx scripts/verify-gates.ts', () => (++n === 1 ? { code: 0 } : { code: 2, stdout: JSON.stringify(report) }));
        })(),
      ],
    });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 14 });
    expect(out.kind === 'stopped' && out.action).toContain('/ +30.0%');
    expect(spec(w)).toContain('status: needs-info');
    expect(w.claudeCalls.filter((c) => c.role === 'implementer')).toHaveLength(1);
  });
  it('passes --kind to verify-gates', async () => {
    const w = makeWorld();
    await runAgent(w.deps, w.cfg);
    expect(w.runner.calls.filter((c) => c.includes('verify-gates')).some((c) => c.includes('--kind logic'))).toBe(true);
  });
});

describe('review (D27) and UI checks (D30)', () => {
  it('blocker finding -> counted fix, gates run again, minor findings reach the PR body prompt', async () => {
    const w = makeWorld();
    w.script.reviewer = () =>
      reply({
        result: 'blocked',
        reason: 'changes_requested',
        findings: [
          { severity: 'blocker', message: 'AC 2 unmet', file: 'src/a.ts' },
          { severity: 'nit', message: 'rename x' },
        ],
      });
    const out = await runAgent(w.deps, w.cfg);
    expect(out.kind).toBe('pr');
    expect(roles(w)).toEqual(['planner', 'implementer', 'reviewer', 'implementer', 'retro', 'pr-body']);
    expect(w.claudeCalls[3]?.req.prompt).toContain('AC 2 unmet');
    expect(w.claudeCalls[3]?.req.prompt).not.toContain('rename x');
    expect(readState(w.wt('01-demo')).fixAttempts).toBe(1);
    expect(w.runner.calls.filter((c) => c.includes('verify-gates'))).toHaveLength(3); // pre-start, after build, after review fix
    expect(w.claudeCalls[5]?.req.prompt).toContain('rename x');
  });
  it('blocker findings with no fix left -> situation 7', async () => {
    const w = makeWorld();
    w.script.implementer = (req, n) => {
      if (n === 1) updateState(req.cwd, (s) => (s.fixAttempts = 3));
    };
    w.script.reviewer = () => reply({ result: 'blocked', reason: 'changes_requested', findings: [{ severity: 'major', message: 'bug' }] });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 7 });
  });
  it('ui task: dev server runs on the configured port around the UI check and is stopped', async () => {
    const w = makeWorld({ tasks: { '01-demo': TASK_SPEC('').replace('kind: logic', 'kind: ui') } });
    expect((await runAgent(w.deps, w.cfg)).kind).toBe('pr');
    const artifact = /UI_ARTIFACT=(.+)/.exec(w.claudeCalls.find((c) => c.role === 'ui')!.req.prompt)![1]!;
    expect(JSON.parse(readFileSync(`${artifact}.json`, 'utf8'))).toMatchObject({
      evidence: { url: 'http://localhost:3100/vi', state: 'catalog loaded' },
    });
    expect(w.devServer).toMatchObject({ started: [3100], stopped: 1 });
    expect(roles(w)).toEqual(['planner', 'implementer', 'ui', 'reviewer', 'retro', 'pr-body']);
  });
  it('ui check findings of severity major feed the fix loop', async () => {
    const w = makeWorld({ tasks: { '01-demo': TASK_SPEC('').replace('kind: logic', 'kind: ui') } });
    w.script.ui = (req) => {
      const artifact = /UI_ARTIFACT=(.+)/.exec(req.prompt)?.[1] as string;
      writeFileSync(artifact, Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]));
      return reply({
        result: 'ok',
        reason: 'x',
        findings: [{ severity: 'major', message: 'overflow on 360px' }],
        evidence: {
          url: 'http://localhost:3100/vi',
          viewport: { width: 360, height: 800 },
          state: 'catalog loaded',
          actions: ['checked overflow'],
          artifact,
        },
      });
    };
    await runAgent(w.deps, w.cfg);
    expect(w.claudeCalls.find((c) => c.role === 'implementer' && c.req.resume)?.req.prompt).toContain('overflow on 360px');
  });
  it.each(['blocked', 'need_info', 'malformed', 'wrong-url', 'missing-artifact'])(
    'stops UI %s before review/PR and cleans up the server',
    async (failure) => {
      const w = makeWorld({ tasks: { '01-demo': TASK_SPEC('').replace('kind: logic', 'kind: ui') } });
      w.script.ui = () =>
        reply(
          failure === 'malformed'
            ? {}
            : {
                result: failure === 'need_info' ? 'need_info' : failure === 'blocked' ? 'blocked' : 'ok',
                reason: 'browser unavailable',
                findings: [],
                evidence: {
                  url: failure === 'wrong-url' ? 'https://example.com/vi' : 'http://localhost:3100/vi',
                  viewport: { width: 390, height: 844 },
                  state: 'loaded',
                  actions: ['opened page'],
                  artifact: 'missing.png',
                },
              },
        );
      expect((await runAgent(w.deps, w.cfg)).kind).toBe('stopped');
      expect(w.devServer.stopped).toBe(1);
      expect(roles(w)).not.toContain('reviewer');
      expect(w.runner.calls.some((c) => c.startsWith('gh pr create'))).toBe(false);
    },
  );
  // The symlink case needs a symlink: left out on Windows without Developer Mode (EPERM).
  it.each(['stale', ...(canSymlink ? ['symlink'] : []), 'wrong-path', 'wrong-origin', 'zero-viewport', 'empty-actions', 'empty-state'])(
    'rejects UI evidence with %s even with a screenshot',
    async (failure) => {
      const w = makeWorld({ tasks: { '01-demo': TASK_SPEC('').replace('kind: logic', 'kind: ui') } });
      w.script.ui = (req) => {
        const artifact = /UI_ARTIFACT=(.+)/.exec(req.prompt)?.[1] as string;
        const other = join(w.repo, 'other.png');
        writeFileSync(failure === 'symlink' ? other : artifact, Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]));
        if (failure === 'symlink') symlinkSync(other, artifact);
        if (failure === 'stale') utimesSync(artifact, new Date(0), new Date(0));
        return reply({
          result: 'ok',
          reason: 'checked',
          findings: [],
          evidence: {
            url: failure === 'wrong-origin' ? 'http://localhost:9999/vi' : 'http://localhost:3100/vi',
            viewport: { width: failure === 'zero-viewport' ? 0 : 390, height: 844 },
            state: failure === 'empty-state' ? '' : 'loaded',
            actions: failure === 'empty-actions' ? [] : ['opened catalog'],
            artifact: failure === 'wrong-path' ? other : artifact,
          },
        });
      };
      expect((await runAgent(w.deps, w.cfg)).kind).toBe('stopped');
      expect(w.devServer.stopped).toBe(1);
      expect(roles(w)).not.toContain('reviewer');
    },
  );
  it('logic task: no dev server', async () => {
    const w = makeWorld();
    await runAgent(w.deps, w.cfg);
    expect(w.devServer.started).toEqual([]);
  });
});

describe('limits and failures (situations 8, 9, 10, 11)', () => {
  it('8: max_turns -> blocked and the turns used are recorded', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply(undefined, { kind: 'max_turns', numTurns: 38, detail: 'max' });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 8 });
    expect(spec(w)).toContain('status: blocked');
    expect(readState(w.wt('01-demo')).turnsUsed).toBe(41);
  });
  it('8: no turns left before a call -> stop without calling claude', async () => {
    const w = makeWorld();
    w.script.planner = (req) => {
      writeFileSync(join(req.env.AGENT_TASK_DIR as string, 'plan.md'), '# plan');
      return reply({ result: 'ok', reason: 'p' }, { numTurns: 39 });
    };
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ situation: 8 });
    expect(roles(w)).toEqual(['planner']);
  });
  it('9: same tool + target blocked 3 times -> needs-info (checked before interpreting the result)', async () => {
    const w = makeWorld();
    w.script.implementer = (req) => {
      for (let i = 0; i < 3; i++) recordBlock(req.cwd, { tool: 'Edit', target: 'package.json' });
      return reply({ result: 'ok', reason: 'x' });
    };
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ situation: 9 });
    expect(spec(w)).toContain('status: needs-info');
  });
  it('10: .agent-stop before start -> stop with no notification and no inbox line', async () => {
    const w = makeWorld();
    writeFileSync(join(w.repo, '.agent-stop'), '');
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 10 });
    expect(w.notices).toEqual([]);
    expect(w.runner.calls).toEqual([]);
  });
  it('10: .agent-stop created while an agent runs is honoured between steps; task stays resumable', async () => {
    const w = makeWorld();
    w.script.implementer = () => {
      writeFileSync(join(w.repo, '.agent-stop'), '');
      return reply({ result: 'ok', reason: 'x', commit_message: 'feat: x' });
    };
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ situation: 10 });
    expect(roles(w)).toEqual(['planner', 'implementer']);
    expect(spec(w)).toContain('status: ready-for-agent');
    expect(w.notices).toEqual([]);
  });
  it('11: claude crash / quota -> blocked, worktree kept, human told', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply(undefined, { kind: 'crash', detail: 'usage limit reached' });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ situation: 11 });
    expect(existsSync(w.wt('01-demo'))).toBe(true);
    expect(inbox(w)).toContain('| 01-demo | 11 |');
    expect(w.notices).toHaveLength(1);
  });
});

describe('PR creation (situation 12)', () => {
  it('invalid body gets one agent fix (resuming the writer session); then passes', async () => {
    let n = 0;
    const w = makeWorld({
      handlers: [
        on('bash scripts/check-pr-body.sh', () =>
          ++n === 1 ? { code: 1, stdout: 'Blocked: Missing required section: ## 5. Verification' } : { code: 0 },
        ),
      ],
    });
    w.script['pr-body'] = (_req, i) => reply({ body: i === 1 ? 'bad' : 'good' }, { sessionId: 'pr-1' });
    const out = await runAgent(w.deps, w.cfg);
    expect(out.kind).toBe('pr');
    const calls = w.claudeCalls.filter((c) => c.role === 'pr-body');
    expect(calls).toHaveLength(2);
    expect(calls[1]?.req.resume).toBe('pr-1');
    expect(calls[1]?.req.prompt).toContain('Missing required section');
  });
  it('still invalid after the fix -> situation 12, nothing pushed', async () => {
    const w = makeWorld({
      handlers: [on('bash scripts/check-pr-body.sh', { code: 1, stdout: 'Blocked: Tick exactly one PR Type checkbox (found 0)' })],
    });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ situation: 12 });
    expect(w.runner.calls.some((c) => c.startsWith('git push'))).toBe(false);
    expect(spec(w)).toContain('status: blocked');
  });
  it('a forbidden word in the body fails validation even when the script passes', async () => {
    const w = makeWorld();
    w.script['pr-body'] = () => reply({ body: 'edited .claude/hooks' });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 12 });
  });
  it('push failure -> 12', async () => {
    const w = makeWorld({ handlers: [on('git push', { code: 1, stderr: 'rejected' })] });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 12 });
  });
  it('gh pr create failure -> 12', async () => {
    const w = makeWorld({ handlers: [on('gh pr create', { code: 1, stderr: 'GraphQL error' })] });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 12 });
  });
});

describe('retro (situation 15, D26, D43 exception)', () => {
  it('15: retro out of turns -> one extra uncounted resume asks turns_needed; needs-info; inbox', async () => {
    const w = makeWorld();
    w.script.retro = () => reply(undefined, { kind: 'max_turns', sessionId: 'impl-1', numTurns: 6 });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 15 });
    expect(roles(w).slice(-2)).toEqual(['retro', 'retro-need']);
    expect(w.claudeCalls.at(-1)?.req.resume).toBe('impl-1');
    expect(out.kind === 'stopped' && out.action).toContain('retro task 01-demo cần thêm 4 lượt');
    expect(spec(w)).toContain('status: needs-info');
    expect(inbox(w)).toContain('| 01-demo | 15 |');
    const state = readState(w.wt('01-demo'));
    expect(state.stage).toBe('retro-wait');
    expect(state.turnsUsed).toBe(3 + 3 + 3); // planner + implementer + reviewer; retro not counted
    expect(w.runner.calls.some((c) => c.startsWith('git commit'))).toBe(false);
  });
  it('after retro-turns: resumes the OLD session with X turns, then commits and opens the PR (no re-plan, no re-implement)', async () => {
    const w = makeWorld();
    w.script.retro = (_r, n) =>
      n === 1 ? reply(undefined, { kind: 'max_turns', sessionId: 'impl-1', numTurns: 6 }) : reply(undefined, { sessionId: 'impl-1' });
    await runAgent(w.deps, w.cfg);
    const specFile = join(w.repo, 'docs/supporting/plan/tasks/todo/01-demo/spec.md');
    writeFileSync(
      specFile,
      readFileSync(specFile, 'utf8').replace('status: needs-info', 'status: ready-for-agent').replace('---\n\n#', 'retro-turns: 4\n---\n\n#'),
    );
    const before = w.claudeCalls.length;
    const out = await runAgent(w.deps, w.cfg);
    expect(out.kind).toBe('pr');
    const calls = w.claudeCalls.slice(before);
    expect(calls.map((c) => c.role)).toEqual(['retro', 'pr-body']);
    expect(calls[0]?.req).toMatchObject({ resume: 'impl-1', maxTurns: 4 });
    expect(readState(w.wt('01-demo')).resumeCount).toBe(0);
  });
  it('ready-for-agent again without retro-turns -> asks again (15) without calling claude', async () => {
    const w = makeWorld();
    w.script.retro = () => reply(undefined, { kind: 'max_turns', numTurns: 6 });
    await runAgent(w.deps, w.cfg);
    const specFile = join(w.repo, 'docs/supporting/plan/tasks/todo/01-demo/spec.md');
    writeFileSync(specFile, readFileSync(specFile, 'utf8').replace('status: needs-info', 'status: ready-for-agent'));
    const before = w.claudeCalls.length;
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 15 });
    expect(w.claudeCalls.length).toBe(before);
  });
});

describe('resume (D43)', () => {
  const stopAtImplementer = (w: World) => {
    w.script.implementer = (_req, n) =>
      n === 1 ? reply({ result: 'blocked', reason: 'needs_approval', requested: { paths: ['package.json'], commands: [] } }) : undefined;
  };
  const reready = (w: World, extra = '') => {
    const f = join(w.repo, 'docs/supporting/plan/tasks/todo/01-demo/spec.md');
    writeFileSync(
      f,
      readFileSync(f, 'utf8').replace('status: needs-info', 'status: ready-for-agent').replace('kind: logic', `kind: logic\n${extra}`),
    );
  };

  it('runs on the old worktree with a NEW implementer session, fresh 40 turns, resumeCount 1, plan.md kept, new approved list', async () => {
    const w = makeWorld();
    stopAtImplementer(w);
    await runAgent(w.deps, w.cfg);
    reready(w, 'approved:\n  files: [package.json]');
    const before = w.claudeCalls.length;
    const out = await runAgent(w.deps, w.cfg);
    expect(out.kind).toBe('pr');
    const calls = w.claudeCalls.slice(before);
    expect(calls.map((c) => c.role)).toEqual(['implementer', 'reviewer', 'retro', 'pr-body']); // planner skipped: plan.md exists
    expect(calls[0]?.req.resume).toBeUndefined();
    expect(calls[0]?.req.maxTurns).toBe(40);
    expect(calls[0]?.req.prompt).toContain('RESUMING');
    expect(calls[0]?.req.env.AGENT_APPROVED).toBe('{"paths":["package.json"],"commands":[]}');
    expect(readState(w.wt('01-demo')).resumeCount).toBe(1);
    expect(w.runner.calls.filter((c) => c.startsWith('git switch --no-overwrite-ignore -c'))).toHaveLength(1);
  });
  it('old blocks do not re-trigger situation 9 after approval', async () => {
    const w = makeWorld();
    w.script.implementer = (req, n) => {
      if (n === 1) {
        for (let i = 0; i < 3; i++) recordBlock(req.cwd, { tool: 'Edit', target: 'package.json' });
      }
    };
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 9 });
    reready(w, 'approved:\n  files: [package.json]');
    expect((await runAgent(w.deps, w.cfg)).kind).toBe('pr');
  });
  it('a stop on the 2nd resume becomes ready-for-human', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply({ result: 'blocked', reason: 'needs_approval', requested: { paths: ['a'], commands: [] } });
    await runAgent(w.deps, w.cfg); // fresh
    reready(w);
    await runAgent(w.deps, w.cfg); // resume 1
    expect(spec(w)).toContain('status: needs-info');
    reready(w);
    await runAgent(w.deps, w.cfg); // resume 2
    expect(spec(w)).toContain('status: ready-for-human');
    expect(readState(w.wt('01-demo')).resumeCount).toBe(2);
  });
  it('resume after a .agent-stop stop does not count as a resume', async () => {
    const w = makeWorld();
    w.script.implementer = (_req, n) => {
      if (n === 1) writeFileSync(join(w.repo, '.agent-stop'), '');
    };
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 10 });
    rmSync(join(w.repo, '.agent-stop'));
    expect((await runAgent(w.deps, w.cfg)).kind).toBe('pr');
    expect(readState(w.wt('01-demo')).resumeCount).toBe(0);
  });
});

const reready = (w: World, status = 'blocked') => {
  const f = join(w.repo, 'docs/supporting/plan/tasks/todo/01-demo/spec.md');
  writeFileSync(f, readFileSync(f, 'utf8').replace(`status: ${status}`, 'status: ready-for-agent'));
};

describe('one task at a time (D15)', () => {
  const lockFile = (w: World) => join(w.repo, RUN_LOCK);
  const writeLock = (w: World, pid: number) => {
    mkdirSync(join(w.repo, '.agent-run'), { recursive: true });
    writeFileSync(lockFile(w), JSON.stringify({ pid, task: '02-other', startedAt: '2026-11-16T09:00:00.000Z' }));
  };

  it('a second invocation while another live run holds the lock exits with a clear message and touches nothing', async () => {
    const w = makeWorld();
    writeLock(w, 4242);
    w.proc.alive.add(4242);
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toEqual({ kind: 'locked', pid: 4242, task: '02-other' });
    expect(w.logs.join('\n')).toMatch(/đang chạy.*4242.*02-other/);
    expect(w.runner.calls).toEqual([]);
    expect(spec(w)).toContain('status: ready-for-agent');
    expect(inbox(w)).not.toContain('| 01-demo');
    expect(w.notices).toEqual([]);
  });
  it('a lock whose process is dead is stale: the run goes ahead', async () => {
    const w = makeWorld();
    writeLock(w, 4242); // not in w.proc.alive
    expect((await runAgent(w.deps, w.cfg)).kind).toBe('pr');
  });
  it('holds the lock (own pid + task) during the run and releases it afterwards, also after a stop', async () => {
    const w = makeWorld();
    let during: unknown;
    w.script.implementer = () => {
      during = JSON.parse(readFileSync(lockFile(w), 'utf8'));
    };
    await runAgent(w.deps, w.cfg);
    expect(during).toMatchObject({ pid: w.proc.pid, task: '01-demo' });
    expect(existsSync(lockFile(w))).toBe(false);
    const stopped = makeWorld();
    stopped.script.implementer = () => reply({ result: 'blocked', reason: 'x' });
    await runAgent(stopped.deps, stopped.cfg);
    expect(existsSync(lockFile(stopped))).toBe(false);
  });
});

describe('handoff on situations 7 and 8 (skill table)', () => {
  const handoffCalls = (w: World) => w.claudeCalls.filter((c) => c.role === 'handoff');
  it('7: resumes the implementer session with a small uncounted budget and writes handoff.md into the task dir', async () => {
    const w = makeWorld({ handlers: [gatesRed(99)] });
    w.script.handoff = () => reply(undefined, { result: '# Handoff\nnext: fix lint' });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 7 });
    const [call] = handoffCalls(w);
    expect(call?.req).toMatchObject({ resume: 'impl-1', maxTurns: 3 });
    expect(call?.req.prompt).toContain('/mattpocock-skills:handoff');
    expect(readFileSync(join(w.wt('01-demo'), 'docs/supporting/plan/tasks/todo/01-demo/handoff.md'), 'utf8')).toContain('next: fix lint');
    const state = readState(w.wt('01-demo'));
    expect(state.turnsUsed).toBe(3 + 3 + 3 * 3); // planner + implementer + 3 fixes; the handoff is not counted
  });
  it('8: also hands off when the turn budget is hit after an implementer session exists', async () => {
    const w = makeWorld();
    w.script.reviewer = () => reply({ result: 'blocked', reason: 'changes_requested', findings: [{ severity: 'major', message: 'x' }] });
    w.script.implementer = (_req, n) => (n === 2 ? reply(undefined, { kind: 'max_turns', numTurns: 50, sessionId: 'impl-1' }) : undefined);
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 8 });
    expect(handoffCalls(w)).toHaveLength(1);
  });
  it('a failing handoff call does not mask the original stop', async () => {
    const w = makeWorld({ handlers: [gatesRed(99)] });
    w.script.handoff = () => {
      throw new Error('handoff exploded');
    };
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 7 });
    expect(spec(w)).toContain('status: blocked');
    expect(w.logs.join('\n')).toContain('handoff exploded');
  });
  it('no handoff for other situations, and none without an implementer session', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply({ result: 'blocked', reason: 'needs_approval' });
    await runAgent(w.deps, w.cfg);
    expect(handoffCalls(w)).toHaveLength(0);
    const w2 = makeWorld();
    w2.script.planner = (req) => {
      writeFileSync(join(req.env.AGENT_TASK_DIR as string, 'plan.md'), '# plan');
      return reply({ result: 'ok', reason: 'p' }, { numTurns: 39 });
    };
    expect(await runAgent(w2.deps, w2.cfg)).toMatchObject({ situation: 8 });
    expect(handoffCalls(w2)).toHaveLength(0);
  });
});

describe('retro details (D26, D30)', () => {
  it('13: no recorded implementer session -> stop instead of silently skipping the retro', async () => {
    const w = makeWorld();
    w.script.implementer = () => reply({ result: 'ok', reason: 'done', commit_message: 'feat: x' }, { sessionId: null });
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toMatchObject({ kind: 'stopped', situation: 13 });
    expect(out.kind === 'stopped' && out.action).toMatch(/session/i);
    expect(w.runner.calls.some((c) => c.startsWith('git commit'))).toBe(false);
  });
  it('ui task: the retro prompt also runs learn-taste; logic task: it does not', async () => {
    const ui = makeWorld({ tasks: { '01-demo': TASK_SPEC('').replace('kind: logic', 'kind: ui') } });
    await runAgent(ui.deps, ui.cfg);
    expect(ui.claudeCalls.find((c) => c.role === 'retro')?.req.prompt).toContain('learn-taste');
    const logic = makeWorld();
    await runAgent(logic.deps, logic.cfg);
    expect(logic.claudeCalls.find((c) => c.role === 'retro')?.req.prompt).not.toContain('learn-taste');
  });
});

describe('test-presence rule re-checked by the script (D38/D19)', () => {
  it('verify-gates after the implementer gets --task-file (the pre-start run does not)', async () => {
    const w = makeWorld();
    await runAgent(w.deps, w.cfg);
    const gateCalls = w.runner.calls.filter((c) => c.includes('verify-gates'));
    expect(gateCalls[0]).not.toContain('--task-file');
    expect(gateCalls[1]).toContain(`--task-file ${join(w.wt('01-demo'), 'docs/supporting/plan/tasks/todo/01-demo/spec.md')}`);
  });
});

describe('resume from the right point (completed steps)', () => {
  it('records completed steps in state.json as the run advances', async () => {
    const w = makeWorld();
    await runAgent(w.deps, w.cfg);
    expect(readState(w.wt('01-demo')).completedSteps).toEqual(['plan', 'implement', 'gates', 'review', 'retro', 'committed', 'pushed']);
  });
  it('a crash in retro (11) resumes at retro only: no re-plan, re-implement, gates or review', async () => {
    const w = makeWorld();
    w.script.retro = (_r, n) => (n === 1 ? reply(undefined, { kind: 'crash', detail: 'network' }) : undefined);
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 11 });
    reready(w);
    const before = w.claudeCalls.length;
    const gatesBefore = w.runner.calls.filter((c) => c.includes('verify-gates')).length;
    expect((await runAgent(w.deps, w.cfg)).kind).toBe('pr');
    expect(w.claudeCalls.slice(before).map((c) => c.role)).toEqual(['retro', 'pr-body']);
    expect(w.runner.calls.filter((c) => c.includes('verify-gates')).length).toBe(gatesBefore);
  });
  it('after a push failure (12) the commit exists: resume goes straight to push and PR', async () => {
    let pushes = 0;
    const w = makeWorld({ handlers: [on('git push', () => (++pushes === 1 ? { code: 1, stderr: 'rejected' } : {}))] });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 12 });
    reready(w);
    const before = w.claudeCalls.length;
    const out = await runAgent(w.deps, w.cfg);
    expect(out).toEqual({ kind: 'pr', task: '01-demo', url: PR_URL });
    expect(w.runner.calls.filter((c) => c.startsWith('git commit'))).toHaveLength(1);
    expect(w.runner.calls.filter((c) => c.startsWith('git push'))).toHaveLength(2);
    expect(w.claudeCalls.slice(before)).toEqual([]); // the PR body from the first run is reused
  });
  it('a stop on a gate after implement resumes at gates (implement is not repeated)', async () => {
    const w = makeWorld({ handlers: [gatesRed(99)] });
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 7 });
    expect(isStepDone(w.wt('01-demo'), 'implement')).toBe(true);
    expect(isStepDone(w.wt('01-demo'), 'gates')).toBe(false);
  });
  it('an implementer question during a fix makes the next run implement again (the answer must be read)', async () => {
    const w = makeWorld({ handlers: [gatesRed(1)] });
    w.script.implementer = (_req, n) => (n === 2 ? reply({ result: 'need_info', reason: 'which rounding?' }) : undefined);
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 5 });
    expect(isStepDone(w.wt('01-demo'), 'implement')).toBe(false);
    expect(isStepDone(w.wt('01-demo'), 'plan')).toBe(true);
  });
});

describe('one-file Ticket (workspace ADR 0008)', () => {
  const TICKET = 'docs/supporting/plan/tasks/todo/01-demo.md';
  const ticket = (w: World) => readFileSync(join(w.repo, TICKET), 'utf8');
  const oneFileWorld = (text = ONE_FILE_TICKET('')) => {
    const w = makeWorld({
      tasks: { '01-demo.md': text },
      handlers: [
        on('pnpm tokens all', (args) => {
          writeFileSync(args[args.indexOf('--out') + 1] ?? '', '# Token\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n');
        }),
      ],
    });
    w.script.implementer = (req) => {
      writeFileSync(join(req.env.AGENT_TASK_DIR as string, 'report.md'), '# Báo cáo\n\n## Đã làm\n\nXong.\n');
    };
    return w;
  };
  const reready = (w: World) => writeFileSync(join(w.repo, TICKET), ticket(w).replace(/^status: .*$/m, 'status: ready-for-agent'));

  it('runs to a PR and merges plan, report and metric into the ticket, leaving the rest byte for byte', async () => {
    const w = oneFileWorld();

    expect(await runAgent(w.deps, w.cfg)).toEqual({ kind: 'pr', task: '01-demo', url: PR_URL });

    expect(roles(w)).toEqual(['planner', 'implementer', 'reviewer', 'retro', 'pr-body']);
    const text = ticket(w);
    expect(text.startsWith(ONE_FILE_TICKET('').replace('status: ready-for-agent', 'status: review'))).toBe(true);
    expect(text).toContain('\n## Kế hoạch\n\n### Plan\n\n## Kết quả\n\n### Báo cáo\n\n#### Đã làm\n\nXong.\n\n### Số đo\n\n#### Token\n');
    expect(existsSync(join(w.repo, 'docs/supporting/plan/tasks/todo/01-demo'))).toBe(false);
    expect(w.runner.calls.some((c) => c.startsWith('git switch --no-overwrite-ignore -c feature/01-demo'))).toBe(true);
  });

  it('gives agents a work dir in .agent-run and the ticket file as AGENT_TASK_FILE', async () => {
    const w = oneFileWorld();

    await runAgent(w.deps, w.cfg);

    const workDir = join(w.repo, '.agent-run/01-demo');
    for (const { req } of w.claudeCalls.filter((c) => c.role !== 'pr-body')) {
      expect(req.env).toMatchObject({ AGENT_TASK_DIR: workDir, AGENT_TASK_FILE: join(w.repo, TICKET) });
    }
    expect(w.claudeCalls[0]?.req.prompt).toContain(`Write ${workDir}/plan.md`);
    expect(w.runner.calls.filter((c) => c.includes('verify-gates'))[1]).toContain(`--task-file ${join(w.repo, TICKET)}`);
  });

  it('a run that stopped right after the planner wrote plan.md does not call the planner again', async () => {
    const w = oneFileWorld();
    w.script.planner = (req, n) => {
      if (n > 1) return undefined;
      writeFileSync(join(req.env.AGENT_TASK_DIR as string, 'plan.md'), '# Plan\n');
      return reply(undefined, { kind: 'crash', detail: 'usage limit reached' });
    };
    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 11 });
    reready(w);

    expect((await runAgent(w.deps, w.cfg)).kind).toBe('pr');

    expect(roles(w).filter((r) => r === 'planner')).toHaveLength(1);
    expect(ticket(w)).toContain('\n## Kế hoạch\n\n### Plan\n');
  });

  it('a fresh run clears an old work dir left in .agent-run, so the planner runs and no old text reaches the ticket', async () => {
    const w = oneFileWorld();
    const workDir = join(w.repo, '.agent-run/01-demo');
    mkdirSync(workDir, { recursive: true });
    writeFileSync(join(workDir, 'plan.md'), '# Plan cũ\n');
    writeFileSync(join(workDir, 'report.md'), '# Báo cáo cũ\n');
    w.script.implementer = () => undefined; // writes no report: an old report.md must not stand in for it

    await runAgent(w.deps, w.cfg);

    expect(roles(w)).toContain('planner');
    expect(ticket(w)).not.toContain('cũ');
    expect(existsSync(join(workDir, 'report.md'))).toBe(false);
  });

  it('skips the planner when the ticket already has a plan', async () => {
    const w = oneFileWorld(`${ONE_FILE_TICKET('')}\n## Kế hoạch\n\nNgười viết.\n`);

    expect((await runAgent(w.deps, w.cfg)).kind).toBe('pr');

    expect(roles(w)).not.toContain('planner');
    expect(ticket(w)).toContain('\n## Kế hoạch\n\nNgười viết.\n\n## Kết quả\n');
  });

  it('writes the planner questions into the ticket file', async () => {
    const w = oneFileWorld();
    w.script.planner = () => reply({ result: 'need_info', reason: 'unclear', questions: ['Giá có VAT không?'] });

    expect(await runAgent(w.deps, w.cfg)).toMatchObject({ situation: 5 });

    expect(ticket(w)).toContain('status: needs-info');
    expect(ticket(w)).toContain('- Giá có VAT không?');
  });
});
