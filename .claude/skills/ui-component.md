---
name: ui-component
description: Use when adding, changing, or reviewing a reusable UI component or page layout in the web/ SvelteKit + Flowbite app, so it follows the design system.
---

# Adding or changing UI in web/

1. **Read the rules.** If not already loaded this session, read
   `web/docs/design-system.md` (component table, color and spacing sections).
2. **Search before building.**
   - Does Flowbite Svelte have it? Check the component table in the guide, or
     `web/node_modules/flowbite-svelte/dist/` for the component folder.
   - Is there already a wrapper in `web/src/lib/components/ui/`?
   - If either exists, use it. Stop unless it's genuinely insufficient.
3. **Is a wrapper justified?** Only if the same Flowbite combination appears in
   3+ places, or it composes several Flowbite pieces into one unit (like
   `FormField`). Feature-specific components go in
   `web/src/lib/features/<feature>/` instead.
4. **Write the wrapper** as `web/src/lib/components/ui/PascalName.svelte`:
   - Svelte 5 runes; an explicit `Props` interface (no `...rest` passthrough).
   - Variants map to Flowbite `color`/`size` props, not custom classes.
   - Tokens only; add `dark:` pairs for any surface/text classes.
   - Accessible: labels, `aria-label` on icon-only controls, focus rings kept.
   - Use `FormField.svelte` as the reference example.
5. **Add it to the showcase** at `web/src/routes/design/+page.svelte`, showing
   each variant and state.
6. **Verify** from `web/`: `npm run check`, `npm run lint`,
   `npm run check:design`. If you can run the dev server, look at `/design`
   in light and dark mode.
7. **Report** what was reused vs. created, and why a new wrapper was needed.