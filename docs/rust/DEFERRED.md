# Deferred (plan only — do not implement in this cutover)

## Agnes AI — Log Incident assist

- Reintroduce AI assist on **Log Incident** using **Agnes AI**.
- Current Rust UI ships a **manual form only**.
- When implementing: add a `platform`-safe client, feature-flag the assist UI, keep offline outbox compatible.

## Desktop bundles

- Enable Dioxus **desktop** targets for `admin_dx` and `field_dx` from the same crates.
- No separate UI rewrite — add desktop `platform` impls + `dx bundle`.

## Production cutover checklist

1. Staging Pages deploy from `dx build --platform web`
2. Tester mobile builds
3. Open PR `rust` → `master` (or current production branch)
4. After explicit approval: merge, point Pages projects at Dioxus output, retire Expo/React apps
