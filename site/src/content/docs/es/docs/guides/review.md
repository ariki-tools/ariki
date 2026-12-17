---
title: Revisión por riesgo
description: Usa tokens de revisión solo donde el análisis estático no llega, enrutando cada diff según un puntaje de 0 a 100.
---

`ariki review` (y el hook `pre-push` cuando `review.mode = "auto"`) calcula un puntaje de riesgo de `0` a `100` antes de invocar modelos:

- **Tamaño y dispersión:** 1 punto cada 20 líneas cambiadas (hasta 30); 1,5 por archivo (hasta 15).
- **Rutas sensibles y lockfiles:** +25 si toca auth, criptografía, secretos, migraciones, infraestructura, CI o pagos; +10 si cambia un lockfile.
- **Impacto y caída de salud:** +3 por llamador sin pruebas (`km impact`, hasta 15); +2 por llamada huérfana (`ariki graph impact`, hasta 15); +5 por cada punto de salud perdido (hasta 15).

## Enrutamiento por riesgo

| Puntaje de riesgo | Acción |
|---|---|
| `< risk_fast` (25) | Solo gates estáticos — cero tokens gastados |
| `< risk_deep` (60) | Un agente configurado con su modelo rápido |
| `≥ risk_deep` (60) | Todos los agentes configurados (`claude`, `codex`, `agy`, `cursor`) en paralelo con modelos profundos |

Cada revisor corre en modo headless y solo lectura con el mismo prompt. Los hallazgos de severidad `block_on` (por defecto `critical`) bloquean el push. Las respuestas se guardan en `.git/ariki/reviews/`.

```bash
ariki review --base origin/main
ariki review --tier panel --agents claude,codex
```
