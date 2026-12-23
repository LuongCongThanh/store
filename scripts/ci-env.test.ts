// @vitest-environment node
import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

import { CI_WORKFLOW, ciJobEnv, shellCommand } from './ci-env';

const WORKFLOW = `jobs:
  lint:
    runs-on: ubuntu-latest
    steps:
      - run: pnpm lint
  build:
    name: Production build
    env:
      NEXT_TELEMETRY_DISABLED: '1'
      NEXT_PUBLIC_API_MOCKING: "false"
      API_ORIGIN: http://127.0.0.1:8080 # local fixture
    steps:
      - name: Build
        env:
          STEP_ONLY: 'x'
        run: pnpm run build
  next:
    env:
      OTHER: '1'
`;

describe('ciJobEnv', () => {
  it('reads the job-level env and leaves step env and other jobs out', () => {
    expect(ciJobEnv(WORKFLOW, 'build')).toEqual({
      NEXT_TELEMETRY_DISABLED: '1',
      NEXT_PUBLIC_API_MOCKING: 'false',
      API_ORIGIN: 'http://127.0.0.1:8080',
    });
  });

  it('refuses a missing job or a job without env', () => {
    expect(() => ciJobEnv(WORKFLOW, 'deploy')).toThrow('Job "deploy" not found');
    expect(() => ciJobEnv(WORKFLOW, 'lint')).toThrow('has no job-level env');
  });

  it('turns API mocking off for the jobs local gates copy', () => {
    const workflow = readFileSync(CI_WORKFLOW, 'utf8');
    for (const job of ['build', 'production-browser']) {
      expect(ciJobEnv(workflow, job).NEXT_PUBLIC_API_MOCKING).toBe('false');
    }
  });
});

describe('shellCommand', () => {
  it('keeps plain arguments and quotes the rest as single arguments', () => {
    expect(shellCommand(['pnpm', 'exec', 'vitest', 'run', '-t', 'aborts "slow" request'])).toBe(
      'pnpm exec vitest run -t "aborts \\"slow\\" request"',
    );
  });
});
