# Multi-user readiness

This document captures the state of the app from the perspective of "could other people use this?" It is intentionally honest about gaps. Treat it as a living checklist: when something here gets fixed in code, prune it from the doc.

The audit was performed on 2026-06-14 against the post-stabilization state of the app.

---

## Verdict in one line

**Not yet — but the gap is smaller than it looks for one specific audience (a Spanish-speaking friend you install for personally) and much larger than it looks for the public.** The app is functionally complete for a single technical user; what's missing is the *connective tissue* between "runs on the dev's machine" and "a stranger downloads it, double-clicks, and it works."

---

## Top-tier blockers

Things a second user — even your closest, most patient friend — would hit within the first 60 seconds.

1. **Unsigned & un-notarized macOS build** — `src-tauri/tauri.conf.json` has no `signingIdentity`, no `hardenedRuntime`, no entitlements, no `updater` block. macOS Gatekeeper will refuse to open the `.dmg` for anyone other than you. Same story on Windows (no MSIX signing). Distribution problem, not a code problem — but it's the single hardest wall.
2. **100% Spanish UI, with rioplatense idioms baked into copy and the Claude prompt** — `src/app.html` hardcodes `lang="es"`. `src/lib/utils.ts:formatDate` is locked to `'es-AR'`. The Claude system prompt in `src-tauri/src/claude.rs` literally says *"habla en castellano rioplatense"*. There is **no i18n infrastructure**. A non-Spanish speaker is locked out; a Spanish speaker from outside Argentina works but feels they're in someone else's tool.
3. **Bring-your-own Claude API key, with onboarding and cost transparency only as of this iteration** — Settings now has a one-liner about console.anthropic.com, but the deeper picture (how the cost scales, monthly estimates, what data is sent) is still implicit.
4. **Port 3333 used to panic on conflict** — fixed in this iteration: server now tries 3333..3340 and degrades to "browser access disabled" if all are taken, instead of crashing the app.
5. **No first-run / onboarding** — fixed in this iteration: empty home + no key now shows a "primeros pasos" card.
6. **No health/legal text** — partly fixed in this iteration (LICENSE + disclaimer in About). Still missing a privacy policy if the audience grows.

---

## Medium friction

Won't block users, but signals "single-person project".

- **App identifier `com.matiasvaldez.health-tracker`** leaks the dev's name to the OS (Mac Activity Monitor, Windows Add/Remove Programs).
- **Claude model `claude-sonnet-4-20250514`** is a dated snapshot. When Anthropic retires it, tips break. Now surfaced in the About panel so it's visible when it bit-rots.
- **Raw upstream errors** used to leak through; now wrapped into friendly Spanish messages (401/429/5xx/timeout) — but other failure modes (no internet, DNS, etc.) still surface raw.
- **Rate-limit on tip generation** now in place (30s cooldown) — protects the user's wallet from accidental double-clicks.
- **kg-only, no imperial; mood scale 1–10** — the mood scale now has a "1: bajo / 10: óptimo" legend on the form, but the unit story (kg) is still single-locale.
- **Auto-updater not configured** — every patch is a manual download + reinstall.
- **No CI/CD** — builds are local `pnpm tauri build`.
- **Single-machine data model with no cross-device story** — `dirs::data_local_dir()` only; export exists, no import.
- **Multi-OS-user on one machine** — keyring entry uses the literal string `"claude_api_key"` as the keyring user. macOS keychain is per-OS-user so it's fine; Linux Secret Service and Windows Credential Manager are shared across OS accounts — a second OS user reads the first user's API key. Niche, but real.
- **No bug-report / support link** in the UI.
- **No observability** — no error reporting, no opt-in telemetry.

---

## Readiness by audience tier

The size of the gap depends entirely on **who you're trying to ship to**.

### Tier 1 — One or two Spanish-speaking friends you install for personally

**Gap: small.** You hand them the unsigned `.app` and walk them through "right-click → Open" to bypass Gatekeeper. Language is fine, brand doesn't matter, you watch them set up the API key in person.

After this iteration's Phase C, Tier 1 is essentially shippable.

### Tier 2 — A small group (10–50 Spanish-speaking users) via direct download

**Gap: real, mostly tooling.**
- **macOS code signing + notarization** (requires Apple Developer account, $99/year, signing certificate, notarytool flow).
- **Auto-updater** wired up — `tauri-plugin-updater` plus a release endpoint, signing keys, a place to host the JSON manifest (GitHub Releases works).
- **CI/CD** to build & notarize on tag.
- **Model fallback** for when `claude-sonnet-4-20250514` retires.
- A real **bug-report link** (GitHub Issues works fine for this scale).

**Effort: a real weekend or two, dominated by setting up the Apple Developer dance.**

### Tier 3 — Public release in English (or both)

**Gap: large, mostly product.** Tier 2 plus:
- **Full i18n.** Pick `svelte-i18n` or `typesafe-i18n`. Extract every string, set up `en` and `es` locales, language toggle in settings. **Also translate the Claude system prompt** — and make the prompt's output language follow the user's UI language.
- **Branding** — a real app name beyond "Health Tracker", a logo, a website, an app identifier that isn't your name.
- **API key story.** "Bring your own Claude key" is acceptable for technical users; for the general public it's a wall. Either: (a) build a thin server proxy where you pay for API calls and charge users a subscription, or (b) make the key flow much more guided.
- **Privacy policy + Terms.** Not optional for a health app distributed publicly.
- **Imperial unit toggle** (kg ↔ lb), 12h time option, date-format awareness.
- **Cloud sync** — the moment you have public users, they want their data on their phone.
- **A mobile companion** — Tauri can build iOS/Android, but the layout/nav/inputs would need rework.
- **Telemetry / error reporting** with opt-in consent.
- **Support channel** that isn't your personal email.

**Effort: a few months of focused work, and probably a real decision about the business model.**

---

## Recommendation

Pick the audience *first*. The answer to "what's lacking" is wildly different at each tier, and a lot of Tier-2/Tier-3 work is wasted if you only ever want Tier 1.

If the goal is **"share with 2–3 Spanish-speaking friends"** — you're essentially there as of this iteration. Hand them the `.app`, walk them through right-click → Open.

If the goal is **"a real product some day"** — the order of attack is:
1. Sign + notarize on macOS, set up an updater + GitHub Actions release pipeline. (~weekend)
2. Decide between i18n-for-public-release vs. proxy-the-API-yourself, and commit to a tier.
3. Privacy policy + branding + landing page.

If the goal is **just to know "could a stranger use it today"** — the honest answer is no, primarily because of language and the un-signed installer.
