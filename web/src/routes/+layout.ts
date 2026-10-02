// Static SPA: built to web/build/ and served by the Rust server (src/api).
// All data comes from the query API at runtime, so no SSR or prerendering.
export const ssr = false;
export const prerender = false;
