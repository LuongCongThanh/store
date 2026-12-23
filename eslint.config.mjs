import path from 'node:path';
import js from '@eslint/js';
import vitest from '@vitest/eslint-plugin';
import prettier from 'eslint-config-prettier';
import nextVitals from 'eslint-config-next/core-web-vitals';
import { createTypeScriptImportResolver } from 'eslint-import-resolver-typescript';
import importX from 'eslint-plugin-import-x';
import simpleImportSort from 'eslint-plugin-simple-import-sort';
import tailwindcss from 'eslint-plugin-tailwindcss';
import unusedImports from 'eslint-plugin-unused-imports';
import boundaries from 'eslint-plugin-boundaries';
import noRelativeImportPaths from 'eslint-plugin-no-relative-import-paths';
import sonarjs from 'eslint-plugin-sonarjs';
import tseslint from 'typescript-eslint';
import { boundaryElements, boundaryFiles, restrictedPathZones, SHOP_CHROME_FILES, shopChromeRestrictedPathZones } from './eslint.boundaries.mjs';

const tailwindEntryCss = path.join(import.meta.dirname, 'src/styles/globals.css');
const disableTypeChecked = tseslint.configs.disableTypeChecked;

const PRODUCTION_RESTRICTED_PATHS = [
  { name: 'next/router', message: 'App Router projects must use next/navigation instead of next/router.' },
  { name: 'next/head', message: 'Prefer the Metadata API in the App Router instead of next/head.' },
  { name: 'msw', message: 'MSW is for development and tests only; production code must not import it.' },
];

const MSW_PATTERN = {
  group: ['msw/*', '@/testing/msw/mocks/*', '@/testing/msw/mocks/**', '@/testing/msw/msw-browser', '@/testing/msw/msw-server'],
  message: 'MSW handlers, fixtures and workers are for development and tests only; production code must not import them.',
};

const LEGACY_TRANSPORT_PATTERN = {
  group: ['@/shared/api/legacy/*'],
  message: 'The axios transport is deleted by tickets 50–53; call the Backend through src/shared/api/backend-client.ts instead.',
};

/** Production files that use the legacy transport today. Each of tickets 50–53 removes its own files from this list. */
const LEGACY_TRANSPORT_CONSUMERS = [
  'src/shared/api/legacy/**',
  'src/app/*/\\(auth\\)/_lib/api/auth.ts',
  'src/app/*/\\(auth\\)/_lib/guard/AuthRuntimeProvider.tsx',
  'src/app/*/\\(shop\\)/\\(protected\\)/account/_lib/api/address.ts',
  'src/app/*/\\(shop\\)/\\(protected\\)/account/_lib/api/profile.ts',
  'src/app/*/\\(shop\\)/\\(protected\\)/checkout/_lib/api/checkout.ts',
  'src/app/*/\\(shop\\)/\\(protected\\)/orders/_lib/api/orders.ts',
  'src/app/*/\\(shop\\)/cart/_lib/api/cart.ts',
  'src/app/*/\\(shop\\)/wishlist/_lib/api/wishlist.ts',
  'src/app/*/\\(shop\\)/wishlist/_lib/hooks/useMoveToCart.ts',
  'src/app/*/\\(shop\\)/wishlist/_lib/hooks/useWishlist.ts',
  'src/app/*/\\(shop\\)/wishlist/_lib/utils/priceRange.ts',
  'src/app/*/\\(shop\\)/wishlist/_lib/utils/variantResolution.ts',
];

const eslintConfig = tseslint.config(
  js.configs.recommended,

  { ignores: ['dist/**', '.next/**', 'coverage/**', 'test-results/**'] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
    plugins: { 'import-x': importX },
    rules: {
      'import-x/no-cycle': ['error', { ignoreExternal: true, maxDepth: 3 }],
      'import-x/no-duplicates': 'error',
      // The TypeScript resolver below resolves `@/*` to `./src/*`, which this rule would then report as a parent import.
      // Ignoring the alias keeps the rule on literal `../` imports only, as before the resolver existed for it.
      'import-x/no-relative-parent-imports': ['error', { ignore: ['^@/'] }],
      'no-alert': 'error',
      'no-console': ['error', { allow: ['warn', 'error'] }],
      'no-debugger': 'error',
    },
  },
  {
    // Tests remain linted, but do not require TypeScript program analysis.
    ...disableTypeChecked,
    files: ['**/*.{test,spec}.{js,jsx,ts,tsx}', 'src/testing/**'],
    rules: {
      ...disableTypeChecked.rules,
      '@typescript-eslint/consistent-type-imports': 'off',
    },
  },
  {
    // Tooling files intentionally live outside the tsconfig.json program.
    ...disableTypeChecked,
    files: [
      '**/*.{js,jsx,mjs,cjs}',
      '**/*.config.{ts,tsx,mts,cts}',
      'eslint.config.*',
      'playwright.config.*',
      'postcss.config.*',
      'tailwind.config.*',
      'vitest.config.*',
    ],
    rules: {
      ...disableTypeChecked.rules,
      '@typescript-eslint/consistent-type-imports': 'off',
    },
  },

  // `nextVitals` already registers react/react-hooks/jsx-a11y/import; only layer overrides on top.
  ...nextVitals,
  {
    rules: {
      'react/button-has-type': 'error',
      'react/iframe-missing-sandbox': 'error',
      'react/jsx-boolean-value': ['error', 'never'],
      'react/jsx-no-useless-fragment': ['error', { allowExpressions: true }],
      'react/no-array-index-key': 'error',
      'react/no-danger-with-children': 'error',
      'react/no-unstable-nested-components': 'error',
      'react/self-closing-comp': 'error',
      'react-hooks/exhaustive-deps': 'error',
      'react/react-in-jsx-scope': 'off',
      'react/prop-types': 'off',
    },
    settings: {
      react: { version: 'detect' },
    },
  },

  {
    ignores: [
      '.next/**',
      'node_modules/**',
      'dist/**',
      'build/**',
      'coverage/**',
      '.husky/**',
      'public/**',
      'scripts/**',
      'src/shared/api/generated/**',
      'src/**/*.d.ts',
      '.skills/**',
      '.claude/**',
      '.codex/**',
      '.agent/**',
      '.agents/**',
    ],
  },

  {
    files: ['**/*.{js,jsx,mjs,cjs}'],
    languageOptions: disableTypeChecked.languageOptions,
    rules: disableTypeChecked.rules,
  },

  // Boundaries: cross-route-group isolation settings (global, applies to all files)
  // When adding a new route group (e.g. (admin)), no config changes needed — the pattern auto-detects it.
  {
    settings: {
      'boundaries/elements': boundaryElements,
      'boundaries/files': boundaryFiles,
      'boundaries/ignore': ['**/*.test.*', '**/*.spec.*', '**/*.d.ts', '.next/**'],
    },
  },

  {
    files: ['**/*.{ts,tsx,mts,cts}'],
    languageOptions: {
      parser: tseslint.parser,
      parserOptions: {
        // Re-enable type information after the `disableTypeChecked` blocks above for TS files they also match.
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
        ecmaVersion: 'latest',
        sourceType: 'module',
        ecmaFeatures: { jsx: true },
      },
    },
    plugins: {
      'simple-import-sort': simpleImportSort,
      tailwindcss,
      'unused-imports': unusedImports,
      'no-relative-import-paths': noRelativeImportPaths,
      boundaries,
      sonarjs,
    },
    rules: {
      // `no-undef` không đáng tin trên TypeScript; compiler xử lý chính xác hơn.
      'no-undef': 'off',

      // Dùng plugin unused-imports làm nguồn sự thật duy nhất cho unused code.
      '@typescript-eslint/no-unused-vars': 'off',
      'unused-imports/no-unused-imports': 'error',
      'unused-imports/no-unused-vars': ['error', { vars: 'all', varsIgnorePattern: '^_', args: 'after-used', argsIgnorePattern: '^_' }],

      // Giữ tính chặt nhưng tránh rule formatting gây nhiễu.
      '@typescript-eslint/consistent-type-imports': ['error', { prefer: 'type-imports', fixStyle: 'separate-type-imports' }],
      '@typescript-eslint/consistent-type-exports': ['error', { fixMixedExportsWithInlineTypeSpecifier: true }],
      '@typescript-eslint/consistent-type-assertions': ['error', { assertionStyle: 'as', objectLiteralTypeAssertions: 'never' }],
      '@typescript-eslint/no-empty-object-type': ['error', { allowInterfaces: 'with-single-extends' }],
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/no-floating-promises': ['error', { ignoreVoid: false }],
      '@typescript-eslint/no-misused-promises': ['error', { checksVoidReturn: { attributes: false } }],
      '@typescript-eslint/no-non-null-assertion': 'error',
      '@typescript-eslint/no-unnecessary-type-assertion': 'error',
      '@typescript-eslint/no-unnecessary-condition': ['error', { allowConstantLoopConditions: true }],
      '@typescript-eslint/prefer-nullish-coalescing': ['error', { ignorePrimitives: { boolean: false, string: false } }],
      '@typescript-eslint/prefer-optional-chain': 'error',
      '@typescript-eslint/strict-boolean-expressions': [
        'error',
        {
          allowString: false,
          allowNumber: false,
          allowNullableObject: false,
          allowNullableBoolean: false,
          allowNullableString: false,
          allowNullableNumber: false,
        },
      ],
      '@typescript-eslint/switch-exhaustiveness-check': 'error',
      '@typescript-eslint/no-inferrable-types': 'error',
      '@typescript-eslint/no-useless-empty-export': 'error',
      '@typescript-eslint/array-type': ['error', { default: 'array-simple' }],
      '@typescript-eslint/require-await': 'error',
      '@typescript-eslint/promise-function-async': 'error',
      '@typescript-eslint/explicit-function-return-type': 'off',
      '@typescript-eslint/explicit-module-boundary-types': 'off',
      '@typescript-eslint/consistent-type-definitions': 'off',

      'simple-import-sort/imports': [
        'error',
        {
          groups: [
            ['^react$', '^react-dom$', '^react/', '^next$', '^next/'],
            [String.raw`^\u0000`],
            ['^node:'],
            [String.raw`^@?\w`],
            ['^@/'],
            [String.raw`^.+\.s?css$`],
          ],
        },
      ],
      'simple-import-sort/exports': 'error',

      'tailwindcss/classnames-order': 'off',
      'tailwindcss/no-custom-classname': 'off', // false positives on data-[*]:* variants until eslint-plugin-tailwindcss v4 stable
      'tailwindcss/no-contradicting-classname': 'error',
      'tailwindcss/enforces-shorthand': 'error',
      'tailwindcss/no-unnecessary-arbitrary-value': 'error',

      'import-x/no-absolute-path': 'error',
      'import-x/no-self-import': 'error',
      'import-x/no-useless-path-segments': 'error',
      'import-x/no-relative-packages': 'error',
      'import-x/no-restricted-paths': ['error', { zones: restrictedPathZones }],
      'no-restricted-imports': [
        'error',
        {
          paths: [
            {
              name: 'next/router',
              message: 'App Router projects must use next/navigation instead of next/router.',
            },
            {
              name: 'next/head',
              message: 'Prefer the Metadata API in the App Router instead of next/head.',
            },
          ],
        },
      ],

      'no-relative-import-paths/no-relative-import-paths': ['error', { allowSameFolder: false, rootDir: 'src', prefix: '@' }],

      'react/prop-types': 'off',
      'react/react-in-jsx-scope': 'off',
      'react/jsx-uses-react': 'off',
      'react/no-children-prop': 'error',
      'react/no-danger-with-children': 'error',
      'react/prefer-read-only-props': 'error',
      'react/self-closing-comp': 'error',
      'react/jsx-boolean-value': ['error', 'never'],
      'react/jsx-curly-brace-presence': ['error', { props: 'never', children: 'never' }],
      'react/jsx-fragments': ['error', 'syntax'],
      'react/jsx-no-leaked-render': ['error', { validStrategies: ['coerce', 'ternary'] }],
      'react/no-array-index-key': 'error',
      'react/iframe-missing-sandbox': 'error',
      'react/no-unescaped-entities': 'off',
      'react/no-unstable-nested-components': 'error',
      'react/jsx-no-useless-fragment': ['error', { allowExpressions: true }],
      // Group A — Bug prevention
      'react/button-has-type': 'error',
      'react/hook-use-state': 'error',
      'react/checked-requires-onchange-or-readonly': 'error',
      'react/forward-ref-uses-ref': 'error',
      'react/destructuring-assignment': ['error', 'always'],

      'react-hooks/exhaustive-deps': 'error',

      // Group B — Naming conventions
      '@typescript-eslint/naming-convention': [
        'error',
        { selector: 'default', format: ['camelCase'], leadingUnderscore: 'allow' },
        { selector: 'import', format: ['camelCase', 'PascalCase'] },
        { selector: 'variable', format: ['camelCase', 'PascalCase', 'UPPER_CASE'], leadingUnderscore: 'allow' },
        // Functions: camelCase for utils, PascalCase for React components
        { selector: 'function', format: ['camelCase', 'PascalCase'] },
        // Parameters: allow PascalCase for component props passed as parameters (e.g. Icon: ComponentType)
        { selector: 'parameter', format: ['camelCase', 'PascalCase'], leadingUnderscore: 'allow' },
        // Properties intentionally unrestricted: API responses may use snake_case
        { selector: 'property', format: null },
        // Object literal methods: allow UPPER_CASE for constants (e.g. API_ENDPOINTS.PRODUCT: () => ...)
        { selector: 'objectLiteralMethod', format: ['camelCase', 'PascalCase', 'UPPER_CASE'] },
        { selector: 'typeLike', format: ['PascalCase'] },
        { selector: 'enumMember', format: ['UPPER_CASE', 'PascalCase'] },
      ],

      // Group C — Code quality (SonarJS)
      'sonarjs/cognitive-complexity': ['error', 15],
      'sonarjs/no-identical-functions': 'error',
      'sonarjs/no-redundant-boolean': 'error',
      'sonarjs/no-dead-store': 'error',
      'sonarjs/no-hook-setter-in-body': 'error',
      'sonarjs/no-uniq-key': 'error',
      'sonarjs/no-nested-template-literals': 'error',
      'sonarjs/prefer-immediate-return': 'error',

      // Group D — Accessibility: upgrade nextVitals 'warn' → 'error' + new rules
      'jsx-a11y/alt-text': 'error',
      'jsx-a11y/aria-props': 'error',
      'jsx-a11y/aria-proptypes': 'error',
      'jsx-a11y/aria-unsupported-elements': 'error',
      'jsx-a11y/role-has-required-aria-props': 'error',
      'jsx-a11y/role-supports-aria-props': 'error',
      'jsx-a11y/anchor-has-content': 'error',
      'jsx-a11y/anchor-is-valid': 'error',
      'jsx-a11y/aria-role': 'error',
      'jsx-a11y/click-events-have-key-events': 'error',
      'jsx-a11y/heading-has-content': 'error',
      'jsx-a11y/iframe-has-title': 'error',
      'jsx-a11y/img-redundant-alt': 'error',
      'jsx-a11y/interactive-supports-focus': 'error',
      'jsx-a11y/label-has-associated-control': 'error',
      'jsx-a11y/mouse-events-have-key-events': 'error',
      'jsx-a11y/no-access-key': 'error',
      'jsx-a11y/no-noninteractive-element-to-interactive-role': 'error',
      'jsx-a11y/no-redundant-roles': 'error',
      'jsx-a11y/no-static-element-interactions': 'error',
      'jsx-a11y/tabindex-no-positive': 'error',

      // Cross-route-group isolation: (shop) cannot import from (auth) and vice versa, except the (auth)/_lib/guard session
      // and the account profile request functions (ADR 0005).
      // New route groups are auto-detected via the capture pattern — no config update needed.
      'boundaries/dependencies': [
        'error',
        {
          default: 'disallow',
          policies: [
            { from: { element: { type: 'shared' } }, allow: { to: { element: { type: 'shared' } } } },
            {
              // The shop header in src/shared (ADR 0003, known exception).
              from: { file: { categories: 'shop-chrome' } },
              allow: {
                to: [
                  { element: { type: 'shared' } },
                  { file: { categories: 'shop-chrome' } },
                  { element: { type: 'core-guard' } },
                  { file: { categories: 'cross-group-api' } },
                  { element: { type: 'app-feature', captured: { group: '(shop)' } } },
                ],
              },
            },
            {
              from: { element: { type: 'core-guard' } },
              allow: { to: [{ element: { type: 'shared' } }, { element: { type: 'app-feature', captured: { group: '(auth)' } } }] },
            },
            {
              from: { element: { type: 'app-feature' } },
              allow: {
                to: [
                  { element: { type: 'shared' } },
                  { file: { categories: 'shop-chrome' } },
                  { element: { type: 'core-guard' } },
                  { file: { categories: 'cross-group-api' } },
                  { element: { type: 'app-feature', captured: { group: '{{from.captured.group}}' } } },
                ],
              },
            },
          ],
        },
      ],

      'no-var': 'error',
      'prefer-const': 'error',
      'no-console': ['error', { allow: ['warn', 'error'] }],
      'no-debugger': 'error',
      'no-alert': 'error',
      'prefer-arrow-callback': 'error',

      'comma-dangle': 'off',
      semi: 'off',
      quotes: 'off',
      'object-curly-spacing': 'off',
      'array-bracket-spacing': 'off',
      'computed-property-spacing': 'off',
      'key-spacing': 'off',
    },
    settings: {
      react: { version: 'detect' },
      // import-x only follows imports into files whose extension it knows (default: .js/.mjs/.cjs); without this,
      // import-x/no-cycle never enters a .ts/.tsx file and silently reports nothing.
      'import-x/extensions': ['.ts', '.tsx', '.mts', '.cts', '.js', '.jsx', '.mjs', '.cjs'],
      'import-x/external-module-folders': ['node_modules', 'node_modules/@types'],
      'import-x/resolver-next': [createTypeScriptImportResolver({ alwaysTryTypes: true, project: './tsconfig.json' })],
      tailwindcss: {
        // eslint-plugin-tailwindcss v4 stable: cssConfigPath thay `config`; `cn`/`clsx`/`cva` đã nằm trong defaults của `functions`
        cssConfigPath: tailwindEntryCss,
      },
    },
  },

  // MSW is a development/test tool: production code must not reach it (ticket 55). It lives in src/testing/msw
  // (ADR 0004); production code may import only the two adapters there, which `import()` the workers behind a
  // literal env check. The handlers, fixtures and workers stay out of reach.
  // The axios transport in src/shared/api/legacy/ is deleted by tickets 50–53: only the files that use it today
  // (LEGACY_TRANSPORT_CONSUMERS) may import it, and each ticket removes its files from that list.
  // This block repeats the base `paths`, because a later `no-restricted-imports` replaces the earlier one.
  {
    files: ['src/**/*.{ts,tsx}'],
    ignores: ['src/testing/**', '**/*.test.{ts,tsx}'],
    rules: {
      'no-restricted-imports': ['error', { paths: PRODUCTION_RESTRICTED_PATHS, patterns: [MSW_PATTERN, LEGACY_TRANSPORT_PATTERN] }],
    },
  },
  {
    files: LEGACY_TRANSPORT_CONSUMERS,
    ignores: ['**/*.test.{ts,tsx}'],
    rules: {
      'no-restricted-imports': ['error', { paths: PRODUCTION_RESTRICTED_PATHS, patterns: [MSW_PATTERN] }],
    },
  },

  // The shop header in src/shared may import the (shop) routes and the (auth) guard (ADR 0003, known exception).
  {
    files: SHOP_CHROME_FILES,
    rules: {
      'import-x/no-restricted-paths': ['error', { zones: shopChromeRestrictedPathZones }],
    },
  },

  // Transitional storefront mocks remain until each purchasing flow has a real API cutover.
  // Preserve the existing fixture truthiness policy; do not infer removal from generated types.
  {
    files: ['src/testing/msw/mocks/**/*.ts'],
    rules: {
      'import-x/no-cycle': 'off',
      'import-x/no-relative-parent-imports': 'off',
      '@typescript-eslint/strict-boolean-expressions': 'off',
    },
  },

  {
    files: ['**/*.{test,spec}.{ts,tsx,js,jsx}', 'src/testing/**'],
    plugins: { vitest },
    languageOptions: {
      ...disableTypeChecked.languageOptions,
      parser: tseslint.parser,
      parserOptions: {
        ...disableTypeChecked.languageOptions.parserOptions,
        ecmaVersion: 'latest',
        sourceType: 'module',
        ecmaFeatures: { jsx: true },
      },
      globals: vitest.environments.env.globals,
    },
    rules: {
      ...vitest.configs.recommended.rules,
      ...disableTypeChecked.rules,

      'no-undef': 'off',
      'no-console': 'off',
      '@next/next/no-img-element': 'off',
      // Not type-aware — must be explicitly turned off for tests
      '@typescript-eslint/no-explicit-any': 'off',
      '@typescript-eslint/no-non-null-assertion': 'off',
      '@typescript-eslint/consistent-type-imports': 'off',
      '@typescript-eslint/no-require-imports': 'off',
      'unused-imports/no-unused-imports': 'off',
      'unused-imports/no-unused-vars': 'off',
      'no-restricted-imports': 'off',
      'simple-import-sort/imports': 'off',
      'import/no-anonymous-default-export': 'off',
      'import-x/no-restricted-paths': 'off',
      'react/no-unstable-nested-components': 'off',
      'react/no-array-index-key': 'off',
      'react/destructuring-assignment': 'off',
      'react/button-has-type': 'off',
      'react-hooks/exhaustive-deps': 'off',
      '@typescript-eslint/naming-convention': 'off',
      'sonarjs/cognitive-complexity': 'off',
      'sonarjs/no-identical-functions': 'off',
      'sonarjs/no-dead-store': 'off',
      'jsx-a11y/click-events-have-key-events': 'off',
      'jsx-a11y/no-static-element-interactions': 'off',
    },
  },

  {
    files: [
      'next.config.*',
      'jest.config.*',
      'postcss.config.*',
      'eslint.config.*',
      'tailwind.config.*',
      '.prettierrc.*',
      'vitest.config.*',
      'playwright.config.*',
      'lint-staged.config.*',
    ],
    languageOptions: {
      ...disableTypeChecked.languageOptions,
      parser: tseslint.parser,
      parserOptions: {
        ...disableTypeChecked.languageOptions.parserOptions,
      },
    },
    rules: {
      ...disableTypeChecked.rules,
      'no-undef': 'off',
      'no-console': 'off',
      // Not type-aware — must be explicitly turned off for config files
      '@typescript-eslint/consistent-type-imports': 'off',
      '@typescript-eslint/no-explicit-any': 'off',
      '@typescript-eslint/no-require-imports': 'off',
      'unused-imports/no-unused-imports': 'off',
      'unused-imports/no-unused-vars': 'off',
      'no-restricted-imports': 'off',
      'import/no-anonymous-default-export': 'off',
      'import-x/no-cycle': 'off',
    },
  },

  prettier,
);

export default eslintConfig;
