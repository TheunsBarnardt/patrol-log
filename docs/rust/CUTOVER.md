# Cutover (do not merge without explicit approval)

Production branch (`master`) must stay on React/Expo until you approve.

## Ready on `rust`

- `admin_dx` + `field_dx` Dioxus apps (web; mobile-ready crate layout)
- Cloudflare Pages Functions proxies under each app’s `functions/api/`
- Version line starts at `1.0.0`

## Open PR (not merged)

Compare / open PR: https://github.com/TheunsBarnardt/patrol-log/compare/master...rust?expand=1

Branch `rust` is pushed with the Dioxus apps. **Do not merge** until you explicitly approve cutover.

## Steps when approved

1. Merge PR `rust` → `master` (or current production branch)
2. `dx build --platform web` for admin + field; deploy to Pages projects
3. Ship native builds when Android/iOS toolchains are configured (`dx serve --platform android`)
4. Remove `apps/admin`, `apps/mobile`, `packages/shared` React clients after smoke tests

Until then: keep deploying production from `master` only.
