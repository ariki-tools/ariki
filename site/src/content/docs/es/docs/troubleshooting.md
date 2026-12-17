---
title: Solución de problemas
description: Problemas frecuentes con hooks de Git, confianza de agentes, stage parcial, monorepos y linters duplicados.
---

## Los hooks no corren

Ejecuta `ariki doctor` para revisar la configuración y `git hook list pre-commit` para ver qué ejecutará Git. Los hooks con nombre requieren Git 2.54+; en versiones anteriores Ariki escribe hooks clásicos sin sobrescribir los existentes. En Codex, confía en los hooks con `/hooks`.

## Git avisa que no puede acceder a una carpeta temporal

Ejecuta `git status --porcelain` en la misma terminal o sesión del agente. Si Git termina correctamente y no muestra rutas, el aviso por sí solo no debería bloquear la revisión desde Ariki 0.5.2. Comprueba la versión con `ariki --version` y vuelve a ejecutar `ariki guide`.

Si Git falla, revisa el error y los permisos de la sesión para acceder al repositorio y a la carpeta temporal. Repite el comando de Git antes de volver a ejecutar Ariki.

## Falló una revisión — ¿qué hago ahora?

Lee el archivo y la regla reportada, reproduce en local con `ariki check --stage`, corrige el problema, prepara el cambio y reintenta. Si falta una herramienta, consulta `ariki doctor` y `ariki setup`.

## ¿La documentación sigue coincidiendo con el código?

Kimün verifica enlaces muertos y presupuesto de contexto de agentes:

```bash
km docs refs --fail-on-dead
km docs context --max-tokens 12000
```

Activa `stale_docs = true` en `[gate]` para exigir actualizaciones de guías junto al código vinculado y usa `km docs stale` para revisar deuda anterior.

## Solo una parte de un archivo está en stage

La salud del código mide exactamente el contenido en stage, mientras algunos linters leen la copia de trabajo en disco (Ariki lo indica).

## Monorepos con varios lenguajes

Usa `km impact --since-ref origin/main --affected` para listar solo los proyectos afectados por un diff y filtrar tus pruebas.

## Kimün no puntúa uno de mis lenguajes

Ejecuta `km loc` para ver qué lenguajes lee Kimün. Los archivos no cubiertos no fallan los gates de salud; sus linters, escaneo de secretos y pruebas siguen corriendo.

## Mi proyecto ya hace lint en pre-commit

No hace falta configurar nada: al hacer commit Ariki inspecciona `.pre-commit-config.yaml`, lefthook, husky, lint-staged y simple-git-hooks y omite automáticamente herramientas duplicadas. Pon `checks.skip_duplicates = false` si deseas correrlas dos veces.
