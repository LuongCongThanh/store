---
name: storefront-delivery-update
description: Update the storefront-delivery-ticket skill — adopt a newer delivering-tickets release, fold a periodic retro into it, or change one of its rules — and leave the change verified on a branch from dev.
disable-model-invocation: true
argument-hint: '<release tag> | retro | <rule to change>'
---

# storefront-delivery-update

Maintains the **overlay** `storefront-delivery-ticket` (canonical folder `.agents/skills/storefront-delivery-ticket/`) and, on a release, its vendored **base** `.agents/skills/delivering-tickets/`. The base owns the flow, the overlay owns storefront rules, and the overlay's _Retro_ section sorts where a lesson belongs (base ADR 0006).

## Branches

- **Release**: the argument is a tag, or a newer base exists.
- **Retro**: the argument is `retro`, or `.delivery/retro-queue.md` reached config `retro.every`.
- **Rule**: the user states one rule to add, sharpen or drop.

Release and retro combine in one run (PR #269 did both): release first, so each lesson is sorted against the new base.

## Steps

### 1. Start

Read `git status --short` and the current branch; every dirty file is the user's. From an up-to-date `dev`, create `chore/<slug>` naming the work (`chore/delivering-tickets-0.6.1-retro-1`). Read the overlay's `SKILL.md`, `CHANGELOG.md` and `references/project-integration.md`, then `writing-for-agents`: every skill and instruction edit in this run goes through it.

Done when: on the new branch, with the overlay's current version and the lock's `ref` for `delivering-tickets` known.

### 2. Release

Follow the overlay's [Update](../storefront-delivery-ticket/references/project-integration.md#update) steps 1–4. Hash with [`scripts/lock-hash.mjs`](scripts/lock-hash.mjs) (lock v2): run `node <this skill>/scripts/lock-hash.mjs --check skills-lock.json` before replacing the folder, where every entry must print `OK`, then `node <this skill>/scripts/lock-hash.mjs .agents/skills/delivering-tickets` after. The vendored folder is the tag's tree: never format, edit or review it; its hash is its review.

Done when: `diff -r` against a fresh `git archive <tag>` extract is empty, the lock carries the tag's `commit`, `ref` and the new hash, and every upstream `CHANGELOG.md` entry between the two versions has a verdict: overlay untouched, or the overlay lines it duplicates or contradicts are rewritten.

### 3. Retro

Run the base's `reference/retro.md` steps 1–7, with these storefront specifics:

- **Sources.** Queue notes, the ticket retros they point at under `docs/supporting/delivery/retro/tickets/`, and the _Rejected_ tables of earlier reports in `docs/supporting/delivery/retro/`. A run below `retro.every` happens only on the user's request, and the report says so.
- **A rule written but still broken** on two tickets is an _Automated check_, never a sharper sentence: retro 1 replaced the "build with CI env" rule with `pnpm build:ci`.
- **Homes.** Project fix (script, test, config) → gotcha in `docs/supporting/delivery/gotchas/<topic>.md` → overlay rule → `LuongCongThanh/delivery-ticket` only for a flaw any project would hit. Filing upstream is outward-facing: draft it and ask first.
- **Proposal gate.** One `AskUserQuestion`, multi-select, ordered by cost to the tickets; write only the picked items.
- **Report.** `docs/supporting/delivery/retro/<yyyy-mm-dd>-retro-<n>.md` in Vietnamese from the base's `templates/retro.md`, its _Skill version_ row giving both skills' from → to, plus one line in that folder's `INDEX.md`. Empty the queue and keep the file.

Done when: the base retro's _Done when_ holds.

### 4. Overlay

Edit only the canonical folder.

- **Version.** Bump `version` in the frontmatter: patch for wording, minor for a new or changed rule or a new base release. Add the matching `CHANGELOG.md` entry on top: `## <version>`, `### Changed: <headline>`, one bullet per change naming its phase in italics.
- **Commands** written into the skill or docs run as the repo runs them: `pnpm exec tsx …`, never a bare `tsx`; an argument holding `$` goes in single quotes, since a POSIX shell expands `$` inside double quotes. Both slipped into #269 and were caught only by its review.
- **Base release** also updates the version line of `docs/supporting/delivery/onboarding.md`.
- **Mirrors.** Copy the whole folder over `.claude/skills/storefront-delivery-ticket/` and `.github/skills/storefront-delivery-ticket/` as real folders.

Done when: frontmatter `version` equals the top `CHANGELOG.md` entry, and `diff -r` from the canonical folder to each mirror prints nothing.

### 5. Verify

Run `dt onboard --verify` with a `dt` whose `--version` matches the lock's `ref` and `DT_SKILL_ROOT` at the vendored folder, then `pnpm format:check`, `pnpm docs:check`, `pnpm lint:tooling` and `pnpm test:tooling`. A new script adds `pnpm typecheck` and its focused test; a change to the build gate or env adds `pnpm build:ci`. Then review the diff outside the vendored folder and fix what it finds.

Done when: every command is green, or its failure is reported with output; the existing warning in `commitlint.config.mjs` is known.

### 6. Ship

Only on the user's request: commit `chore(agents): <summary>` per `.claude/rules/process/git-workflow.md`, and open a PR into `dev` from `.github/pull_request_template.md` via `--body-file`. `scripts/git-policy.mjs` reads an agent config folder path as a tool name: in the message, title and body, name such files by role (_the overlay_, _the vendored base_). Merge waits for green CI and the user's word.

## Report

Branch and the paths changed; versions from → to for both skills; each retro item with its verdict and home; every command with its result; the next action.
