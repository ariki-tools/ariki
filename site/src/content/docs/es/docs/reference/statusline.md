---
title: Statusline
description: Muestra gasto del modelo, contexto usado, nota de salud del código y estado de los gates en Claude Code.
---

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
