---
title: CI local y tareas
description: Ejecuta toda la CI en tu máquina sobre HEAD con ariki ci, firma commits en GitHub y estandariza tareas con justfile.
---

`ariki ci` (o `just ci`) ejecuta los gates de salud del push, detección de secretos, `just lint`, `just test` y cualquier paso extra de `[ci] steps` en paralelo sobre `HEAD`.

```bash
ariki ci                   # ejecuta CI local sobre HEAD (reutiliza caché por árbol si no cambió)
ariki ci --fresh           # fuerza una ejecución limpia tras actualizar herramientas o dependencias
ariki ci --signoff         # establece el estado ariki/ci de HEAD en GitHub con gh
```

Usa `ariki ci --strict --json` en una copia limpia y de confianza. Si falta Kimün
o se habilitó el escaneo de secretos y falta Gitleaks, el paso figura como
`unavailable`. Sin otros fallos el informe indica `incomplete`. El comando local
conserva el código 0 en ese caso. Con `--strict` devuelve 1 y `--signoff` siempre
rechaza un informe incompleto. Una tarea exitosa solo acredita su código de salida.

La CI estricta y la firma exigen mediciones nuevas. Si un análisis aplicable no puede ejecutarse, el resultado de salud queda incompleto. El JSON indica en `skipped` los controles desactivados o sin configurar. Revisa esa lista para verificar el alcance.

Los campos del rango valen null cuando se desconoce el commit. El esquema JSON 1 incluye `base`, `head`, `status`, `policy` y `steps`. Un rechazo de
política previo al plan emite `failed` con pasos vacíos. Cada paso indica `name`,
`status` (`passed`, `failed` o `unavailable`), herramienta ausente en `tool`, segundos
y `cached`. El tiempo reutilizado corresponde a la ejecución original. Los extras usan
`ci.steps[0]` y siguientes para omitir los comandos y sus logs. Un fallo prevalece
sobre una omisión. Si falla la preparación, comprueba el código de salida y stderr.
Comprueba por separado los tests omitidos dentro del runner del proyecto.

Revisa cada paso con estado `unavailable` para identificar todas las herramientas
pendientes. Si Kimün falla y Trivy no puede analizar el proyecto, `health`
conserva el estado `failed` y `health.trivy` indica `unavailable`. Sin fallos,
`health` identifica la primera herramienta no disponible. Cada herramienta
restante tiene su propia fila con cero segundos porque `health` incluye el
tiempo total. Consulta los pasos por nombre y estado. Las tareas del proyecto
conservan sus índices.

## Cómo funciona la CI local

- **Política externa.** Con `--policy`, Ariki repite las verificaciones sobre el commit que superó la política. Si HEAD cambia antes de empezar, Ariki se detiene sin ejecutar comandos del proyecto.
- **Solo `HEAD`:** rechaza cambios sin confirmar para que lo que pasa y se firma sea exactamente el commit.
- **Caché.** Ariki puede reutilizar un resultado completo y satisfactorio para el mismo árbol, base, secuencia de pasos, configuración y escáneres instalados. Gitleaks vuelve a revisar el rango de commits. Una ejecución incompleta no guarda una nueva aprobación, por lo que lint y los tests pueden repetirse. Antes de comunicar un éxito, la CI vuelve a comprobar el árbol de trabajo, `.ariki.toml`, `.kimun.toml` y los metadatos de los escáneres. Si hay cambios, pide repetir los controles. Si un control falló, conserva su diagnóstico. En Unix, la caché sigue los cambios de permisos e identidad de los ejecutables en las rutas de búsqueda. Si un intermediario cambia de herramienta sin cambiar su propio archivo, usa la CI estricta para repetir los controles.
- **Firma en GitHub:** requiere `gh` y un `HEAD` publicado. La protección de rama puede exigir `ariki/ci`, dejando en la CI remota solo DCO, builds de lanzamiento y contribuciones externas.

## Tareas del proyecto con `just`

Cada proyecto define sus tareas en un `justfile`. Ariki y los agentes siempre llaman a `just lint`, `just test` y `just fmt` en lugar de adivinar comandos:

- `ariki init` genera un `justfile` para el ecosistema detectado (Rust, Rails, Node, Python con uv, Go, Elixir) si no existe.
- Un `justfile` existente solo se lee; `ariki init` informa qué recetas faltan.
- El resumen al inicio de sesión muestra tus recetas para que los agentes las usen directamente.

## Qué control de salud falló

Usa `ariki ci --fresh --json --health-details` para ver los resultados y tiempos de la selección de base en Git, los controles de Kimün y el análisis progresivo de RuboCop. El campo opcional `health_checks` no cambia el veredicto. Omite `--health-details` al compartir informes con versiones anteriores de Ariki.

Cada fila identifica el proveedor (`provider`), el control (`check`), su resultado (`status`) y el tiempo transcurrido (`duration_ms`). Por ejemplo, si falla `progressive_lint` y pasa `score`, revisa primero las alertas de RuboCop. Un fallo también puede deberse a la preparación o a la herramienta. El informe no atribuye causas ni versiones.

Los tiempos forman parte de `health`. Evita sumarlos de nuevo. Solo se detallan los controles de Kimün sobre puntuación, duplicación, infraestructura, referencias y contexto de documentación, la evaluación progresiva de archivos y el lint progresivo de Ruby cuando corresponden. Los controles reutilizados desde la caché no generan filas nuevas. Una lista vacía no prueba que se haya analizado el código. Comprueba `steps`, `skipped` y el resultado general. Si la política detiene la ejecución antes de la CI, no hay detalles.

Cada fila describe la ejecución de un control. Por ejemplo, `progressive_files` puede comparar dos árboles aunque ninguna función modificada necesite correcciones. Cuando Kimün necesita un ancestro común para controles progresivos, busca la fila de Git `comparison_base`. Si falla, descarga la rama de destino y suficiente historial para identificar una única base común. La CI falla y omite las filas de Kimün medidas contra la rama de destino como alternativa. Los tiempos excluyen el análisis informativo de impacto.
