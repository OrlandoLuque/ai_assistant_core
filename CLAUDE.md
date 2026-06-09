# Contexto del Proyecto: ai_assistant_core

## Lectura obligatoria al iniciar sesión

Antes de hacer cualquier cambio en este repo, lee:

1. `docs/LICENSING.md` — licencias y reglas de aporte.
2. `docs/CORE_VS_PREMIUM.md` — qué pertenece al core y qué al hermano premium.
3. `docs/OPEN_SOURCE_STRATEGY.md` — compromisos públicos y estrategia anti-fork.
4. `docs/MESH_DESIGN.md` — roadmap del mesh federado (F0–F4).

Si vas a tocar código de la malla, también:
- Las pasadas de gap analysis que se hayan hecho sobre `MESH_DESIGN.md` (preguntar al usuario por el estado actual).

## Sobre el proyecto

- **Librería + servidor Rust** para integración con LLMs locales (Ollama, LM Studio, OpenAI-compatible).
- **Open core**: este repo es la parte permisiva. El hermano `ai_assistant` es la plataforma premium.
- **Autor único**: Orlando José Luque Moraira — orlando.luque@gmail.com.
- **Publicado**: crates.io (`ai_assistant_core`), v0.2.0 actual.
- **Licencia**: MIT OR Apache-2.0 (estable, no se relicencia jamás — ver `docs/LICENSING.md`).
- **Objetivo a medio plazo**: F1–F3 del mesh financiados por NGI Zero Commons Fund.

## Reglas inviolables para Claude Code en este repo

### Licencia y estrategia

1. **NUNCA relicenciar** código existente de este repo a algo distinto de MIT/Apache. Si dudas, pregunta.
2. **Antes de meter un feature en el core**, comprobar en `docs/CORE_VS_PREMIUM.md` que pertenece aquí. Si dudas, el default es CORE; documenta la decisión.
3. **No portar nada** de `ai_assistant` sin: (a) verificar que el archivo origen no tiene contribuidores externos, (b) añadir cabecera SPDX `// SPDX-License-Identifier: MIT OR Apache-2.0`, (c) registrar la port en `docs/PORTED_MODULES.md` (crear si no existe).
4. **No añadir dependencias** con licencia incompatible: prohibidas GPL, AGPL, SSPL, BUSL, FSL, PolyForm. Permitidas MIT, Apache-2.0, BSD, ISC, MPL-2.0.
5. **Seguridad básica nunca va a premium**: SSO, RBAC, audit logs locales, TLS, autenticación — siempre en core.

### Calidad de código (heredado del hermano premium)

6. **Cero `.unwrap()` en producción** — usar `?`, `match`, o `Result` con contexto. `.unwrap()` solo en tests o `examples/`.
7. **Cero warnings del compilador** en cualquier combinación de features. Antes de proponer un commit: `cargo build --all-features && cargo build --no-default-features`.
8. **Tests para todo**. Patrón actual: mock backend en proceso + tests por feature. Nada de "PR sin test".
9. **Sin features especulativas**: si un módulo no se usa todavía, no lo añadas "por si acaso". El core debe quedarse pequeño y útil.

### Trabajo por fases del MESH

10. **Una fase por rama/PR** según `docs/MESH_DESIGN.md`. No saltar a la siguiente fase sin pasar los criterios de aceptación de la actual.
11. **Seguridad NO opcional**: ninguna fase de routing se da por terminada sin su capa de seguridad correspondiente.
12. **TLS desde F1**, no desde F3 (corregido tras análisis de gaps; ver discusión con usuario).

### Documentación y comunicación

13. **Cambio de feature placement** → actualizar `docs/CORE_VS_PREMIUM.md` ANTES de mergear código.
14. **Cambio que afecte licenciamiento** → consultar al usuario y actualizar `docs/LICENSING.md`.
15. **No crear archivos `.md` nuevos** salvo que el usuario lo pida o sean los listados arriba. Documentación en exceso = ruido.

## Convivencia con el hermano `ai_assistant`

- Ruta: `C:\Users\Lander\Desktop\_varios\_dev\ai_assistant\`.
- Licencia: PolyForm Noncommercial 1.0.0.
- CLA en vigor desde 2026-04-11.
- Tier strategy histórico (Free/Pro/Enterprise) en su `CLAUDE.md` — parcialmente superado por `docs/CORE_VS_PREMIUM.md` de este repo. Ver §"Reconciliación" del doc.
- Para tocar `ai_assistant`: regla "NUNCA modificar código sin permiso explícito" del autor.

## NGI Zero (target)

- Aplicar para F1–F3 del MESH.
- Entrega bajo MIT/Apache obligatoria (la grant lo refuerza contractualmente).
- Decisiones de diseño deben mantener viabilidad OSI / NGI:
  - No introducir telemetría obligatoria.
  - No introducir dependencias copyleft fuertes (GPL/AGPL).
  - Mantener empaquetabilidad por Debian/Fedora.

## Estado actual (jun 2026)

- v0.2.0 publicado en crates.io.
- Cliente: Ollama + LM Studio + OpenAI-compat (provider único).
- Server: `serve` + `nat` features funcionales.
- Tests: 11 con backend mock + 2 ejemplos end-to-end (mock + real Ollama).
- Mesh: solo diseño (`docs/MESH_DESIGN.md`), nada implementado todavía.
- Gap analysis del MESH_DESIGN realizado (resumen pendiente de incorporar al doc).

## Memoria

- Memoria persistente para este proyecto: `C:\Users\Lander\.claude\projects\C--Users-Lander-Desktop--varios--dev-ai-assistant-core\memory\`.
- Consultar `MEMORY.md` de esa carpeta al inicio de la sesión.
