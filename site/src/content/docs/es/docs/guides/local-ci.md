---
title: CI local y tareas
description: Ejecuta toda la CI en tu máquina sobre HEAD con ariki ci, firma commits en GitHub y estandariza tareas con justfile.
---

`ariki ci` (o `just ci`) ejecuta los gates de salud del push, detección de secretos, `just lint`, `just test` y cualquier paso extra de `[ci] steps` en paralelo sobre `HEAD`.

```bash
ariki ci                   # ejecuta CI local sobre HEAD (reutiliza caché por árbol si no cambió)
ariki ci --fresh           # fuerza una ejecución limpia tras actualizar herramientas o dependencias
ariki ci --signoff         # establece el estado ariki/ci de HEAD en GitHub con gh
```

## Cómo funciona la CI local

- **Solo `HEAD`:** rechaza cambios sin confirmar para que lo que pasa y se firma sea exactamente el commit.
- **Caché por árbol:** reutiliza resultados para el mismo árbol y base. Gitleaks igualmente revisa el rango de commits incluso con acierto de caché.
- **Firma en GitHub:** requiere `gh` y un `HEAD` publicado. La protección de rama puede exigir `ariki/ci`, dejando en la CI remota solo DCO, builds de lanzamiento y contribuciones externas.

## Tareas del proyecto con `just`

Cada proyecto define sus tareas en un `justfile`. Ariki y los agentes siempre llaman a `just lint`, `just test` y `just fmt` en lugar de adivinar comandos:

- `ariki init` genera un `justfile` para el ecosistema detectado (Rust, Rails, Node, Python con uv, Go, Elixir) si no existe.
- Un `justfile` existente solo se lee; `ariki init` informa qué recetas faltan.
- El resumen al inicio de sesión muestra tus recetas para que los agentes las usen directamente.
