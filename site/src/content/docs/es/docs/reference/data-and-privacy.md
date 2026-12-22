---
title: Datos y privacidad
description: Qué guarda Ariki en local, cómo funciona OpenTelemetry y qué recopila este sitio web.
---

## Telemetría local de la CLI

Cada hook, gate y revisión se registra en una base SQLite local en `~/.local/share/ariki/ariki.db`. Nada sale de tu máquina salvo que configures explícitamente un exportador o revisores externos.

- Los eventos recientes omiten comandos shell crudos y mensajes de error de Git en SQLite, conservando rutas de repositorio, IDs de sesión, tiempos e identificadores de regla.
- Protege `~/.local/share/ariki/ariki.db` y revisa tu configuración antes de compartir registros.
- Los revisores externos, comandos del proyecto y exportadores OTel pueden enviar datos a servicios externos que configures.

```bash
ariki stats --days 30
ariki stats --json | jq '.rules'
sqlite3 ~/.local/share/ariki/ariki.db "select rule, count(*) from events group by rule"
```

Para enviar la telemetría de agentes a un backend de OpenTelemetry (Langfuse, Grafana, Honeycomb, etc.), ejecuta `ariki otel` para imprimir los ajustes de Claude Code y Codex.

## Aprobaciones de comandos de Git

[Aprobar comandos locales de Git](/es/docs/troubleshooting/#revisar-una-alerta-de-git-lfs) escribe un archivo por checkout en `~/.ariki-command-approvals/`. El archivo contiene una huella SHA-256, sin el texto de los comandos, URLs ni rutas del proyecto. Ariki ignora las aprobaciones si esa carpeta es un enlace, pertenece a otro usuario o permite acceso al grupo o a otros. `ariki doctor --hooks --forget-commands` borra el archivo del checkout actual.

## Analítica del sitio web

Este sitio usa Cloudflare Web Analytics para medir visitas y tiempos de carga mediante `/cdn-cgi/rum`. El script del sitio nunca lee registros locales de la CLI. Consulta [qué datos recopila Cloudflare](https://developers.cloudflare.com/web-analytics/data-metrics/data-origin-and-collection/).
