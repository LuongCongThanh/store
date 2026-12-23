import { z } from 'zod';

/**
 * The one place the Storefront reads its environment variables.
 *
 * `parseEnv` validates the *full* `process.env` and only `next.config.ts` calls it, when Next.js loads it
 * (`next dev`, `next build`, `next start`): a missing or malformed variable stops the app with the
 * variable's name instead of failing later at runtime. App code must not call it, because a client bundle
 * holds only the inlined `NEXT_PUBLIC_*` values.
 *
 * `readServerApiOrigin` below is the runtime reader app code imports.
 * Add a new variable here, to `.env.example` and to the CI env blocks together.
 */
const DEFAULT_API_ORIGIN = 'http://localhost:8080';

const envSchema = z.object({
  NODE_ENV: z.enum(['development', 'production', 'test']).default('development'),

  // Storefront origin (metadataBase, canonical URLs, Node-side catalog client base).
  NEXT_PUBLIC_SITE_URL: z.url(),
  // Backend origin the `/api/v1/*` rewrite proxies to. Server-only. Optional in the schema: whether it
  // is required depends on NODE_ENV, which `parseEnv` enforces.
  API_ORIGIN: z
    .url()
    .refine((value) => !value.endsWith('/'), 'must not end with a slash (the rewrite appends /api/v1)')
    .optional(),

  // Optional hostname (no scheme, no wildcard) of the Backend's image storage, e.g. an S3 bucket. Added to
  // `images.remotePatterns` over https; unset means no storage host is allowed.
  IMAGE_STORAGE_HOST: z
    .string()
    .regex(/^[a-z0-9]([a-z0-9.-]*[a-z0-9])?$/i, 'must be a bare hostname such as bucket.s3.amazonaws.com')
    .optional(),

  NEXT_PUBLIC_API_MOCKING: z.enum(['true', 'false']).optional(),
  NEXT_PUBLIC_APP_NAME: z.string().min(1).optional(),
});

export type Env = Omit<z.output<typeof envSchema>, 'API_ORIGIN'> & { API_ORIGIN: string };

export class EnvValidationError extends Error {
  constructor(issues: readonly string[]) {
    const lines = issues.map((issue) => '  - ' + issue).join('\n');
    super(`Invalid environment variables:\n${lines}`);
    this.name = 'EnvValidationError';
  }
}

export function parseEnv(input: Record<string, string | undefined> = process.env): Env {
  // An empty value (`API_ORIGIN=` in a shell or compose file) counts as unset.
  const source = Object.fromEntries(Object.entries(input).filter(([, value]) => value !== ''));
  const result = envSchema.safeParse(source);
  const issues = result.success
    ? []
    : result.error.issues.map((issue) => {
        const name = issue.path.join('.');
        return name.length > 0 ? name + ': ' + issue.message : issue.message;
      });
  const nodeEnv = result.success ? result.data.NODE_ENV : source.NODE_ENV;
  if (nodeEnv === 'production' && source.API_ORIGIN === undefined) {
    issues.push('API_ORIGIN: is required when NODE_ENV=production (the Backend origin the /api/v1 proxy targets)');
  }
  if (nodeEnv === 'production' && source.NEXT_PUBLIC_API_MOCKING === 'true') {
    issues.push('NEXT_PUBLIC_API_MOCKING: must not be "true" when NODE_ENV=production (MSW never ships in a production build)');
  }
  if (!result.success || issues.length > 0) throw new EnvValidationError(issues);
  return { ...result.data, API_ORIGIN: result.data.API_ORIGIN ?? DEFAULT_API_ORIGIN };
}

const hasProcess = typeof process !== 'undefined';

const DEFAULT_SITE_ORIGIN = 'http://localhost:3000';

/**
 * Storefront origin (`NEXT_PUBLIC_SITE_URL`) without a trailing slash, for absolute URLs such as JSON-LD.
 * `parseEnv` already requires the variable when Next.js loads; the local default only covers code run
 * outside Next.js. Read literally so Next.js can inline it.
 */
export function readSiteOrigin(): string {
  const configured = hasProcess ? process.env.NEXT_PUBLIC_SITE_URL : undefined;
  if (configured === undefined || configured === '') return DEFAULT_SITE_ORIGIN;
  return configured.replace(/\/+$/, '');
}

let warnedMissingServerOrigin = false;

/**
 * Backend origin for server-side reads (`API_ORIGIN`, the same server-only setting the `/api/v1` rewrite
 * proxies to), without a trailing slash. Read at call time, never exposed to the browser. A missing value
 * falls back to the local Backend for development; in production that is a misconfiguration, so it is
 * logged loudly, once per process.
 */
export function readServerApiOrigin(): string {
  const configured = hasProcess ? process.env.API_ORIGIN : undefined;
  if (configured === undefined || configured === '') {
    if (hasProcess && process.env.NODE_ENV === 'production' && !warnedMissingServerOrigin) {
      warnedMissingServerOrigin = true;
      console.error(`[backend] API_ORIGIN is not set in production; server reads fall back to ${DEFAULT_API_ORIGIN}.`);
    }
    return DEFAULT_API_ORIGIN;
  }
  return configured.replace(/\/+$/, '');
}
