---
title: Documentación al día
description: Detecta guías desactualizadas junto a los cambios de código con gate.stale_docs.
---

El código crece rápido mientras la documentación suele quedarse atrás. Activa `stale_docs = true` bajo `[gate]` en `.ariki.toml` para avisar cuando un cambio modifica código documentado sin actualizar su guía vinculada.

## Vincular una guía con el código

Agrega frontmatter YAML al inicio de cualquier guía en Markdown:

```yaml
---
covers:
  - src/calculator.rs
---
```

Kimün también reconoce enlaces Markdown y referencias de ruta. Las correlaciones históricas por sí solas nunca bloquean un cambio.

## Flujo diario

1. Edita `src/calculator.rs` y ejecuta `ariki check`.
2. Actualiza la guía señalada para que sus ejemplos e instrucciones coincidan con el código.
3. Prepara ambos archivos con `git add` y ejecuta `ariki check --stage`.

Para revisar deuda documental anterior de forma separada, ejecuta `km docs stale`.
