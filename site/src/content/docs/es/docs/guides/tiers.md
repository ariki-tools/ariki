---
title: Niveles de revisión
description: Los controles más rápidos y acotados corren primero para mantener la calidad alta sin frenar tu ritmo.
---

Ariki divide las revisiones en niveles para darte respuesta instantánea al editar y verificación completa antes de compartir.

| Nivel | Cuándo | Qué corre | Tiempo típico |
|---|---|---|---|
| **0 · edición** | El agente escribe un archivo | Formateador del proyecto (sin gastar tokens), linters del lenguaje, complejidad cognitiva > 15 y reglas ast-grep en líneas agregadas | ~25 ms + linter |
| **1 · cambio** | El agente termina (hook Stop) | Cambios de la sesión contra HEAD: linters, secretos, salud por archivo/función y llamadas huérfanas (grafo de código) | < 1 s |
| **1 · stage** | `git commit` | **Solo el stage**, contra HEAD | < 1 s |
| **2 · push** | `git push` | Archivos cambiados contra la base, nota mínima, duplicación, infraestructura, enlaces muertos, presupuesto de contexto, impacto y tus comandos lint/test | segundos |
| **3 · revisión** | Push (según riesgo) | Revisión agéntica headless: ninguna, un modelo rápido o un panel de proveedores en paralelo | 0 – minutos |
| **4 · CI** | `ariki ci` | Nivel de push y pruebas en paralelo sobre HEAD, en caché por árbol; `--signoff` firma el commit en GitHub | segundos |

## Cómo evalúa el gate de stage

Al confirmar cambios, Ariki compara los archivos en stage contra `HEAD`:

- Un **archivo modificado** falla si empeora más de `commit_tolerance` y termina por debajo del puntaje del proyecto.
- Un **archivo nuevo** falla si cae por debajo del puntaje del proyecto más allá de `commit_tolerance`.
- Una **función** falla si supera `cognitive_max` (15 por defecto) o crece estando ya por encima.

Durante un merge, el control del commit solo evalúa los archivos que difieren de ambos lados. El análisis de secretos sigue revisando todo el stage. Un push que trae commits nuevos de la rama predeterminada de `origin` se mide desde el punto donde tu rama se une ahora con ella.

:::caution[Stage parcial]
La salud mide exactamente el contenido en stage, mientras algunos linters leen el archivo completo del disco. Compara `git diff` con `git diff --cached` cuando preparas solo parte de un archivo.

Si activas `progressive_lint = ["rubocop"]`, Ariki envía a RuboCop el contenido preparado para el commit, aunque el archivo local ya tenga otras modificaciones.
:::
