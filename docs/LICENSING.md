# Licensing

## Current licenses

| Project | License | Why |
|---|---|---|
| `ai_assistant_core` (this repo) | **MIT OR Apache-2.0** (dual) | Standard Rust ecosystem pattern. MIT = maximum permissiveness. Apache-2.0 = explicit patent grant. User chooses which to follow. OSI-approved, NGI-eligible, packageable by Debian/Fedora, accepted by enterprise procurement. |
| `ai_assistant` (sibling, premium platform) | **PolyForm Noncommercial 1.0.0** | Decided 2026-02-22. Permits personal, academic, research use. Forbids commercial use without negotiated license. Text is professionally drafted (PolyForm Project) — no homemade "noncommercial" wording. |

Both decisions are confirmed in `Cargo.toml` (this repo: `license = "MIT OR Apache-2.0"`) and `LICENSE` (sibling: PolyForm Noncommercial 1.0.0 text).

## Stability commitment (public-facing)

`ai_assistant_core` is and will remain dual-licensed under **MIT OR Apache-2.0**. We will not relicense existing code in this repository under more restrictive terms (SSPL, BUSL, FSL, AGPL, PolyForm, or any other non-OSI-approved license).

New features added to the core may be subject to the same dual license; they will never be added under terms that would force existing users to migrate. Code already published under MIT/Apache stays under MIT/Apache forever.

This commitment is reinforced by the NGI Zero grant covering mesh phases F1–F3 (see `OPEN_SOURCE_STRATEGY.md` §NGI).

## Why not SSPL / BUSL / FSL / AGPL for the core

- **SSPL** (MongoDB) and **BUSL** (HashiCorp, CockroachDB, SurrealDB) are not OSI-approved. Many enterprises forbid them. Debian/Fedora won't package them. EU public procurement rules often require OSI-approved. Using them in the core would lock us out of those contexts.
- **AGPL** is OSI-approved but widely banned at the enterprise level (Google, many Fortune 500). Reduces adoption sharply.
- **FSL** (Sentry) is BUSL-like with auto-conversion to permissive after 2 years — interesting but still non-OSI during the restricted window.
- **PolyForm Noncommercial** (used by sibling) is also non-OSI; appropriate for the **premium platform** that we *want* to be paid for, never for the core that we want adopted everywhere.

The core's job is reach. Permissive dual MIT/Apache is the only choice consistent with that job and with the NGI Zero grant.

## Contribution agreement

| Repo | Mechanism | Why |
|---|---|---|
| `ai_assistant_core` | **DCO (Developer Certificate of Origin)** — `Signed-off-by:` in every commit | Minimal friction. Sufficient for permissive license maintenance. Linux kernel pattern. Allows future re-licensing flexibility *within OSI-approved licenses* (e.g., adding Apache-2.0 -only mode). |
| `ai_assistant` | **CLA** (already in place since 2026-04-11) | Necessary for PolyForm — preserves the right to negotiate commercial licenses with third parties. |

**Action item before accepting external PRs in `ai_assistant_core`:** add `CONTRIBUTING.md` with DCO requirement and a check (GitHub Action that rejects commits without `Signed-off-by:`).

## Trademark

`ai_assistant` and `ai_assistant_core` are currently **descriptive names**. They are weakly registrable as trademarks (likely rejected by EUIPO/USPTO for lack of distinctiveness). This is a real defense gap against hyperscaler forks.

**Recommendation:** consider renaming the premium platform `ai_assistant` to a distinctive mark (still TBD — see `OPEN_SOURCE_STRATEGY.md` §Brand). The core's name (`ai_assistant_core`) is fine as a descriptive crate name following the Rust ecosystem convention (`tokio-postgres`, `serde_json`, etc.) — it doesn't need to be a trademark.

Once a distinctive name is chosen for the platform, register it at EUIPO (~850€, one class) and publish a trademark policy similar to MariaDB's or Mozilla's: anyone may fork the code; nobody may use the registered name for their fork.

## File license headers

Every source file in this repo should carry an SPDX header to make ports and audits unambiguous:

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
```

Required for any file ported from `ai_assistant` to make explicit that, although the sibling repo is under PolyForm, the specific port is being **dual-licensed by the author** under MIT/Apache for inclusion here. This is legitimate because the author is the sole copyright holder of `ai_assistant` (verified: no external contributors as of CLA introduction date).

If `ai_assistant` ever accepts external contributions in the future, those contributions cannot be ported here without the contributor's explicit consent under the dual license. The CLA in `ai_assistant` is what makes future ports possible at all.

## Audit trail for ports from `ai_assistant`

When porting any module from `ai_assistant` to `ai_assistant_core`:

1. Verify with `git log --all <file>` that the file has no external contributors. If any, stop or get consent.
2. Add SPDX header `// SPDX-License-Identifier: MIT OR Apache-2.0` to the ported file.
3. Add an entry to `docs/PORTED_MODULES.md` (create on first port) recording: source path, source commit SHA, destination path, date, scope of changes. NGI reviewers and downstream consumers should be able to trace every line.
4. Do **not** port files that contain unreviewed third-party contributions.

## Mixed-license dependencies

All third-party dependencies of `ai_assistant_core` must be MIT, Apache-2.0, BSD, ISC, MPL-2.0, or compatible. **No GPL, AGPL, SSPL, BUSL, FSL, or PolyForm dependencies.**

Enforced automatically:
- `deny.toml` at the repo root encodes the allowlist and the source-control rules.
- `.github/workflows/deny.yml` runs `cargo deny check --all-features` on every push, every PR to `master`, and weekly (catches new advisories landing in the RUSTSEC database).
- Locally, run `cargo deny check` before commit. First-time install: `cargo install --locked cargo-deny`.

A PR that introduces a forbidden license, a vulnerable advisory, a wildcard version, or a non-`crates.io` dep is rejected at CI.

## Summary

- Core: dual MIT/Apache, stable forever, DCO for contributors.
- Sibling: PolyForm Noncommercial, CLA already in place.
- Both files SPDX-tagged.
- No license bait-and-switch ever. Trust through public commitment.
