---
title: Datos y privacidad
description: Qué guarda Ariki en local, cómo funciona OpenTelemetry y qué recopila este sitio web.
---

## Telemetría local de la CLI

Ariki guarda los eventos locales en `~/.local/share/ariki/ariki.db` de forma predeterminada. Para dejar de registrar eventos de un proyecto, configura `enabled = false` en la sección `[telemetry]` de `.ariki.toml`.

### Cómo proteger el historial

Ejecuta `ariki stats` para actualizar la base de telemetría local. Ariki crea las bases con permisos exclusivos para su propietario (0600) y restringe las anteriores cuando puede verificar que son de Ariki. Si el almacenamiento es inseguro, los hooks mantienen sus decisiones y el historial puede quedar incompleto.

En macOS y Linux, usa una ruta absoluta fuera del repositorio. Si cambias `ARIKI_DATA_DIR`, elige una carpeta propia sin enlaces ni permisos de escritura para otros usuarios. Ariki crea directorios nuevos con modo 0700. Los permisos POSIX no garantizan que las listas de control de acceso o las copias de seguridad sean privadas.

La actualización conserva las filas de bases reconocidas con modo 0644, 0640 o 0604. La consulta de actividad de `ariki doctor --hooks` no cambia permisos. Si faltan datos, ejecuta `ariki stats` y revisa el propietario, los enlaces y los permisos de la base y sus archivos auxiliares. No borres los archivos de SQLite.

La primera escritura también puede actualizar permisos. Ariki comprueba que la base tenga el esquema esperado, un solo enlace y tu usuario como propietario. Si quedan archivos de diario, WAL o SHM con permisos amplios, cierra los procesos que usan Ariki y revisa esos archivos antes de reintentar. Ariki conserva sus permisos.

Los hooks y la línea de estado esperan hasta 25 ms por cada espera de bloqueo de SQLite. Si el bloqueo continúa, Ariki omite la muestra y mantiene la decisión original. Este límite solo se aplica a la espera por un bloqueo. Una muestra ausente no permite saber si el control se ejecutó.

- Los eventos recientes omiten comandos shell crudos y mensajes de error de Git en SQLite, conservando rutas de repositorio, IDs de sesión, tiempos e identificadores de regla.
- Protege `~/.local/share/ariki/ariki.db` y revisa tu configuración antes de compartir registros.
- Los revisores externos, comandos del proyecto y exportadores OTel pueden enviar datos a servicios externos que configures.

```bash
ariki stats --days 30
ariki stats --json | jq '.rules'
sqlite3 ~/.local/share/ariki/ariki.db "select rule, count(*) from events group by rule"
```

Para enviar la telemetría de agentes a un backend de OpenTelemetry (Langfuse, Grafana, Honeycomb, etc.), ejecuta `ariki otel` para imprimir los ajustes de Claude Code y Codex.

### Actividad de una copia de trabajo

Desde cualquier carpeta de la copia de trabajo de Git, ejecuta lo siguiente.

```bash
ariki stats --current-checkout --days 7
```

Añade `--json` para obtener los mismos campos que con `ariki stats --json`. Sin filtros de copia, el informe incluye todo el historial local del período elegido.

Ariki compara la ruta raíz de la copia con la ruta guardada en cada registro antes de contar eventos y reglas, calcular la latencia y sumar el gasto de las sesiones. Solo incluye coincidencias exactas. Otro clon o worktree tiene una ruta distinta, aunque el nombre coincida. Si Ariki no puede determinar la raíz de Git, el comando con el filtro falla sin mostrar el historial global.

- Si mueves la copia, su historial anterior queda asociado a la ruta original. Si reutilizas esa ruta, puedes ver actividad previa.
- El gasto de cada sesión se atribuye a la ruta registrada y se selecciona por la fecha de la última actualización. Si la sesión cambió de carpeta, puede incluir trabajo de otros proyectos.
- Varios bloqueos pueden ser reintentos de la misma acción. Un informe vacío no demuestra que los hooks nunca se ejecutaron.

### Comparar copias de trabajo

Para revisar la latencia de dos copias, ejecuta este comando desde la raíz de la primera. Sustituye `../ejemplo` por la raíz de la segunda.

```bash
ariki stats --checkout uno=. --checkout dos=../ejemplo --days 7 --json
```

Usa una o varias opciones `--checkout ALIAS=RUTA` sin combinarlas con `--current-checkout`. Omite `--json` para leer un resumen de texto. El período predeterminado es de siete días. Cada ruta UTF-8 absoluta o relativa debe identificar la raíz de una copia de trabajo de Git existente. Dos rutas que apuntan a la misma raíz cuentan como duplicadas. Usa raíces y alias únicos. Cada alias comienza con una letra ASCII y admite hasta 32 bytes en total. Después de la primera letra puedes usar letras ASCII, dígitos, `_` y `-`. Elige alias públicos. El informe muestra los alias y omite rutas, identificadores de sesión y gastos.

El JSON incluye `schema_version` (1), `days` y una lista `checkouts`. Por cada `alias`, compara el total `events`, su origen (`git_events`, `agent_events`, `other_events`) y los recuentos de `decisions` (`allow`, `ask`, `deny`, `block`, `ok`, `fail`, `skip`, `gave_up`, `other`).

En `duration_ms`, revisa primero `n`. Solo cuentan las duraciones enteras positivas en milisegundos. Los percentiles 50 y 95 (`p50`, `p95`) son `null` sin muestras válidas. Una copia con pocos eventos lentos puede mostrar un percentil 95 alto. Comprueba el tamaño de la muestra y qué tipos de eventos se registraron antes de investigar una diferencia.

Si falta la base de datos, el comando devuelve un error de almacenamiento sin crearla. Con una base existente y sin filas coincidentes verás cero eventos. Un historial vacío no demuestra falta de uso. Ariki compara rutas. Un cambio de nombre puede separar el historial y una ruta reutilizada puede incluir actividad anterior.

La comparación con `--checkout` requiere el formato de diario de reversión que usa Ariki. Rechaza las bases en modo WAL (registro anticipado de escritura) porque incluso una lectura puede crear archivos auxiliares de SQLite (`-wal` y `-shm`). Conserva esos archivos intactos. Comprueba qué base de datos usa Ariki antes de reintentar.

Para investigar una relación, ejecuta `ariki graph callers NOMBRE` en cada copia y revisa las llamadas. Usa `ariki graph impact --base REF` para examinar el efecto de un cambio frente a una referencia de Git. El informe de actividad no vincula automáticamente símbolos ni repositorios.

### Resultados de los hooks de Git

¿Los fallos aparecieron al revisar el mensaje del commit o antes del push? Desde la raíz de Git, ejecuta este comando y busca `fail` en cada hook.

```bash
ariki stats --git-phases --checkout uno=. --days 7 --json
```

Omite `--json` para leer el informe en texto. Repite `--checkout` para comparar raíces con las mismas reglas de alias públicos indicadas arriba. Ariki lee eventos locales ya registrados con `git` como agente. Ejecutar `ariki push-check` directamente no añade eventos a este informe.

Para repetir el período, pasa a `--until` el valor de `until` del informe. Admite un número entero de segundos Unix entre 0 y 253402300799. Por defecto usa el segundo actual sin decimales. `--days` admite enteros positivos y vale 7 por defecto. El período incluye `since` y excluye `until`. Para consultar la semana anterior, usa el valor de `since` de la primera semana como nuevo `--until`.

El JSON contiene `schema_version` (1), `since`, `until`, `days` y `checkouts`. Cada entrada incluye un `alias`, el total `git_events` y cuatro grupos en `git_by_event`:

- `pre-commit`, `commit-msg` y `pre-push` cuentan los eventos de cada hook.
- `other` agrupa los demás eventos de Git.
- Cada grupo cuenta `ok`, `fail` y `unknown`. Al comparar fallos, mantén separados los resultados desconocidos.

Dos fallos pueden ser reintentos de una misma acción. Consulta el diagnóstico original para conocer la causa y verifica en Git si se completó el commit o el push. Un cero indica que no hay registros coincidentes en ese período.

## Aprobaciones de comandos de Git

[Aprobar comandos locales de Git](/es/docs/troubleshooting/#revisar-una-alerta-de-git-lfs) escribe un archivo por checkout en `~/.ariki-command-approvals/`. El archivo contiene una huella SHA-256, sin el texto de los comandos, URLs ni rutas del proyecto. Ariki ignora las aprobaciones si esa carpeta es un enlace, pertenece a otro usuario o permite acceso al grupo o a otros. `ariki doctor --hooks --forget-commands` borra el archivo del checkout actual.

## Analítica del sitio web

Este sitio usa Cloudflare Web Analytics para medir visitas y tiempos de carga mediante `/cdn-cgi/rum`. El script del sitio nunca lee registros locales de la CLI. Consulta [qué datos recopila Cloudflare](https://developers.cloudflare.com/web-analytics/data-metrics/data-origin-and-collection/).
