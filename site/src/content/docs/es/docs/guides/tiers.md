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

## Cuándo se reinicia el contador de Stop

Ariki puede bloquear tres intentos consecutivos de cerrar una sesión si los cambios siguen sin pasar los controles. En el cuarto intento, el agente puede terminar con problemas pendientes. Mantén controles de CI independientes. Las alertas sobre hooks de Git tienen un contador aparte.

Stop compara con el estado inicial de la sesión solo los archivos que aún tienen cambios sin confirmar. Incluye los archivos sin seguimiento que Git no ignora. Si no detecta diferencias, reinicia el contador. Las ediciones posteriores en la misma sesión pueden provocar hasta tres bloqueos más.

Un commit o la restauración de archivos a `HEAD` pueden dejar la lista vacía, incluso si la sesión empezó con cambios sin confirmar. El reinicio no demuestra que se haya recuperado el estado original ni que los controles hayan pasado.

## Cómo evalúa el gate de stage

Al confirmar cambios, Ariki compara los archivos en stage contra `HEAD`:

- Un **archivo modificado** falla si empeora más de `commit_tolerance` y termina por debajo del puntaje del proyecto.
- Un **archivo nuevo** falla si cae por debajo del puntaje del proyecto más allá de `commit_tolerance`.
- Una **función** falla si supera `cognitive_max` (15 por defecto) o crece estando ya por encima.

:::caution[Stage parcial]
La salud mide exactamente el contenido en stage, mientras algunos linters leen el archivo completo del disco. Compara `git diff` con `git diff --cached` cuando preparas solo parte de un archivo.

Si activas `progressive_lint = ["rubocop"]`, Ariki envía a RuboCop el contenido preparado para el commit, aunque el archivo local ya tenga otras modificaciones.
:::
