// Starling's mod builds, as Cloudflare runs them (wrangler.toml `main`): the Worker and the
// Durable Object that keeps its records (worker.js `Ledger`), and nothing else worker.js exports
// for its tests, which Cloudflare's runtime would take for handlers of its own.
export { default, Ledger } from "./worker.js";
