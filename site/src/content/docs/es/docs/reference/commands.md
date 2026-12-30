---
title: Comandos CLI
description: Referencia completa de todos los subcomandos de Ariki.
---

| Comando | Descripción |
|---|---|
| `ariki run --resource tests -- <program> [args]` | [Comparte cupos de pruebas](#cola-de-pruebas) |
| `ariki guide` | Sugiere un siguiente paso para este repositorio sin instalar nada ni correr pruebas |
| `ariki setup [--yes]` | Muestra o instala las herramientas recomendadas para los lenguajes del repositorio |
| `ariki updates [off/daily/session] [--tools …]` | Consulta o cambia las actualizaciones personales con Homebrew. `ariki init --no-git-hooks` conserva los hooks de Git existentes. |
| `ariki init [--agents …] [--ci] [--no-git-hooks]` | Configura hooks locales de Git, hooks de agentes, `justfile`, `.ariki.toml` y `.kimun.toml` · [Atribución de agentes](/es/docs/reference/configuration/#firmas-de-ia) |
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
| `ariki knowledge check [--json]` | [Comprobar la tabla de reglas](#knowledge) |
| `ariki explain RULE [--json]` | Explica una regla sin cargar el proyecto |
| `ariki guard [--json] "CMD"` | Prueba un comando de shell contra las reglas de guard |
| `ariki statusline [--install [--replace]]` | Imprime o instala la statusline de Claude Code |
| `ariki statusline --config CLIENT` | Usa `ariki statusline --config` con `claude`, `cursor`, `agy` o `codex` para ver la configuración sin editar tu perfil. Codex usa campos nativos. |
| `ariki stats [--days N] [--json]` | Consulta ejecuciones, latencia, reglas más activas y gasto por sesión en SQLite local |
| `ariki otel` | Imprime la configuración de OpenTelemetry para Claude Code y Codex |
| `ariki hook AGENTE EVENTO`, `ariki git EVENTO` | Puntos de entrada internos llamados por los hooks |

## Cola de pruebas

Si varias sesiones lanzan pruebas a la vez, ejecuta `ariki run --resource tests -- cargo test` en cada terminal. Sustituye `cargo test` por tu programa y sus argumentos. El separador `--` es obligatorio. Ariki conserva la entrada, la salida y el resultado del programa. No añade un intérprete de comandos.

La cola es local y compartida por cuenta de macOS o Linux. Solo participan las ejecuciones explícitas. Los hooks y los comandos habituales siguen igual. Las solicitudes esperan por orden de llegada. Si falta la medición de CPU, sigue vigente el límite de cupos. Evita ejecutar otra cola dentro del mismo grupo de procesos.

Estos son los valores predeterminados. Para cambiarlos, guarda los tres en `~/.config/ariki/resources.toml` fuera de cualquier repositorio.

```toml
[resources.tests]
max_concurrent = 2
min_idle_percent = 35
max_wait_seconds = 780
```

Con estos valores pueden correr dos trabajos a la vez. Para iniciar otro debe quedar al menos un 35 % de CPU libre y un cupo disponible. La espera máxima es de 13 minutos. Reducir los cupos deja terminar a los trabajos activos. Usa Ctrl+C para cancelar la espera.

Usa un directorio personal local que coincida con la cuenta del sistema. Ariki guarda la cola en `~/.ariki-resources`. Si falta la base dentro del directorio, comprueba los procesos activos antes de intentar recuperarla. No borres el directorio para liberar cupos. La supervisión cubre el grupo del proceso. Los descendientes que se separan quedan fuera. Si Ariki no puede confirmar la salida de los trabajadores, conserva el cupo.

Antes de iniciar el programa, 125 indica un problema de cola o supervisión, 126 indica que el programa no se puede ejecutar y 127 que falta el programa o su intérprete. Un programa iniciado puede devolver esos mismos códigos.

Si el proceso principal termina primero, Ariki devuelve el terminal y avisa si quedan trabajadores. Ctrl+C detiene la espera y deja el cupo pendiente de recuperación.

Ejecuta las pruebas interactivas directamente desde el terminal. En una tubería o cuando un proceso padre como `make` comparte el grupo de procesos, Ariki deja el terminal en manos de ese grupo. En esos casos, si el acceso al terminal suspende el proceso principal de la prueba, Ariki termina el grupo de la prueba para evitar un bloqueo. Ctrl+Z pausa el trabajo supervisado. Usa `fg` para reanudarlo en una shell con control de trabajos.

## Knowledge

Compara una copia local de la [tabla de reglas](https://ariki.tools/es/docs/reference/guard-rules/) con el catálogo de Ariki instalado. Ejecuta el comando una vez por idioma.

```sh
ariki knowledge check < reglas.md
ariki knowledge check --json < reglas.md
```

La entrada debe ser UTF-8 de hasta 256 KiB. Usa una tabla con tres columnas, encabezado y separador, como en la referencia. Cada fila debe empezar y terminar con `|` e incluir el identificador, la decisión (`ask`, `deny` o `allow`) y un ejemplo o descripción. Escribe una barra vertical dentro de la descripción como `\|`. Incluye cada regla una sola vez. Si hay comentarios HTML o bloques de código antes de la tabla, envía solo la tabla. El análisis termina en la primera línea vacía después del separador.

- **0 · `pass`**. Las decisiones coinciden. Revisa el texto y los ejemplos con una persona.
- **1 · `mismatch`**. Falta una regla, está repetida, es desconocida o la decisión difiere. Consulta `ariki explain guard.sudo` si la fila de esa regla indica `deny` en lugar de `ask`.
- **2 · `incomplete`**. Ariki no pudo interpretar la entrada. Revisa el formato antes de sacar conclusiones.

El esquema JSON 1 incluye `status`, `reason`, `next_action`, la versión y `findings`. Informa un hallazgo por regla conocida afectada y la primera regla desconocida sin copiar su nombre. Las líneas empiezan en 1. Es una comparación del texto fuente. No valida cómo se muestra la página ni la política efectiva del proyecto. No ejecuta ejemplos ni activa controles automáticos.

El lector busca la primera línea que empieza con una barra vertical. Omite las tablas sin barras exteriores. Envía la tabla sin sangría. Los valores de `reason` son `decisions_match`, `rows_differ`, `stdin_required`, `unreadable_input`, `input_too_large`, `no_rows`, `unsupported_markup`, `invalid_header`, `invalid_row`.
