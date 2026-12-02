# Patrol Log — Rust/UI apps (`rust` branch)

Pure **Dioxus + Rust/UI** frontends (no React). Work happens only on git branch `rust`.

## Layout

- `apps/admin_dx` — admin (web + mobile targets)
- `apps/field_dx` — field/client (web + mobile targets)
- `crates/shared` — types + `ApiClient`
- `crates/platform` — storage, HTTP, dial (no GPS)
- `crates/ui_kit` — vendored Rust/UI-style components

Version starts at **1.0.0**. Before each commit on `rust`:

```bash
node scripts/bump-rust-version.mjs
```

## Dev (web)

```bash
# API
pnpm dev:api

# Admin web
cd apps/admin_dx && dx serve --platform web --port 8080

# Field web
cd apps/field_dx && dx serve --platform web --port 8082
```

## Out of scope (this cutover)

- GPS / live maps / hotspots / chat
- Agnes AI on Log Incident (see `DEFERRED.md`)
- Desktop bundles (see `DEFERRED.md`)
- Merging `rust` into `master` without an explicit PR approval
