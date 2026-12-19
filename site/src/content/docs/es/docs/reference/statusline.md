---
title: Statusline
description: Elige una barra de estado para tu terminal · Claude Code, Cursor, Antigravity, Codex.
---

Usa `ariki statusline --config` con `claude`, `cursor`, `agy` o `codex` para ver la configuración sin editar tu perfil. Codex usa campos nativos.

Guarda una copia del perfil. Integra solo la clave que imprime el comando y reinicia el cliente. Conserva tu comando actual si lo personalizaste. Para deshacer el cambio, restaura la clave anterior.

| Cliente | Vista previa | Perfil |
| --- | --- | --- |
| Claude Code | `ariki statusline --config claude` | `~/.claude/settings.json` |
| Cursor CLI | `ariki statusline --config cursor` | `~/.cursor/cli-config.json` |
| Antigravity CLI | `ariki statusline --config agy` | `~/.gemini/antigravity-cli/settings.json` |
| Codex CLI | `ariki statusline --config codex` | `~/.codex/config.toml` |

En Codex usa `/statusline` o integra `status_line` en la tabla `[tui]` existente. La barra nativa muestra rama, modelo, contexto y límites. Para el diagnóstico ejecuta `ariki doctor --hooks` aparte.

Cursor actualiza cada cinco segundos. Antigravity conserva su barra nativa. Ambos envían JSON a `ariki statusline --agent CLIENT`. Los datos disponibles dependen del cliente. Para registrar estadísticas se requiere un identificador de sesión y telemetría habilitada.

## Instalación en Claude Code

Instala la barra de dos líneas de Ariki en `~/.claude/settings.json` (crea un respaldo automáticamente):

```bash
ariki statusline --install
```

Si ya tienes una statusline personalizada, Ariki deja la tuya arriba y agrega sus dos líneas debajo. Usa `--replace` para dejar solo la de Ariki.

```text
Opus 5.5/high · ctx 38% · $2.41 · cache 93% · 5h 41% · 7d 12%
⎇ feat/billing ±4 · health A++ 98.5 · change ✓ · stage ✓ · push ✓
```

- **Primera línea:** modelo y esfuerzo, contexto usado, costo de la sesión, aciertos de caché del prompt y límites de 5 horas / 7 días.
- **Segunda línea:** rama actual, cambios pendientes, nota de salud del código en `HEAD` (actualizada en segundo plano) y el último resultado de los gates de cambio, stage y push.
