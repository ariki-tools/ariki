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

Añade `--json` para obtener los mismos campos que con `ariki stats --json`. Sin `--current-checkout`, el informe incluye todo el historial local del período elegido.

Ariki compara la ruta raíz de la copia con la ruta guardada en cada registro antes de contar eventos y reglas, calcular la latencia y sumar el gasto de las sesiones. Solo incluye coincidencias exactas. Otro clon o worktree tiene una ruta distinta, aunque el nombre coincida. Si Ariki no puede determinar la raíz de Git, el comando con el filtro falla sin mostrar el historial global.

- Si mueves la copia, su historial anterior queda asociado a la ruta original. Si reutilizas esa ruta, puedes ver actividad previa.
- El gasto de cada sesión se atribuye a la ruta registrada y se selecciona por la fecha de la última actualización. Si la sesión cambió de carpeta, puede incluir trabajo de otros proyectos.
- Varios bloqueos pueden ser reintentos de la misma acción. Un informe vacío no demuestra que los hooks nunca se ejecutaron.

## Aprobaciones de comandos de Git

[Aprobar comandos locales de Git](/es/docs/troubleshooting/#revisar-una-alerta-de-git-lfs) escribe un archivo por checkout en `~/.ariki-command-approvals/`. El archivo contiene una huella SHA-256, sin el texto de los comandos, URLs ni rutas del proyecto. Ariki ignora las aprobaciones si esa carpeta es un enlace, pertenece a otro usuario o permite acceso al grupo o a otros. `ariki doctor --hooks --forget-commands` borra el archivo del checkout actual.

## Analítica del sitio web

Este sitio usa Cloudflare Web Analytics para medir visitas y tiempos de carga mediante `/cdn-cgi/rum`. El script del sitio nunca lee registros locales de la CLI. Consulta [qué datos recopila Cloudflare](https://developers.cloudflare.com/web-analytics/data-metrics/data-origin-and-collection/).
