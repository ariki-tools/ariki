---
title: Comandos CLI
description: Referencia completa de todos los subcomandos de Ariki.
---

| Comando | Descripción |
|---|---|
| `ariki guide` | Sugiere un siguiente paso para este repositorio sin instalar nada ni correr pruebas |
| `ariki setup [--yes]` | Muestra o instala las herramientas recomendadas para los lenguajes del repositorio |
| `ariki updates [off/daily/session] [--tools …]` | Consulta o cambia las actualizaciones personales con Homebrew. `ariki init --no-git-hooks` conserva los hooks de Git existentes. |
| `ariki init [--agents …] [--ci] [--no-git-hooks]` | Configura hooks locales de Git, hooks de agentes, `justfile`, `.ariki.toml` y `.kimun.toml` |
| `ariki doctor` | Muestra herramientas instaladas, versiones fijadas y configuración de hooks |
| `ariki doctor --hooks` | Revisa hooks de Git sin ejecutarlos. Compara perfiles de usuario y proyecto en Claude Code y Codex. Muestra llamadas recientes. Repite `--retired-hook PATH` para rutas absolutas de usuario. `--fix` pide confirmación antes de quitar duplicados exactos del proyecto. |
| `ariki doctor --hooks --codex-stream-stdin` | [Observar hooks síncronos de Codex](/es/docs/troubleshooting/) · JSONL |
| `ariki doctor --hooks --codex-events-stdin` | [Diagnóstico de fallos de hooks](/es/docs/troubleshooting/) · JSON, 256 KiB |
| `ariki doctor --hooks --codex-inventory-stdin` | [Compara una entrada actual de `hooks/list`](/es/docs/troubleshooting/#comparar-un-inventario-de-codex) con los hooks locales de Codex. Solo lee el inventario por la entrada estándar (JSON, máximo 256 KiB). Omite el diagnóstico habitual. |
| `ariki doctor --hooks --approve-commands ID` | Confirma en una terminal la configuración de comandos externos de Git que revisaste. Usa el ID del diagnóstico. |
| `ariki doctor --hooks --forget-commands` | Borra la aprobación de este directorio de trabajo. |
| `ariki check [--stage]` | Ejecuta el gate de cambio (árbol de trabajo) o de stage (diff preparado) |
| `ariki push-check [--base REF]` | Ejecuta el gate de push contra una referencia base |
| `ariki ci [--strict] [--json] [--signoff] [--fresh] [--policy ARCHIVO]` | Ejecuta la CI local sobre `HEAD`; firma `ariki/ci` en GitHub o exige una política de equipo |
| `ariki policy --file ARCHIVO [--explain] [--base REF]` | Verifica o ejecuta controles obligatorios de equipo desde una política fijada |
| `ariki wt new\|list\|sync\|clean` | Crea, lista, sincroniza (incluso ramas apiladas) y limpia worktrees de Git |
| `ariki review [--base] [--tier] [--agents]` | Ejecuta revisión agéntica headless enrutada por riesgo |
| `ariki graph callers NOMBRE` | Encuentra cada llamada a una función y su función contenedora |
| `ariki graph impact [--base REF]` | Detecta llamadas huérfanas e importaciones rotas tras borrar o cambiar firmas. Los códigos desconocidos de Kimün conservan la búsqueda por nombre |
| `ariki index [--background] [--status]` | Construye o inspecciona índices SCIP (`scip-go`, `scip-typescript`, `rust-analyzer`, etc.) |
| `ariki guard "CMD"` | Prueba un comando de shell contra las reglas de guard |
| `ariki statusline [--install [--replace]]` | Imprime o instala la statusline de Claude Code |
| `ariki statusline --config CLIENT` | Usa `ariki statusline --config` con `claude`, `cursor`, `agy` o `codex` para ver la configuración sin editar tu perfil. Codex usa campos nativos. |
| `ariki stats [--days N] [--json]` | Consulta ejecuciones, latencia, reglas más activas y gasto por sesión en SQLite local |
| `ariki otel` | Imprime la configuración de OpenTelemetry para Claude Code y Codex |
| `ariki hook AGENTE EVENTO`, `ariki git EVENTO` | Puntos de entrada internos llamados por los hooks |
