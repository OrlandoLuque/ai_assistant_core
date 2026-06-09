# ai_assistant_core — Diseño y roadmap: Malla descentralizada de modelos (AI Mesh)

**Autor:** Orlando José Luque Moraira (Lander)
**Fecha:** 8 de junio de 2026 (revisado 9 de junio de 2026 tras gap analysis)
**Estado:** propuesta de diseño — para implementar incrementalmente
**Licencia objetivo del trabajo nuevo:** MIT OR Apache-2.0 (como el resto del core)

> **Nota de revisión (2026-06-09):** este documento incorpora 10 correcciones derivadas del gap analysis. Las más estructurales: TLS desde F1 (no F3), `MeshNode` como trait inyectable (no struct-dios), budgets en tokens (no RPM), versionado de protocolo desde día 1, replay protection en F2, y propagación de cancelación/deadline a través de saltos. Marcadas en el texto con **[gap]**.

---

## Cómo usar este documento con Claude Code

Este doc está escrito para implementarse **por fases**. Para cada fase hay: objetivo, módulos a tocar, qué construir y **criterios de aceptación** (la definición de "terminado").

Sugerencia de uso: pídele a Claude Code algo como *"Implementa la Fase 1 de docs/MESH_DESIGN.md. No avances a la Fase 2 hasta que pasen sus criterios de aceptación."* Trabaja una fase por rama/PR. No saltes la seguridad de la Fase 2 aunque sea tentador (ver §Seguridad).

> Regla heredada del proyecto: cero `.unwrap()` en producción, cero warnings, tests para todo. La capa de malla **no** debe romper el uso actual del core como simple cliente: todo va detrás del feature flag `mesh` y desactivado por defecto.

---

## 1. La idea en una frase

> **Cada nodo habla el protocolo de OpenAI hacia fuera (parece un proveedor de modelos normal), pero por detrás es la puerta de entrada a una malla P2P de nodos auto-alojados.** Si el nodo no tiene el modelo que le piden, lo enruta a un peer que sí lo tiene. El NAT traversal que ya existe permite que nodos domésticos participen.

Desde el cliente (Cursor, Open WebUI, LangChain, curl…) tu nodo **es** el proveedor: un endpoint OpenAI-compatible. En realidad, detrás hay una federación de máquinas que comparten sus modelos locales.

Esto es lo que diferencia al core de los demás crates del nicho (`llm`, `ollama-rs`, `llm-connector`, `open-agent-sdk`): ninguno federa nodos auto-alojados tras una fachada OpenAI con atravesado de NAT.

---

## 2. Conceptos y roles

Un **nodo** = una instancia de `ai_assistant_core`. Cada nodo combina, de forma configurable, estos roles:

- **Server local** (ya existe): sirve sus modelos locales (Ollama / LM Studio / OpenAI-compat) como API OpenAI-compatible.
- **Gateway de malla**: recibe peticiones de clientes; si puede servirlas en local lo hace, si no, las reenvía a un peer. Es la "fachada de proveedor".
- **Peer de malla**: anuncia qué modelos sirve y acepta (según política) peticiones reenviadas por otros nodos.
- **Bootstrap/directorio** (opcional): nodo conocido que ayuda a los demás a descubrirse.
- **Relay** (opcional): reenvía tráfico para nodos que no pueden conectarse directamente.

Todos los roles son opt-in vía configuración. Un nodo doméstico típico será "server local + gateway + peer". Un servidor de una empresa puede además ser "bootstrap + relay".

---

## 3. Modelo de confianza CONFIGURABLE (requisito central)

El alcance "¿cualquiera se une o no?" se resuelve con un campo `membership.mode` con tres valores:

| Modo | Quién entra | Para quién | Seguridad |
|------|-------------|-----------|-----------|
| `private` (por defecto) | Solo nodos con identidad en la allowlist o que conocen el secreto de clúster | Equipos/empresas que federan **sus propias** máquinas | Alta y simple. Recomendado para vender a organizaciones. |
| `hybrid` | Descubrimiento abierto, pero solo se enruta a/desde peers aprobados | Comunidades con núcleo de confianza | Media. Ves a todos, colaboras con los aprobados. |
| `open` | Cualquiera con una API key válida y respetando rate limits | Redes públicas comunitarias | Baja por defecto: exige rate limiting, capabilities y opt-in explícito a relay. |

Decisión de diseño: **`private` es el valor por defecto.** Un sistema que por defecto es un proxy abierto es un problema de seguridad esperando a ocurrir. El usuario elige abrirlo conscientemente.

---

## 4. Arquitectura de módulos (nuevos, bajo `src/mesh/`)

Todo detrás del feature `mesh`. No modifica el comportamiento actual sin el flag.

```
src/mesh/
  mod.rs          // re-exports, MeshConfig, PROTO_VERSION, trait MeshNode
  identity.rs     // trait Identity + impl por defecto: keypair Ed25519, NodeId firmado
  membership.rs   // trait Membership: modos de confianza, allowlist, handshake de unión
  registry.rs     // trait Registry: catálogo de modelos locales + vista de peers
  discovery.rs    // trait Discovery — F1: estática (bootstrap_peers); F3: DHT/gossip
  router.rs       // trait Router: dado (modelo, política) -> nodo destino (local primero)
  transport.rs    // trait Transport: conexión P2P (reusa nat.rs; HTTPS+rustls en F1, QUIC en F3)
  gateway.rs      // fachada OpenAI-compat: sirve-o-reenvía, passthrough de streaming
  security.rs     // API keys, token budget, allowlist de relay, replay protection
  envelope.rs     // sobre firmado: proto_version, nonce, ts, payload, sig (F1)
```

**[gap] `MeshNode` es un *trait* de orquestación, no un struct-dios.** Compone las piezas anteriores por inyección. Cada subtrait (`Identity`, `Registry`, `Router`, `Transport`, `Gateway`, `Membership`, `Discovery`) tiene impl por defecto y mock para tests. Mismo patrón que `Provider` en `src/providers/`. Esto permite `TestMesh::new(n)` sin tocar red real y sustituir piezas (p. ej., un `Router` con política experimental) sin reescribir el resto.

**[gap] `PROTO_VERSION: u16` desde el día 1.** Va en cada sobre firmado. Mismatch → rechazo temprano con error legible. Imposible de retrofitar limpio si se omite.

Reutiliza lo que ya existe:
- `nat.rs` (STUN/UPnP/NAT-PMP) → `transport.rs` para hacer alcanzables los nodos domésticos.
- `serve.rs` / `server.rs` (servidor OpenAI-compat actual) → base de `gateway.rs`.
- `provider.rs` / `detect_providers.rs` → poblar el `registry` con los modelos locales.
- Del repo hermano (`ai_assistant`, PolyForm Noncommercial) puede haber material reutilizable: `node_identity`, primitivas DHT, CRDTs. **[gap] Antes de portar cualquier archivo**, ejecutar la auditoría de `docs/LICENSING.md` § Audit trail: confirmar autor único (Orlando) en `git log --all <file>`, añadir cabecera SPDX `// SPDX-License-Identifier: MIT OR Apache-2.0`, registrar en `docs/PORTED_MODULES.md`. Si la historia tiene cualquier otro autor, **no se porta**.

---

## 5. Flujo de una petición (la fachada de proveedor)

```
Cliente (OpenAI SDK) ──POST /v1/chat/completions {model:"llama3.2"}──> Gateway local
   │
   ├─ ¿el modelo está en el registry LOCAL?
   │     SÍ  → sirve con el provider local (comportamiento actual) → stream al cliente
   │     NO  → router.pick_peer(model, policy)
   │              │
   │              ├─ ¿hay peer con ese modelo y permitido por membership?
   │              │     SÍ → transport.forward(peer, request)  → stream passthrough al cliente
   │              │     NO → 404/503 OpenAI-style error ("model not available in mesh")
```

Puntos clave:
- **Streaming transparente**: si el cliente pидió `stream:true`, el gateway hace passthrough de los chunks SSE del peer sin bufferizar.
- **/v1/models agregado**: el endpoint de listado devuelve la **unión** de modelos locales + modelos de peers visibles (con metadato de qué nodo los sirve).
- **Cabeceras de traza**: añade `x-mesh-served-by: <nodeId>` para depurar qué nodo respondió.
- **Errores en formato OpenAI**: para que los clientes existentes los entiendan.

---

## 6. Esquema de configuración (TOML)

```toml
[mesh]
enabled = true
node_name = "lander-desktop"
# Lo que este nodo ofrece a la malla:
serve_local_models = true        # anuncia y sirve mis modelos locales
act_as_gateway = true            # acepto clientes y reenvío lo que no tengo
allow_relay = false              # ¿reenvío tráfico de terceros? (cuidado)

[mesh.tls]                       # [gap] TLS desde F1 — no es opcional
cert_path = "/etc/ai_serve/cert.pem"
key_path  = "/etc/ai_serve/key.pem"
# Modo dev: self-signed generado al arrancar si no hay cert configurado.

[mesh.membership]
mode = "private"                 # private | hybrid | open
cluster_secret_env = "MESH_SECRET"   # secreto compartido (modo private), leído de env
peer_allowlist = [               # [gap] eje 1: qué NodeIds pueden hablar conmigo
  "ed25519:ab12...",
  "ed25519:cd34..."
]

[mesh.discovery]
# F1: lista estática. F3: añadir DHT.
bootstrap_peers = [
  "https://nodo-empresa.example.com:8443",
]
enable_dht = false               # F3

[mesh.routing]
policy = "local_first"           # local_first | lowest_latency | lowest_cost | round_robin
forward_timeout_ms = 30000
deadline_propagation = true      # [gap] cada salto reduce su budget; rechaza si <0

[mesh.security]
require_api_key = true
max_forward_hops = 1             # evita bucles/cadenas largas (sube con cuidado)
replay_window_secs = 30          # [gap] ventana válida para nonce+timestamp

# [gap] Budgets en TOKENS (no RPM). Coste por petición varía 1000×.
[mesh.security.budgets]
per_api_key_tokens_per_min  = 100_000
per_api_key_tokens_per_day  = 5_000_000
per_peer_tokens_per_min     = 200_000

# [gap] eje 2 (independiente del peer_allowlist):
# qué modelos puede pedir cada API key. Vacío = todos.
[mesh.security.api_keys.alice]
secret_env = "AI_KEY_ALICE"
model_allowlist = ["llama3.2", "mistral:7b-instruct"]
```

---

## 7. Seguridad (NO opcional — diseñar desde la Fase 2)

El riesgo principal: un gateway que reenvía a peers es, sin protección, un **proxy abierto** abusable. Amenazas y mitigaciones:

| Amenaza | Mitigación | Fase |
|---------|-----------|------|
| **[gap]** Intercepción/MITM entre nodos | **TLS obligatorio desde F1** (rustls); dev: self-signed; prod: cert propio | **F1** |
| **[gap]** Replay de petición firmada capturada | Sobre lleva `nonce` + `ts`; cache de nonces vistos durante `replay_window_secs` | F2 |
| **[gap]** Cambio de protocolo incompatible | `proto_version: u16` en cada sobre; mismatch → rechazo | **F1** |
| Proxy abierto / abuso de relay | `allow_relay=false` por defecto; allowlist de relay; API key obligatoria | F2 |
| Nodo malicioso que se une | Identidad firmada Ed25519 + `peer_allowlist` (private) o secreto de clúster | F2 |
| **[gap]** API key abusada (coste, no QPS) | Budget en tokens por minuto y por día, no en RPM | F2 |
| **[gap]** API key con acceso a modelos no autorizados | `model_allowlist` por API key (eje independiente de `peer_allowlist`) | F2 |
| Saturación / DoS | Token budget por peer; `max_forward_hops` | F2 |
| Bucles de reenvío | TTL de saltos + tabla de request-id ya vistos | F2 |
| **[gap]** GPU desperdiciada cuando cliente desconecta | Cancelación se propaga aguas arriba (gateway → peer → provider) | F1 |
| **[gap]** Petición zombi que excede su deadline | Deadline en el sobre; cada salto descuenta su tránsito; refuse si <0 | F1 |
| **[gap]** Memoria saturada por chunks SSE sin consumir | Backpressure end-to-end en streaming (sin buffers ilimitados) | F1 |
| Fuga de datos a nodo no confiable | El routing respeta `membership`; nunca reenvía fuera del conjunto permitido | F2 |
| Exfiltración de prompts vía relay | TLS desde F1; relay solo ve cifrado | F1 |
| Suplantación de modelo (peer miente sobre qué sirve) | Reputación/verificación ligera; en `private` se asume confianza | F3–F4 |

Regla: **ninguna fase de routing se da por terminada sin su capa de seguridad correspondiente. [gap] Y TLS no es "capa de F3" — es F1.**

---

## 8. Roadmap por fases (orden de implementación)

### Fase 0 — Andamiaje
**Objetivo:** estructura sin lógica de red todavía.
- Crear feature `mesh` en `Cargo.toml` (off por defecto).
- Módulo `src/mesh/` con `MeshConfig`, `PROTO_VERSION: u16 = 1`, **[gap] traits** `MeshNode`/`Identity`/`Registry`/`Router`/`Transport`/`Gateway`/`Membership`/`Discovery` + impls por defecto vacías + mocks para tests.
- `identity.rs`: generar/cargar keypair Ed25519; `NodeId` = hash de la pubkey; serialización `ed25519:...`.
- `envelope.rs`: struct del sobre firmado (`proto_version`, `nonce`, `ts`, `payload`, `sig`) — sin red todavía, solo serialización/firma/verificación.
- Parseo de la config TOML del §6.

**Aceptación:** compila con y sin `--features mesh`; tests de serialización de config, identidad y sobre firmado; `TestMesh::new(n)` arranca n nodos mock sin red; `cargo test` y `cargo clippy` limpios; el uso actual del core no cambia.

### Fase 1 — Federación mínima (MVP, modo `private`)
**Objetivo:** la fachada de proveedor funcionando entre nodos conocidos, **sobre TLS**.
- `registry.rs`: catálogo de modelos locales (poblado desde `detect_providers`) + modelos anunciados por peers de `bootstrap_peers`.
- `transport.rs`: cliente HTTP**S** a peers vía `rustls` (reusa `reqwest` con `rustls-tls`); **[gap] TLS obligatorio, no opt-in**; modo dev autogenera self-signed; modo prod lee cert/key de la config.
- **[gap]** Cada petición inter-nodo viaja en un `Envelope` firmado con `proto_version`, `nonce`, `ts`, deadline; verificación al recibir; rechazo si versión incompatible.
- `gateway.rs`: extiende el server actual con la lógica "sirve-o-reenvía" del §5, incluido **[gap] passthrough de streaming con backpressure end-to-end** (sin bufferizar) y **[gap] propagación de cancelación** (drop del cliente → cancel hacia el peer → cancel hacia el provider).
- **[gap]** Deadline propagation: cada salto descuenta su tiempo de tránsito; refuse si el budget restante es <0.
- `/v1/models` agregado.

**Aceptación:** con 2 nodos (A sin el modelo, B con el modelo), una petición OpenAI a A se sirve transparentemente desde B sobre TLS, en modo normal y en streaming; `x-mesh-served-by` correcto; **[gap]** un cliente que se desconecta a mitad de stream provoca cancelación verificable en B y libera el slot del provider; **[gap]** una petición con deadline expirado se rechaza con 504 OpenAI-style; **[gap]** un envelope con `proto_version` distinto se rechaza con error legible; test de integración multi-nodo con `TestMesh::new(2)` sobre loopback con TLS.

### Fase 2 — Confianza y seguridad
**Objetivo:** modos `private`/`hybrid`/`open` y blindaje.
- `membership.rs`: tres modos; `peer_allowlist` de NodeIds (eje 1); secreto de clúster; handshake de unión autenticado.
- `security.rs`:
  - API keys por nodo con **[gap] `model_allowlist` por key (eje 2, independiente de `peer_allowlist`)**.
  - **[gap] Budgets en tokens** (no RPM): por API key (minuto + día) y por peer (minuto). Contabiliza input+output. Sliding window.
  - **[gap] Replay protection**: cache de nonces dentro de `replay_window_secs`; rechaza nonces vistos o `ts` fuera de ventana.
  - `max_forward_hops`, deduplicación de request-id, `allow_relay`.
- Errores en formato OpenAI para rechazos (401/403/429/503).

**Aceptación:**
- Un nodo no autorizado es rechazado en los tres modos según corresponda.
- **[gap]** Una API key con `model_allowlist=["mistral"]` recibe 403 al pedir `llama3.2`, aunque el peer la tenga.
- **[gap]** Exceder el token budget dispara 429 con `Retry-After`; exceder en QPS bajo coste no dispara nada (verifica que el budget es por tokens, no por requests).
- **[gap]** Un sobre replay-ado con nonce ya visto se rechaza con 401; un sobre con `ts` fuera de `replay_window_secs` también.
- Un bucle de reenvío se corta por TTL; tests para cada modo de membership.

### Fase 3 — Descubrimiento descentralizado
**Objetivo:** los nodos se encuentran sin lista central.
- `discovery.rs`: DHT/gossip (portar subconjunto del repo grande). Anuncio "quién sirve el modelo X".
- `transport.rs`: migrar/añadir QUIC+TLS para enlaces P2P; integrar NAT traversal para nodos domésticos.
- `router.rs`: políticas `lowest_latency` / `lowest_cost` / `round_robin`.

**Aceptación:** un nodo nuevo descubre modelos de la malla sin estar en `bootstrap_peers`; un nodo doméstico tras NAT participa y sirve; las políticas de routing eligen el peer esperado en tests.

### Fase 4 — Conocimiento compartido y estado distribuido
**Objetivo:** más allá de servir modelos — compartir conocimiento.
- RAG distribuido: enrutar consultas al nodo con el conocimiento más relevante.
- Sincronización de salud/rate-limits/estado con CRDTs (portar del repo grande).
- Cost pooling: operaciones caras al nodo con hardware adecuado.

**Aceptación:** una consulta RAG se resuelve usando el índice de otro nodo; el estado de salud converge entre nodos sin coordinador central.

---

## 9. Superficie OpenAI-compatible a cubrir por el gateway

Prioridad de enrutado: `/v1/chat/completions` (incl. stream) → `/v1/completions` → `/v1/embeddings` → `/v1/models` (agregado). El resto puede devolver "no soportado en malla" inicialmente.

---

## 10. Estrategia de tests

- Mantener el patrón actual de **backend mock** (los 11 tests) y extenderlo a **múltiples nodos mock** en memoria.
- Tests de integración por fase según los criterios de aceptación.
- Test específico anti-regresión: con `mesh` desactivado, el core se comporta exactamente como hoy.

---

## 11. Mapeo a una propuesta de NGI Zero (financiación europea)

Este roadmap es, además, la columna vertebral de una solicitud a **NGI Zero Commons Fund** (5.000–50.000 €, individuos elegibles, convocatorias cada 2 meses, requiere licencia libre — que el core ya cumple).

- **Problema / encaje con la misión NGI:** infraestructura de IA descentralizada, auto-alojada y respetuosa con la privacidad; permite que máquinas domésticas y de organizaciones federen modelos sin depender de la nube ni de un coordinador central. Encaja con "descentralización" y "soberanía del dato".
- **Qué ya existe (prueba de capacidad):** el core publicado en crates.io con cliente/servidor OpenAI-compat y NAT traversal.
- **Qué financiaría la subvención:** las Fases 1–3 (federación, seguridad/confianza configurable, descubrimiento descentralizado), entregadas como open source en `ai_assistant_core`.
- **Hitos y presupuesto:** usar las fases como entregables con coste por hito (realista para un solo desarrollador).
- **Beneficio para el procomún:** todo el resultado queda bajo MIT/Apache-2.0, reutilizable por cualquiera.

> Nota: para NGI, el trabajo financiado debe quedar libre. La plataforma completa (`ai_assistant`, noncommercial) sigue siendo tuya; lo que va a NGI es esta capa de malla en el core permisivo.

---

## 12. Decisiones abiertas (para que decidas tú)

**Decisiones ya cerradas tras el gap analysis (2026-06-09):**
- ✅ TLS desde F1 (rustls), no F3.
- ✅ `MeshNode` como trait, no struct-dios.
- ✅ Budgets en tokens, no RPM.
- ✅ `proto_version` en el sobre desde F1.
- ✅ Cancelación y deadline propagados a través de saltos desde F1.
- ✅ Dos ejes independientes de autorización: `peer_allowlist` (NodeId) y `model_allowlist` (API key).

**Aún abiertas:**
1. **Transporte en F1:** HTTPS sobre rustls (decidido) — pero queda elegir si en F3 migramos a QUIC puro o mantenemos HTTPS como fallback. (Recomiendo QUIC con fallback HTTPS para entornos hostiles.)
2. **DHT en F3:** ¿portar el Kademlia del repo hermano o empezar con un tracker/bootstrap más simple y evolucionar? Antes de portar nada, **auditoría de licencia** (ver §4). (Recomiendo simple primero.)
3. **Identidad:** ¿reutilizar tal cual `node_identity` del repo hermano o reimplementar mínimo en el core? Mismo condicionante de auditoría. (Recomiendo portar lo mínimo necesario.)
4. **Reputación de peers (F3–F4):** ¿hace falta ya, o se asume confianza en `private` y se pospone? (Recomiendo posponer.)
5. **Algoritmo de firma futura:** Ed25519 hoy; ¿añadir negociación para post-cuántico (ML-DSA) más adelante? El `proto_version` ya permite hacerlo sin romper compat. (Recomiendo F4+.)

---

*Documento de diseño para `ai_assistant_core`. Implementar por fases; cada fase con sus criterios de aceptación como definición de "terminado".*
