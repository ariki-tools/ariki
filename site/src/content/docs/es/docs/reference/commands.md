---
title: Comandos CLI
description: Referencia completa de todos los subcomandos de Ariki.
---

| Comando | Descripción |
|---|---|
| `ariki run --resource tests -- <program> [args]` | [Comparte cupos de pruebas](#cola-de-pruebas) |
| `ariki handoff --base <ref> [--json]` | Compara las revisiones de un informe local de CI con las del repositorio. |
| `ariki guide [--task TASK] [--json]` | [Elegir el siguiente paso](#elegir-el-siguiente-paso) según la tarea y el estado de Git. |
| `ariki setup [--yes]` | Muestra o instala las herramientas recomendadas para los lenguajes del repositorio |
| `ariki updates [off/daily/session] [--tools …]` | Consulta o cambia las actualizaciones personales con Homebrew. `ariki init --no-git-hooks` conserva los hooks de Git existentes. |
| `ariki init [--agents …] [--ci] [--no-git-hooks]` | Configura hooks locales de Git, hooks de agentes, `justfile`, `.ariki.toml` y `.kimun.toml` · [Atribución de agentes](/es/docs/reference/configuration/#firmas-de-ia) |
| `ariki sync --check [--json]` | Compara los registros existentes sin modificar archivos. |
| `ariki doctor` | Muestra herramientas instaladas, versiones fijadas y configuración de hooks |
| `ariki doctor --hooks` | Revisa hooks de Git sin ejecutarlos. Compara perfiles de usuario y proyecto en Claude Code y Codex. Muestra llamadas recientes. Repite `--retired-hook PATH` para rutas absolutas de usuario. `--fix` pide confirmación antes de quitar duplicados exactos del proyecto. |
| `ariki doctor --hooks --codex-stream-stdin` | [Observar hooks síncronos de Codex](/es/docs/troubleshooting/) · JSONL |
| `ariki doctor --hooks --codex-events-stdin` | [Diagnóstico de fallos de hooks](/es/docs/troubleshooting/) · JSON, 256 KiB |
| `ariki doctor --hooks --codex-inventory-stdin` | [Compara una entrada actual de `hooks/list`](/es/docs/troubleshooting/#comparar-un-inventario-de-codex) con los hooks locales de Codex. Solo lee el inventario por la entrada estándar (JSON, máximo 256 KiB). Omite el diagnóstico habitual. |
| `ariki doctor --hooks --approve-commands ID` | Confirma en una terminal la configuración de comandos externos de Git que revisaste. Usa el ID del diagnóstico. |
| `ariki doctor --hooks --forget-commands` | Borra la aprobación de este directorio de trabajo. |
| `ariki check [--stage]` | Ejecuta el gate de cambio (árbol de trabajo) o de stage (diff preparado) |
| `ariki push-check [--base REF]` | Ejecuta el gate de push contra una referencia base |
| `ariki ci [--strict] [--json [--health-details]] [--signoff] [--fresh] [--policy ARCHIVO]` | Ejecuta la CI local sobre `HEAD`; firma `ariki/ci` en GitHub o exige una política de equipo |
| `ariki policy --file ARCHIVO [--explain] [--base REF]` | Verifica o ejecuta controles obligatorios de equipo desde una política fijada |
| `ariki wt new\|list\|sync\|clean` | Crea, lista, sincroniza (incluso ramas apiladas) y limpia worktrees de Git |
| `ariki review [--base] [--tier] [--agents]` | Ejecuta revisión agéntica headless enrutada por riesgo |
| `ariki graph callers NOMBRE [--json]` | Busca posibles llamadas por nombre. [Comprueba el estado de la búsqueda](#comprobar-una-búsqueda-de-llamadas). |
| `ariki graph impact [--base REF]` | Detecta llamadas huérfanas e importaciones rotas tras borrar o cambiar firmas. Los códigos desconocidos de Kimün conservan la búsqueda por nombre |
| `ariki index [--background] [--status]` | Construye o inspecciona índices SCIP (`scip-go`, `scip-typescript`, `rust-analyzer`, etc.) |
| `ariki knowledge check [--against FILE] [--json]` | [Comparar tablas de referencia](#knowledge) |
| `ariki explain RULE [--json]` | Explica una regla sin cargar el proyecto |
| `ariki guard [--json] "CMD"` | Prueba un comando de shell contra las reglas de guard |
| `ariki statusline [--install [--replace]]` | Imprime o instala la statusline de Claude Code |
| `ariki statusline --config CLIENT` | Usa `ariki statusline --config` con `claude`, `cursor`, `agy` o `codex` para ver la configuración sin editar tu perfil. Codex usa campos nativos. |
| `ariki stats [--current-checkout] [--days N] [--json]` | Consulta ejecuciones, latencia, reglas más activas y gasto por sesión en SQLite local. [Filtra por copia de trabajo](/es/docs/reference/data-and-privacy/#actividad-de-una-copia-de-trabajo). |
| `ariki stats --checkout ALIAS=RUTA [--days N] [--json]` | Compara eventos, decisiones y latencia por alias. [Cómo leer la comparación](/es/docs/reference/data-and-privacy/#comparar-copias-de-trabajo). |
| `ariki stats --git-phases --checkout ALIAS=RUTA [--days N] [--until SEGUNDOS_UNIX] [--json]` | Compara los [resultados de los hooks de Git](/es/docs/reference/data-and-privacy/#resultados-de-los-hooks-de-git) en una o varias copias. Solo este informe admite `--until` como límite final excluido. |
| `ariki otel` | Imprime la configuración de OpenTelemetry para Claude Code y Codex |
| `ariki hook AGENTE EVENTO`, `ariki git EVENTO` | Puntos de entrada internos llamados por los hooks |

## Elegir el siguiente paso

La CLI sugiere el siguiente paso sin ejecutarlo. Si hay conflictos, resuelve primero los que aparecen en `git status`, sea cual sea la tarea.

`ariki guide --task history --json` devuelve cinco campos. En una copia limpia con un commit, `schema` vale `1`, `task` es `history`, `state` es `clean` y `action` es `checkout_stats`. Valida la versión y usa `action` para identificar la sugerencia. Muestra `advice` como texto. Nunca lo analices para extraer comandos ni lo ejecutes.

| Tarea | Qué revisar |
|---|---|
| `change` | Es la opción predeterminada de `ariki guide`. Si preparaste solo parte del cambio, compara `git diff` y `git diff --cached`. |
| `resume` | Revisa primero los cambios pendientes. Con la copia limpia y un commit, identifica una referencia local de confianza independiente del informe. Si desconoces la base, confírmala antes de continuar. [Compara el informe de CI](#retomar-el-trabajo-con-un-informe-local) con `ariki handoff --base BASE < report.json`. Solo compara revisiones. Si falta el informe, usa `ariki ci --fresh --base BASE` en un proyecto de confianza. Sustituye `BASE` por la misma referencia en ambos casos y `report.json` por la ruta del informe. |
| `history` | Usa `ariki stats --current-checkout` para limitar el historial a esta copia. Sin filtro verías también eventos de otras copias. |
| `hooks` | Inspecciona los registros con `ariki doctor --hooks`. Comprueba por separado si los hooks se ejecutaron. |
| `impact` | Si hay archivos sin rastrear y nada preparado, usa primero `ariki check`, incluso si también editaste archivos rastreados. Si hay cambios preparados junto con cambios sin preparar o archivos sin rastrear, revisa `git status`, `git diff` y `git diff --cached`. Sin `HEAD`, revisa primero el cambio. Con `HEAD` y cambios rastreados, una vez revisada cualquier mezcla, usa `ariki graph impact`. Para cambios confirmados, sustituye `BASE` en `ariki graph impact --base BASE` por la referencia de destino. |

### Ejemplo en el propio Ariki

Al revisar [el cambio de los informes de Git](https://github.com/ariki-tools/ariki/pull/107), ¿cómo distinguir los fallos de cada hook en esta copia? Ejecuta estos comandos desde la raíz de Git.

```sh
ariki guide --task history
ariki stats --current-checkout
ariki stats --git-phases --checkout demo=.
```

El segundo comando resume la actividad local de esta copia. El tercero separa los resultados registrados por hook y exige un alias público. Un registro de `pre-push` correcto no confirma que el servidor aceptó el push.

[La prueba de estadísticas](https://github.com/ariki-tools/ariki/blob/main/tests/stats.rs) exige que `ariki stats --git-phases --current-checkout` falle sin emitir un informe. [Las pruebas de la guía](https://github.com/ariki-tools/ariki/blob/main/tests/guide.rs) comprueban que la tarea de historial recomienda limitar la consulta a la copia actual.

### Interpretar el resultado de la guía

Usa la guía en proyectos de confianza. Git puede ejecutar filtros configurados al inspeccionar archivos. Dentro de una copia, solo la salida de texto de `change` carga `.ariki.toml` y muestra consejos de configuración y el recordatorio de `required_sast` si corresponde. La sugerencia en JSON solo usa la tarea y el estado de Git. No acredita que la configuración sea válida ni que los controles obligatorios hayan pasado.

Comprueba el código de salida antes de leer el JSON. Si los argumentos son inválidos, falta Git, la ruta no se puede verificar o falla la lectura del estado de Git, puedes recibir un código distinto de cero sin informe JSON. Detente y revisa el diagnóstico. Si la consulta termina correctamente con `outside`, Ariki no pudo localizar la raíz de Git. Comprueba el directorio y el acceso a Git antes de inicializar nada.

| `state` | Qué detectó Git |
|---|---|
| `outside` | No se localizó el repositorio |
| `empty` | Sin commits ni cambios pendientes |
| `clean` | Con un commit y sin cambios pendientes |
| `working` | Solo cambios sin preparar o archivos sin rastrear |
| `staged` | Solo cambios preparados |
| `mixed` | Cambios preparados junto con cambios sin preparar o archivos sin rastrear |
| `conflict` | Conflictos sin resolver |

| `action` | Siguiente paso sugerido |
|---|---|
| `open_project` | Localiza la carpeta del proyecto |
| `resolve_conflicts` | Resuelve primero los conflictos |
| `first_change` | Crea el primer archivo del proyecto |
| `check` | Revisa los cambios pendientes |
| `check_stage` | Revisa los cambios preparados |
| `review_diff` | Compara los cambios preparados y sin preparar |
| `ci` | Comprueba el último commit en un proyecto de confianza |
| `compare_report` | Compara revisiones u obtén evidencia nueva con la base elegida |
| `checkout_stats` | Consulta el historial de esta copia |
| `inspect_hooks` | Revisa el registro de los hooks |
| `impact_head` | Examina los cambios pendientes respecto a `HEAD` |
| `impact_base` | Examina los cambios confirmados respecto a la base prevista |

## Comprobar una búsqueda de llamadas

Antes de cambiar una función llamada `parse`, localiza las posibles llamadas con ast-grep. El primer comando muestra los resultados para revisarlos. El segundo devuelve solo datos agregados.

```bash
ariki graph callers parse
ariki graph callers parse --json
```

Usa el nombre sin prefijos, como `parse` o `save!`. Los nombres como `Foo::parse`, los métodos de asignación como `value=` y las expresiones como `parse()` devuelven `unavailable`. Ariki comprueba que pueda leer los archivos seleccionados en UTF-8. Aunque el lote termine bien, el analizador puede omitir archivos o construcciones del lenguaje.

La coincidencia se basa en el nombre (`evidence: "name_only"`). Una llamada puede usar la función `parse` de otra biblioteca aunque haya una sola definición local. Comprueba la importación o el receptor de la llamada antes de editar.

En el JSON (`schema_version: 1`), lee primero `status`. Compara los lotes completados (`batches_completed`) con el total (`batches_total`). Los campos `candidate_calls` y `matching_definitions` cuentan posibles llamadas y definiciones del mismo nombre.

| Estado | Cómo interpretar los recuentos |
| --- | --- |
| `complete` | Terminaron todos los lotes de archivos compatibles seleccionados mediante Git. Los comentarios como `ast-grep-ignore` pueden ocultar coincidencias. Cero llamadas significa que la búsqueda no encontró ninguna. Pueden quedar archivos sin analizar o llamadas que se resuelven en tiempo de ejecución. |
| `partial` | Solo se cuentan los lotes que terminaron correctamente. Los recuentos son mínimos. Comprueba los permisos y la codificación UTF-8 antes de repetir la búsqueda. |
| `unavailable` | Ambos recuentos son `null`. Comprueba el nombre, el acceso a Git, los permisos, la codificación UTF-8 y la instalación de ast-grep antes de reintentar. |

Con `partial` o `unavailable`, el comando devuelve un código distinto de cero. Conserva la salida JSON para explicar el problema. Si falta el informe o no puedes leerlo, deja el resultado como desconocido.

## Revisar los hooks después de actualizar

Ejecuta `ariki sync --check` después de actualizar Ariki. Compara los hooks con nombre de Git y los archivos de proyecto de Claude Code, Codex, Cursor y Antigravity con los registros que espera la versión instalada.

Ariki solo incluye grupos con al menos un registro reconocible. Si quitaste todos los hooks de un cliente, comprueba ese cliente aparte. La revisión no cubre los hooks clásicos de Git, los perfiles personales, la confianza ni la ejecución. No instala herramientas ni concede permisos. Para actualizar ramas usa `ariki wt sync`.

Para automatizar la revisión usa `ariki sync --check --json`. El esquema 1 incluye la versión instalada, los grupos revisados en `checked`, los cambios en `changes` y los grupos que requieren revisión en `unknown`.

Revisa también `not_detected`. Si falta un grupo completo, Ariki no puede saber si lo quitaste o nunca lo instalaste. Un archivo ilegible, mal formado o enlazado requiere revisión, aunque pertenezca a otro cliente. La revisión de Git incluye la configuración heredada y la del worktree. Si hay dudas, `unknown` tiene prioridad y `changes` conserva los registros faltantes en grupos con al menos un registro reconocible, incluso si el hook del agente está personalizado. En Git debe coincidir al menos un hook con nombre de forma exacta.

| Código | Estado | Qué hacer |
| --- | --- | --- |
| 0 | `current` | Los registros revisados coinciden. Consulta `checked` para conocer el alcance. |
| 1 | `pending` | Falta un registro. Revisa `id`, `path`, `scope`, `reason` y `next_action` antes de modificar el proyecto. |
| 2 | `unknown` | No hay registros reconocibles o algún grupo requiere revisión. Examina el proyecto y ejecuta `ariki doctor --hooks`. |

Si falta `git.ariki-index`, revisa primero quién administra los hooks del proyecto. Si ves una configuración personalizada, consérvala hasta entender por qué existe.

Usa `ariki ci --fresh --json --health-details` para ver los resultados y tiempos de la selección de base en Git, los controles de Kimün y el análisis progresivo de RuboCop. El campo opcional `health_checks` no cambia el veredicto. Omite `--health-details` al compartir informes con versiones anteriores de Ariki.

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

## Retomar el trabajo con un informe local

Al cambiar de sesión, comprueba si el informe todavía corresponde a tu rama y su destino. Elige una referencia local de confianza, por ejemplo la rama de destino de tu PR. Actualízala antes de comparar. Guarda el informe fuera del repositorio y conserva su ruta para la siguiente sesión.

```sh
private_dir=$(mktemp -d) || exit 1
ariki ci --base origin/main --fresh --strict --json > "$private_dir/ci.json"
ariki handoff --base origin/main --json < "$private_dir/ci.json"
```

El primer comando de Ariki ejecuta las pruebas. El segundo solo compara las revisiones. Acepta un único informe JSON de CI de esquema 1 de hasta 256 KiB con al menos un paso. Omite `--json` al comparar si prefieres leer el resultado en la terminal.

- **0** significa que ambas revisiones coinciden y el informe indica éxito. Revisa los pasos en caché y los controles omitidos.
- **1** indica que alguna revisión cambió o que el informe coincidente indica un fallo.
- **2** indica que faltan pruebas suficientes. Comprueba si hay cambios locales, una referencia ausente o un informe incompleto o inválido.

Usa un repositorio de confianza. La comparación no autentica el informe ni verifica herramientas, políticas, aprobaciones o despliegues. No la uses para autorizar una fusión. Repite la CI antes de tomar esa decisión.

## Knowledge

### Comparar una guía con una referencia revisada

Supón que mantienes una guía de errores en varios idiomas. Guarda esta tabla en `referencia.md` y copia el archivo a `guia.md`.

```md
| ID | Acción | Explicación |
|---|---|---|
| cache.miss | retry | Vuelve a intentarlo. |
| E-2 | stop | Detente y pide ayuda. |
```

```sh
ariki knowledge check --against referencia.md < guia.md
ariki knowledge check --against referencia.md --json < guia.md
```

Cambia `stop` por `retry` en la última fila de la guía. Ariki indica que la línea 4 difiere de la línea 4 de la referencia. Comprueba el comportamiento real antes de corregir el documento. Traducir solo la explicación o reordenar las filas conserva la coincidencia.

- Usa una referencia revisada en un directorio de confianza. El archivo debe ser regular y no puede ser un enlace simbólico. Ariki no busca contratos automáticamente.
- Cada entrada admite hasta 256 KiB en UTF-8. Usa la primera tabla de tres columnas con barras exteriores y una fila por ID. Evita comentarios HTML y bloques de código antes de la tabla. La primera línea vacía termina la tabla.
- Los dos primeros campos son sensibles a mayúsculas y minúsculas. Empieza con una letra o un dígito ASCII. Se admiten hasta 128 caracteres, con letras y dígitos ASCII y los símbolos `._:/+-`. Puedes usar comillas invertidas en el ID y negrita en el valor. La tercera columna requiere texto. Ariki no evalúa su significado.
- **0** indica coincidencia. **1** indica un valor distinto o un ID ausente, repetido o inesperado en la guía. **2** indica evidencia incompleta, por ejemplo un ID duplicado en la referencia.
- En JSON, `scope` es `reference_table`. Usa `line` para la guía y `reference_line` para la referencia. Los números empiezan en 1 y pueden ser nulos si falta la fila. El informe muestra hasta 25 diferencias, `total_findings` y `truncated`. Omite los textos, valores y rutas. Si el resultado es `incomplete`, consulta `source` y `reason`.

Este control opcional mide coherencia entre dos fuentes. Dos documentos pueden coincidir y estar equivocados. No ejecuta ejemplos ni modifica la configuración.

### Comprobar las reglas de Ariki sin una referencia externa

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
