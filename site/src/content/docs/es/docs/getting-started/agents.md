---
title: Agentes
description: Cómo se integra Ariki con Claude Code, Codex, Cursor CLI y Antigravity.
---

Ariki habla el dialecto de hooks de cada agente en `adapters.rs`, manteniendo toda la política de calidad independiente del cliente.

| CLI | Archivo de hooks | Eventos | Notas |
|---|---|---|---|
| **Claude Code** | `.claude/settings.json` | `SessionStart`, `PreToolUse(Bash)`, `PostToolUse(Edit, Write)`, `Stop` | Probado de extremo a extremo. Al inicio agrega ~60 tokens de contexto. |
| **Codex** | `.codex/hooks.json` | Mismos eventos | Revisa los hooks nuevos o modificados con `/hooks` en Codex. Como Codex no puede pedir confirmación, las reglas `ask` deniegan explicando por qué. |
| **Antigravity (`agy`)** | `.agents/hooks.json` | `PreToolUse(run_command)`, `PostToolUse(edits)`, `Stop` | Verifica con `/hooks`. Como `agy` no responde a ediciones en línea, el gate de Stop repite esos avisos. |
| **Cursor CLI** | `.cursor/hooks.json` | `beforeShellExecution`, `afterFileEdit`, `stop` | Usa una compilación de 2026. Ariki escribe hooks a nivel de proyecto. |

## Fallo abierto y presupuesto de detención

- Ante un error interno de Ariki, los hooks **fallan abiertos** para no atrapar al agente.
- Tras varios bloqueos seguidos en Stop, la sesión puede finalizar informando los problemas pendientes.
- Toda salida devuelta al modelo está acotada para mantenerse breve y útil.
