import { afterEach, describe, expect, it, vi } from 'vitest';

import { EnvValidationError, parseEnv } from '@/shared/config/env';

const validDev = { NODE_ENV: 'development', NEXT_PUBLIC_SITE_URL: 'http://127.0.0.1:3000' };

function captureEnvError(source: Record<string, string | undefined>): EnvValidationError {
  try {
    parseEnv(source);
  } catch (error) {
    if (error instanceof EnvValidationError) return error;
    throw error;
  }
  throw new Error('expected parseEnv to throw an EnvValidationError');
}

describe('parseEnv', () => {
  it('accepts the minimal development environment and defaults API_ORIGIN', () => {
    const env = parseEnv(validDev);
    expect(env.API_ORIGIN).toBe('http://localhost:8080');
    expect(env.NEXT_PUBLIC_SITE_URL).toBe('http://127.0.0.1:3000');
  });

  it('defaults API_ORIGIN in test as well', () => {
    expect(parseEnv({ ...validDev, NODE_ENV: 'test' }).API_ORIGIN).toBe('http://localhost:8080');
  });

  it('requires API_ORIGIN in production and names it', () => {
    expect(() => parseEnv({ ...validDev, NODE_ENV: 'production' })).toThrow(/API_ORIGIN/);
  });

  it('accepts a production environment with API_ORIGIN', () => {
    const env = parseEnv({ ...validDev, NODE_ENV: 'production', API_ORIGIN: 'http://127.0.0.1:8080' });
    expect(env.API_ORIGIN).toBe('http://127.0.0.1:8080');
  });

  it('refuses API mocking in production and names NEXT_PUBLIC_API_MOCKING', () => {
    const production = { ...validDev, NODE_ENV: 'production', API_ORIGIN: 'http://127.0.0.1:8080' };

    expect(() => parseEnv({ ...production, NEXT_PUBLIC_API_MOCKING: 'true' })).toThrow(/NEXT_PUBLIC_API_MOCKING/);
    expect(parseEnv({ ...production, NEXT_PUBLIC_API_MOCKING: 'false' }).NEXT_PUBLIC_API_MOCKING).toBe('false');
  });

  it('allows API mocking in development and test', () => {
    expect(parseEnv({ ...validDev, NEXT_PUBLIC_API_MOCKING: 'true' }).NEXT_PUBLIC_API_MOCKING).toBe('true');
    expect(parseEnv({ ...validDev, NODE_ENV: 'test', NEXT_PUBLIC_API_MOCKING: 'true' }).NEXT_PUBLIC_API_MOCKING).toBe('true');
  });

  it('requires NEXT_PUBLIC_SITE_URL and names it', () => {
    expect(() => parseEnv({ NODE_ENV: 'development' })).toThrow(/NEXT_PUBLIC_SITE_URL/);
  });

  it('rejects a malformed URL and names the variable', () => {
    expect(() => parseEnv({ ...validDev, API_ORIGIN: 'not a url' })).toThrow(/API_ORIGIN/);
  });

  it('rejects an API_MOCKING value other than true or false', () => {
    expect(() => parseEnv({ ...validDev, NEXT_PUBLIC_API_MOCKING: 'yes' })).toThrow(/NEXT_PUBLIC_API_MOCKING/);
  });

  it('accepts the optional variables', () => {
    const env = parseEnv({
      ...validDev,
      NEXT_PUBLIC_API_MOCKING: 'true',
      NEXT_PUBLIC_APP_NAME: 'Shop',
    });
    expect(env.NEXT_PUBLIC_API_MOCKING).toBe('true');
  });

  it('throws an EnvValidationError listing every problem', () => {
    const { message } = captureEnvError({ NODE_ENV: 'production', NEXT_PUBLIC_API_MOCKING: 'x' });

    expect(message).toMatch(/NEXT_PUBLIC_SITE_URL/);
    expect(message).toMatch(/API_ORIGIN/);
    expect(message).toMatch(/NEXT_PUBLIC_API_MOCKING/);
  });

  it('accepts an optional IMAGE_STORAGE_HOST hostname and rejects a URL or wildcard', () => {
    expect(parseEnv({ ...validDev, IMAGE_STORAGE_HOST: 'bucket.s3.amazonaws.com' }).IMAGE_STORAGE_HOST).toBe('bucket.s3.amazonaws.com');
    expect(parseEnv(validDev).IMAGE_STORAGE_HOST).toBeUndefined();
    expect(() => parseEnv({ ...validDev, IMAGE_STORAGE_HOST: 'https://bucket.example.com' })).toThrow(/IMAGE_STORAGE_HOST/);
    expect(() => parseEnv({ ...validDev, IMAGE_STORAGE_HOST: '**.amazonaws.com' })).toThrow(/IMAGE_STORAGE_HOST/);
  });

  it('treats empty values as unset', () => {
    expect(parseEnv({ ...validDev, API_ORIGIN: '', IMAGE_STORAGE_HOST: '' }).API_ORIGIN).toBe('http://localhost:8080');
    expect(() => parseEnv({ NODE_ENV: 'development', NEXT_PUBLIC_SITE_URL: '' })).toThrow(/NEXT_PUBLIC_SITE_URL/);
  });

  it('reports an empty API_ORIGIN in production once, as required', () => {
    const { message } = captureEnvError({ ...validDev, NODE_ENV: 'production', API_ORIGIN: '' });
    const lines = message.split('\n').filter((line) => line.includes('API_ORIGIN'));

    expect(lines).toHaveLength(1);
    expect(lines[0]).toMatch(/required/);
  });

  it('rejects an API_ORIGIN with a trailing slash', () => {
    expect(() => parseEnv({ ...validDev, API_ORIGIN: 'http://127.0.0.1:8080/' })).toThrow(/API_ORIGIN.*must not end with a slash/);
  });
});

// The runtime readers keep module state (the one-time warning) and read `process.env` when the module loads,
// so each test loads a fresh copy after stubbing the environment.
async function loadFresh(): Promise<typeof import('@/shared/config/env')> {
  vi.resetModules();
  return import('@/shared/config/env');
}

afterEach(() => {
  vi.resetModules();
});

describe('readServerApiOrigin', () => {
  it('returns the configured origin without a trailing slash', async () => {
    vi.stubEnv('API_ORIGIN', 'http://backend.test:9000/');
    const { readServerApiOrigin } = await loadFresh();

    expect(readServerApiOrigin()).toBe('http://backend.test:9000');
  });

  it('falls back to the local Backend quietly outside production', async () => {
    vi.stubEnv('API_ORIGIN', '');
    vi.stubEnv('NODE_ENV', 'development');
    const error = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    const { readServerApiOrigin } = await loadFresh();

    expect(readServerApiOrigin()).toBe('http://localhost:8080');
    expect(error).not.toHaveBeenCalled();
  });

  it('uses the same default origin as parseEnv', async () => {
    vi.stubEnv('API_ORIGIN', '');
    const { readServerApiOrigin } = await loadFresh();

    expect(readServerApiOrigin()).toBe(parseEnv(validDev).API_ORIGIN);
  });

  it('logs loudly once when production has no origin', async () => {
    vi.stubEnv('API_ORIGIN', '');
    vi.stubEnv('NODE_ENV', 'production');
    const error = vi.spyOn(console, 'error').mockImplementation(() => undefined);
    const { readServerApiOrigin } = await loadFresh();

    expect(readServerApiOrigin()).toBe('http://localhost:8080');
    readServerApiOrigin();
    expect(error).toHaveBeenCalledTimes(1);
    expect(String(error.mock.calls[0]?.[0])).toContain('API_ORIGIN');
  });
});

describe('readSiteOrigin', () => {
  it('returns the configured site origin without a trailing slash', async () => {
    vi.stubEnv('NEXT_PUBLIC_SITE_URL', 'https://shop.example//');
    const { readSiteOrigin } = await loadFresh();

    expect(readSiteOrigin()).toBe('https://shop.example');
  });

  it('falls back to the local storefront when the variable is empty', async () => {
    vi.stubEnv('NEXT_PUBLIC_SITE_URL', '');
    const { readSiteOrigin } = await loadFresh();

    expect(readSiteOrigin()).toBe('http://localhost:3000');
  });
});
