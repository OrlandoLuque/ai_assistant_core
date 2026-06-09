# Open Source Strategy

Public-facing document. Inspired by Sentry's "Open Source Strategy" page, MariaDB's trademark policy, and the Mozilla Manifesto. Linked from the README so users and downstream consumers know what to expect.

## TL;DR

- **`ai_assistant_core` will always be open source** under MIT OR Apache-2.0.
- **No retroactive relicensing**, ever.
- **Premium platform** (`ai_assistant`) is under PolyForm Noncommercial — explicitly out of scope of this commitment.
- **Forks are welcome**; using the registered name for a fork is not (once trademark is registered).
- **Funded by NGI Zero Commons Fund** (target — phases F1–F3 of the mesh roadmap). The grant contractually reinforces the openness commitment.

## Why we publish open source

`ai_assistant_core` exists to reach as many users, integrators, and downstream developers as possible. Permissive licensing is the only model consistent with that goal in 2026: any other licensing creates procurement friction, distro exclusion, and contributor reluctance that compounds quickly.

The core is genuinely useful standalone. It is not a teaser for a paid product. Anyone who only ever uses the core, never the premium platform, gets a fully-functional federated mesh of LLM providers.

## Our open-core boundary

This project follows an open-core model:

- **`ai_assistant_core`** (this repo, MIT/Apache) — the federated mesh, the OpenAI-compatible gateway, all protocol-level work, all basic security.
- **`ai_assistant`** (separate repo, PolyForm Noncommercial) — managed platform features, advanced application logic (distributed RAG, multi-agent orchestration, autonomous agents), enterprise connectors, compliance packs.

The line between the two is governed by `docs/CORE_VS_PREMIUM.md`, which is a public document with explicit rules. We will not move features from open to premium; we may move them the other way.

This split is honest from day one. Both READMEs say in their first paragraph which side of the line they are on.

## Anti-fork strategy

Permissive licensing means the code can be forked at any time, including by hyperscalers (the AWS-Elastic, AWS-Redis, AWS-MongoDB story). We accept this as the price of the model. Our defenses are not in the license:

1. **Trademark (planned).** Once a distinctive name is chosen for the premium platform, we will register it at EUIPO. The trademark policy will be similar to MariaDB's: anyone may fork the code; nobody may use our registered name or logo for their fork.
2. **Protocol governance.** The mesh protocol is documented in `docs/MESH_PROTOCOL.md` (to be written in F1) with a version number. The canonical evolution path is maintained by this project. Forks may diverge but they leave the canonical federation.
3. **Network effects.** Federated mesh is by nature a network. The larger the canonical mesh, the harder it is for a fork to bootstrap a competing federation. Our long-term defense is community size, not legal lockdown.
4. **Bootstrap directory.** The list of canonical seed nodes for the public mesh is maintained by this project. Anyone may run their own seeds; the publicly-recommended set is ours.
5. **Identity issuance for public mesh.** In `open` mode (only, not in `private` or `hybrid`), joining the canonical public federation requires an identity vouched by an existing trusted node. Forks must bootstrap their own web of trust.
6. **Speed of iteration.** A focused maintainer ships faster than a forking committee. We will prioritise integration responsiveness with major LLM ecosystem changes.
7. **Premium captures operations, not features.** Hyperscalers can offer the core as a managed service. They cannot package and resell our PolyForm-licensed platform. Operations on top of an open protocol are the moat.

## License stability commitment

We will not relicense existing code in `ai_assistant_core` under any non-OSI-approved license. We will not move from MIT/Apache to SSPL, BUSL, FSL, AGPL, PolyForm, or similar.

Concretely:

- The `Cargo.toml` license field for `ai_assistant_core` will remain `MIT OR Apache-2.0`.
- New features added to the core will be added under the same dual license.
- Code accepted from external contributors via DCO is and remains MIT/Apache.
- The NGI Zero Commons Fund grant (target) contractually reinforces this commitment for the funded phases. We accept the contractual binding deliberately as a public signal.

If we ever launch a managed cloud version of the core, the managed *service* will be priced; the core *code* will stay permissive and self-hostable forever.

## Relationship with NGI Zero

The mesh roadmap (`docs/MESH_DESIGN.md`) phases F1–F3 are designed as a fundable NGI Zero Commons Fund project:

- **NGI funds** the federated mesh infrastructure (protocol, security, discovery) in the open core.
- **NGI does not fund** the premium platform (`ai_assistant`); that remains independent self-funded work.
- The grant's Memorandum of Grant Agreement will contractually require open-source delivery of funded work — which matches our commitment above.
- The funded work will be delivered as releases of `ai_assistant_core` published on crates.io and GitHub.

NGI Zero alignment is also why the core stays OSI-approved: NLnet evaluates grants against the Open Source Definition, and SSPL/BUSL would disqualify us. We chose MIT/Apache from day one to keep this path open.

## How forks should behave

If someone wants to fork `ai_assistant_core`:

- ✅ Do it. The license allows it.
- ✅ Sell it, embed it, host it, fork it again. The license allows all of that.
- ✅ Stay in our federation as long as you implement the protocol correctly.
- ❌ Do not call your fork `ai_assistant_core`, `ai_assistant`, or any name confusingly similar, once the marks are registered.
- ❌ Do not claim affiliation, certification, or endorsement that doesn't exist.
- ❌ Do not redistribute the premium platform (`ai_assistant`); its PolyForm license forbids commercial redistribution.

If your fork is meaningfully different, give it a clear new name and a clear "based on ai_assistant_core" attribution. We will link to good forks.

## Governance and contributions

- Contributions to `ai_assistant_core` require DCO sign-off (`Signed-off-by:` line). Minimal friction, sufficient legal trail.
- Contributions to `ai_assistant` require CLA (already in place since 2026-04-11). Necessary for the commercial-license negotiation path.
- The maintainer is currently a sole developer; governance is informal. If the community grows, governance will move to a documented model (BDFL → meritocratic committee → foundation) — but always with the openness commitments above preserved.

## What we will publish over time

To make this strategy verifiable rather than rhetorical, we will publish:

- This document, updated when material decisions change (with diff history).
- `docs/CORE_VS_PREMIUM.md` — feature placement rules, updated when grey-area decisions accumulate.
- `docs/LICENSING.md` — operational license details.
- `docs/MESH_PROTOCOL.md` — protocol spec (to be written in F1).
- `docs/PORTED_MODULES.md` — audit trail of any code ported from `ai_assistant` (to be written on first port).
- Release notes for every version, with explicit "what's new in the open core" sections.
- Quarterly review of NGI milestone status once a grant is active.

## Contact

License questions, trademark concerns, commercial licensing of `ai_assistant`: orlando.luque@gmail.com.
