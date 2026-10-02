---
paths:
  - "web/**"
---

# Frontend (web/)

SvelteKit 3 + Svelte 5 + TypeScript + Tailwind CSS v4 + Flowbite Svelte.
Built as a static SPA into `web/build/`, served by the Rust server.

## Commands (run from `web/`)
- `pnpm dev` – dev server; `/api` is proxied to `http://localhost:3000`
  (override with `API_PROXY_TARGET`)
- `pnpm check` – Svelte + TypeScript errors
- `pnpm lint` / `pnpm format` – ESLint + Prettier
- `pnpm check:design` – design-system violations (also runs via hook)
- `pnpm test` – Vitest
- `pnpm build` – production build
- `pnpm typegen` - Autogenerate types (This runs once before dev/build in api/bindings)
- Before finishing frontend work: `check`, `lint`, `check:design`, `test` all pass.

## Project conventions
- SvelteKit config is in `vite.config.ts` (there is no `svelte.config.js`).
- Import app code via `#lib/...` (not `$lib`). Folder imports don't resolve:
  import files directly, e.g. `#lib/components/ui/FormField.svelte`.
- Layout:
  - `src/routes/` – pages; keep them thin (load data, compose components)
  - `src/lib/components/ui/` – generic wrappers on top of Flowbite
  - `src/lib/features/<feature>/` – feature components and state (sessions, artifacts…)
  - `src/lib/api/` – `client.ts` (all API calls) and `types.ts` (API types), the types are not to be handwritten and generated with ts-rs

## Svelte 5
- Runes only: `$state`, `$derived`, `$effect`, `$props`, `$bindable`.
  No `export let`, `$:` statements, or `on:` directives; use `onclick` etc.
- Shared reactive state lives in `.svelte.ts` modules, not Svelte stores.
- Prefer `$derived` over `$effect`; use `$effect` only for side effects
  (subscriptions, timers, DOM) and return a cleanup.
- Pass content with snippets (`{#snippet}` / `{@render}`), not slots.

## Data
- The app is client-rendered (`ssr = false`). Load page data in `+page.ts`
  `load` functions, passing SvelteKit's `fetch` to the API client.
- All HTTP goes through `#lib/api/client.ts`. Never call `fetch('/api/...')`
  from components; add a typed function to the client instead.
- Types for API payloads come from `#lib/api/types.ts`, which will be generated
  from Rust. Don't define API payload types elsewhere.
- Every view that loads data handles loading, empty and error states.

## General
- TypeScript strict; no `any` without a comment explaining why.
- Ask before adding a dependency.
- UI and styling rules: see `.claude/rules/design-system.md`.
