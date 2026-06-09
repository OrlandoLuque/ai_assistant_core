# Core vs Premium — Feature Placement Rules

This document is the **canonical authority** for deciding whether a feature belongs in `ai_assistant_core` (MIT/Apache, open) or in `ai_assistant` (PolyForm Noncommercial, premium). It exists to prevent feature placement from becoming a per-PR political debate, and to avoid the "fake open source" trap that GitLab, Sentry, Auth0 and others fell into early.

If a contributor or future Claude session is unsure where something belongs, **default to core**. Premium scope must be earned by a clear case, not assumed.

## Guiding principles

1. **The core must be useful standalone.** Anyone using just `ai_assistant_core` should get a complete, production-grade LLM client and federated mesh — not a crippled demo.
2. **Basic security and identity are NEVER premium.** SSO, RBAC, audit logs, multi-user, TLS, authentication primitives stay in core. Charging for them is the canonical "open core fallacy".
3. **Premium = operations, scale, plug-and-play platform features.** Managed dashboards, multi-cluster admin, compliance reports, RAG distribuido, autonomous agents, vertical connectors — these add value that isn't "should have been free".
4. **Mesh transport is open. Mesh applications are premium.** The federation protocol, routing, identity, transport, and trust modes (private/hybrid/open) all live in core. RAG-over-mesh, multi-agent-over-mesh, distributed-knowledge orchestration live in the premium platform.
5. **Features never move from core to premium.** Once published in core under MIT/Apache, they stay there. This is non-negotiable (see `LICENSING.md` §Stability commitment).
6. **Features may move from premium to core** when it makes sense (e.g., generalised, demanded by the open community). One-way ratchet toward openness.

## Hard rules

### Always in core (`ai_assistant_core`, MIT/Apache)

- **All mesh functionality**: identity (Ed25519, NodeId), registry, discovery (bootstrap + DHT in F3), router, transport, gateway, the three trust modes (`private`/`hybrid`/`open`).
- **All OpenAI-compat surface**: `/v1/models`, `/v1/chat/completions` (streaming + non-streaming), `/v1/completions`, `/v1/embeddings` to the extent the mesh routes them.
- **Authentication primitives**: API keys, Ed25519 keypair management, bearer-token validation.
- **Basic authorization**: per-API-key allowlist of models; per-NodeId allowlist of peers; allowlist/role basic RBAC on endpoints.
- **TLS / rustls** for all peer-to-peer and client-facing traffic. Non-negotiable from F1.
- **Rate limiting** (RPM + token budget) at the gateway.
- **Replay protection** (nonce + timestamp window).
- **Audit log** to local file/stdout (structured JSON).
- **Health, metrics endpoints** (`/health`, `/metrics` Prometheus format).
- **Streaming end-to-end**: backpressure, cancellation, deadline propagation.
- **CLI binaries**: `ai_serve`, `ai_mesh` (or equivalent) with full mesh operations.
- **NAT traversal** (STUN/UPnP/NAT-PMP — already exists).
- **All provider integrations** (Ollama, LM Studio, any OpenAI-compatible).

### Always premium (`ai_assistant`, PolyForm Noncommercial)

- **Multi-cluster management UI** (web dashboard for managing many nodes/clusters).
- **Cross-cluster federation** with SLA, trust transitivity, paid relay infrastructure.
- **Aggregated observability** rollups across many nodes (the local `/metrics` is in core; the multi-node analytics view is premium).
- **Compliance packs**: SOC2 evidence collectors, GDPR data-residency reports, audit log archival with retention guarantees.
- **RAG distribuido** (Self-RAG, CRAG, Graph RAG, RAPTOR — currently in `ai_assistant`).
- **Multi-agent orchestration** (5 roles, shared memory, etc. — currently in `ai_assistant`).
- **Autonomous agent levels** (scheduler, browser automation via CDP — currently in `ai_assistant`).
- **Enterprise vertical connectors** (Slack, MS Teams, Drive, Salesforce, etc.).
- **Advanced security layer** above the basics: PII detection, constitutional guardrails, AES-256-GCM at-rest encryption of conversation history.
- **Managed cloud / SaaS** offering if ever launched.
- **Paid support, professional services, training, certification**.

### Grey area (decide explicitly, document the decision)

| Feature | Default placement | Reasoning |
|---|---|---|
| SAML/OIDC SSO | **Core** | Antipattern to charge for basic SSO (GitLab and Auth0 learned this). OIDC has solid permissive crates. SAML is heavier — could be premium only if the implementation cost is large. |
| LDAP/AD | **Core** | Same argument. |
| Persistent searchable audit log | **Local in core; aggregated in premium** | Local: must work standalone. Multi-cluster: ops territory. |
| Backup/restore of config | **Core** | Basic operational requirement. |
| Web GUI for the mesh | **Premium** | UI ≠ library. Building/maintaining a UI is platform work. |
| Billing / metering per API key | **Premium** | Operational/business feature. Core can log usage; tallying for billing is platform. |
| Advanced routing policies (cost-aware, latency-aware) | **Core** | Mesh-protocol-level, NGI funds it. |
| RAG over the mesh | **Premium** | This is the application layer on top of the mesh. |
| Reputation / trust scoring of peers | **Core (basic) + premium (advanced)** | Basic per-node trust = core. Multi-cluster reputation system = premium. |

If a feature isn't listed, the decision protocol is:

1. Apply principle #2 (basic security/identity ⇒ core).
2. Apply principle #4 (mesh transport ⇒ core, application logic ⇒ premium).
3. If still unclear, default to **core** unless there's a written justification for premium.
4. Record the decision in this file (append to grey-area table) so the next contributor doesn't re-litigate.

## Reconciling with the legacy tier table in `ai_assistant/CLAUDE.md`

`ai_assistant/CLAUDE.md` (Feb 2026) records this tier strategy:

| Tier | Features (legacy doc) | Price |
|---|---|---|
| Gratuito | core, embeddings, streaming, tools, documents, rag | 0€ |
| Pro | multi-agent, security, analytics, eval, vision | Paid |
| Enterprise | distributed, p2p, autonomous, scheduler, browser | Custom |

That table was written before `ai_assistant_core` was split off and before the NGI Zero plan. Reconciliation:

- **"core, embeddings, streaming, tools, documents, rag"** — basic provider integration and streaming move to `ai_assistant_core`. "rag" as a *concept* (simple retrieval helpers) may live in core; **`rag distribuido` over mesh** stays premium.
- **"security" in Pro** — refers to *advanced* security (PII detection, constitutional guardrails, encryption at rest). Basic security (auth, TLS, RBAC) is **in core**, not Pro. This is critical and overrides the legacy doc.
- **"distributed" / "p2p" in Enterprise** — overlaps with mesh F3 (DHT, QUIC) which is funded by NGI and **lives in core**. The Enterprise tier of `ai_assistant` adds value *on top* of the open mesh: managed federation, cross-cluster trust, aggregated dashboards. The protocol stays open.
- **"autonomous", "scheduler", "browser"** in Enterprise — application-layer, premium, stays as-is.

The legacy tier strategy is therefore **partially superseded**. When the user updates `ai_assistant/CLAUDE.md` he should either point at this document or reflect the reconciled split.

## "Fake open source" anti-patterns we will avoid

Patterns confirmed harmful by GitLab, Sentry, Auth0, Elastic, others:

- ❌ Putting SSO / RBAC / audit logs behind premium ("the open-core fallacy", see https://meri.medium.com/sso-tax-eli5).
- ❌ "Free" version that crashes/nags toward upgrade.
- ❌ Telemetry without opt-in.
- ❌ Bait-and-switch relicensing of features people relied on.
- ❌ Hidden eval-or-pay limits in the free version (no time bombs, no node-count caps).
- ❌ Marketing the OSS as "the way to evaluate" the premium — implies the OSS is a demo, not a product.

## Review trigger

This document must be reviewed:

- Whenever a new module is added to the core.
- Whenever a feature in `ai_assistant` is being considered for inclusion in the core.
- Before each NGI Zero milestone submission (to confirm what we promised stays in core).
- During every major release of either project.
