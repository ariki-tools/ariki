---
title: Historial de cambios
description: Historial completo de versiones de Ariki desde el primer lanzamiento público hasta la versión actual.
---

Todos los lanzamientos relevantes de Ariki, siguiendo [Keep a Changelog](https://keepachangelog.com) y [Semantic Versioning](https://semver.org). Consulta también [`CHANGELOG.md`](https://github.com/ariki-tools/ariki/blob/main/CHANGELOG.md) y [GitHub Releases](https://github.com/ariki-tools/ariki/releases).

## 0.30.0 · Elige el siguiente paso según tu tarea

Usa `ariki guide --task history` para consultar cómo revisar la actividad de esta copia. También puedes retomar el trabajo, revisar hooks o explorar el impacto de un cambio. Con `--json`, un agente recibe la sugerencia sin ejecutar el comando recomendado. [Ver las tareas](/es/docs/reference/commands/#elegir-el-siguiente-paso).

`ariki guide` ahora detecta archivos sin rastrear y cambios en submódulos aunque los ajustes de Git suelan ocultarlos. Esto puede cambiar la sugerencia. Las reglas de exclusión de Git siguen vigentes.

Antes de usar `ariki wt clean`, ejecuta `ariki wt clean --dry-run`. Ariki conserva el worktree si Git emite advertencias al listar archivos o si hay marcas del índice como `assume-unchanged` o `skip-worktree` que pueden ocultar cambios locales. Esto incluye los checkouts parciales con entradas omitidas. Revisa esos archivos por separado. Ariki mantiene las marcas intactas.

## 0.29.0 · Limpia worktrees sin perder archivos locales

`ariki wt clean` ahora conserva un worktree si un proceso trabaja dentro o si Git ignora allí archivos que no existen en otro lugar, como `.env` o una base de datos local. El informe nombra el proceso o los archivos. Las carpetas que una herramienta vuelve a crear, como `node_modules` y `target`, se eliminan igual, y también las copias exactas de archivos de la copia principal. Agrega nombres o rutas con `worktree.also_regenerable`. Si Ariki no puede listar los procesos o los archivos ignorados, el worktree se queda. [Qué conserva clean](/es/docs/guides/worktrees/#qué-conserva-clean).

Antes de eliminar la carpeta, Ariki vuelve a comprobar el worktree. Git solo puede eliminar la rama si conserva el commit revisado. Un commit posterior protege la rama aunque la carpeta ya se haya eliminado. Ni la vista previa ni la limpieza purgan registros de worktrees ausentes. Un enlace simbólico no demuestra que exista otra copia de un archivo ignorado.

## 0.28.0 · Identifica qué hooks de Git registraron fallos

Añade `--git-phases` a `ariki stats --checkout ALIAS=RUTA` para agrupar los resultados locales por hook de Git. Usa `--until` con una marca de tiempo Unix para repetir el período. El informe lee eventos existentes. Los demás informes de actividad siguen igual. [Cómo interpretar los totales](/es/docs/reference/data-and-privacy/#resultados-de-los-hooks-de-git).

## 0.27.0 · Comprueba qué parte de la búsqueda de llamadas se ejecutó

`ariki graph callers NOMBRE` indica posibles llamadas y advierte de nombres compartidos. Añade `--json` para ver los totales y el estado de los lotes. Las búsquedas parciales o no disponibles devuelven un código de salida distinto de cero. Si usas un script, comprueba el estado antes de interpretar un cero. Solo cambia la búsqueda de llamadas. El análisis de impacto, los hooks y el historial local mantienen su comportamiento. [Cómo leer los resultados](/es/docs/reference/commands/#comprobar-una-búsqueda-de-llamadas).

## 0.26.0 · Compara la actividad de varias copias de trabajo

Repite `--checkout ALIAS=RUTA` en `ariki stats` para ver eventos, decisiones y latencia por alias. Usa `--days` para elegir el período y `--json` para obtener datos estructurados. El informe omite rutas, identificadores de sesión y gastos. Elige alias que puedas compartir. [Cómo leer la comparación](/es/docs/reference/data-and-privacy/#comparar-copias-de-trabajo).

## 0.25.1 · Encuentra las líneas que activaron el bloqueo

Cuando el control progresivo encuentra líneas añadidas dentro de un bloque duplicado, Ariki muestra la ruta, el rango del bloque y el primer tramo donde coinciden. [Cómo revisar las coincidencias](/es/docs/reference/configuration/#duplicación-progresiva). Las reglas siguen iguales.

## 0.25.0 · Consulta la actividad de una copia de trabajo

Usa `ariki stats --current-checkout --days 7` para consultar una sola copia de trabajo, incluso si tienes varias del mismo proyecto. [Cómo interpretar los datos](/es/docs/reference/data-and-privacy/#actividad-de-una-copia-de-trabajo).

La [portada](/es/#dogfood) compara 30 versiones de Ariki. Consulta los datos, abre cada commit o repite la medición con Kimün.

## 0.24.1 · Cuándo se reinicia el contador de Stop

Stop ahora reinicia el contador si no detecta diferencias respecto al inicio de la sesión entre los archivos con cambios sin confirmar. Esto puede ocurrir tras un commit o al restaurar archivos a `HEAD`. Las ediciones posteriores pueden provocar hasta tres bloqueos consecutivos en la misma sesión.

## 0.24.0 · Qué control de salud falló

Usa `ariki ci --fresh --json --health-details` para ver los resultados y tiempos de la selección de base en Git, los controles de Kimün y el análisis progresivo de RuboCop. El campo opcional `health_checks` no cambia el veredicto. Omite `--health-details` al compartir informes con versiones anteriores de Ariki.

## 0.23.1 · Permisos privados para la telemetría local

Ejecuta `ariki stats` para actualizar la base de telemetría local. Ariki crea las bases con permisos exclusivos para su propietario (0600) y restringe las anteriores cuando puede verificar que son de Ariki. Si el almacenamiento es inseguro, los hooks mantienen sus decisiones y el historial puede quedar incompleto.

Los hooks y la línea de estado esperan hasta 25 ms por cada espera de bloqueo de SQLite. Si el bloqueo continúa, Ariki omite la muestra y mantiene la decisión original. Este límite solo se aplica a la espera por un bloqueo. Una muestra ausente no permite saber si el control se ejecutó.

## 0.23.0 · Comprueba un informe de CI al retomar el trabajo

Usa `ariki handoff --base origin/main` con un informe local de CI por la entrada estándar. La coincidencia solo compara revisiones de Git. Repite las pruebas antes de confiar en el resultado.

## 0.22.0 · Elige herramientas según los archivos del proyecto

Revisa `ariki setup` antes de instalar. Los archivos JSON y YAML genéricos por sí solos ya no sugieren Biome ni Actionlint. Si falta una herramienta, revisa la configuración del paquete y las versiones fijadas. Un plan incompleto devuelve un error. Con `--yes`, Ariki puede instalar herramientas para otras carpetas. Verifica por separado el lint de la raíz.

## 0.21.0 · Consulta el límite de tiempo de cada hook de Codex

Con `ariki doctor --hooks --codex-inventory-stdin` puedes ver el tiempo límite de cada hook de Ariki en su archivo local. Si falta o no es válido, verás `unknown`. Revisa el evento en Codex antes de atribuir un fallo al tiempo de espera.

## 0.20.0 · Revisa los hooks después de actualizar

Usa `ariki sync --check` para detectar registros faltantes sin modificar el proyecto. Con `--json`, revisa `checked` y `not_detected` para conocer el alcance. El código 2 indica que falta evidencia.

## 0.19.1 · Archivos excluidos en Biome

Ariki avisa si Biome 2 excluye todo un lote de archivos. Los errores en archivos incluidos siguen bloqueando el cambio. Si no se analizó ningún archivo, también bloquean los archivos ausentes o demasiado grandes.

## 0.19.0 · Comparar tablas de un proyecto

Usa `ariki knowledge check --against referencia.md < guia.md` para detectar diferencias entre los identificadores y valores de dos tablas. Puedes traducir las explicaciones y reordenar las filas. [Comparar tablas de un proyecto](https://ariki.tools/es/docs/reference/commands/#knowledge)

## 0.18.0 · Comprobar la tabla de reglas

Usa `ariki knowledge check < reglas.md` para comparar la primera tabla con las decisiones de la versión instalada. Revisa los ejemplos por separado. [Comprobar la tabla de reglas](https://ariki.tools/es/docs/reference/commands/#knowledge)

## 0.17.0 · Decisiones del guard

Usa `ariki explain guard.extra-deny` para entender un bloqueo. `ariki guard --json "CMD"` evalúa el comando sin ejecutarlo y propone el siguiente paso sin mostrar el patrón del proyecto. [Decisiones del guard](https://ariki.tools/es/docs/reference/guard-rules/)

Los errores de configuración pueden identificar una línea o un ajuste sin repetir líneas del archivo ni valores rechazados.

## 0.16.1 · Tiempos de los gates de Git

Los gates de Git ahora registran cuánto tardan, así que `ariki stats` muestra tiempos p50 y p95 reales para `git:pre-commit`, `git:commit-msg` y `git:pre-push`. El de un push incluye su revisión. Antes esas filas guardaban 0. Las ejecuciones anteriores a la actualización se siguen contando, pero ya no bajan los tiempos.

## 0.16.0 · Atribución de agentes

Por defecto, `ariki init` pide omitir créditos automáticos de IA en commits y descripciones de PR o MR. Conserva las firmas y los créditos humanos. [`agent_attribution`](https://ariki.tools/es/docs/reference/configuration/#firmas-de-ia)

## 0.15.1 · Evidencia de CI y compatibilidad con Git

Los controles progresivos de complejidad y mantenibilidad ya funcionan en clones completos con Git anterior a 2.45. El ajuste `remote.origin.promisor=false` por sí solo ya no hace que un clon completo se trate como parcial. Si falta un árbol de Git para un control progresivo, Ariki detiene la comparación. En un clon parcial, descarga los objetos necesarios antes de reintentar.

`ariki ci` informa de todos los escáneres no disponibles, incluso cuando falla otro control de salud. El informe en texto y el JSON conservan el fallo y las herramientas pendientes. El esquema JSON 1 conserva los campos existentes. Busca los pasos por nombre y estado porque las filas de diagnóstico pueden desplazar otros controles.

La CI local marca los comandos de lint y tests en blanco como `not_configured`. Si una entrada de `ci.steps` está en blanco, el control falla e identifica su posición. El push y doctor también avisan si faltan tests para scripts `.sh` y `.bash` versionados. Si falla una entrada vacía de `ci.steps`, configura el comando o elimina esa entrada.

## 0.15.0 · Cola local de pruebas

Comparte los cupos de pruebas entre terminales y proyectos en macOS y Linux. Solo participan los comandos que ejecutes con `ariki run --resource tests --`. [Configura la cola](https://ariki.tools/es/docs/reference/commands/#cola-de-pruebas).

## 0.14.0 · Observación opcional para clientes de Codex

El ejemplo de Node.js consulta el inventario de hooks y empareja los eventos de un hilo de Codex App Server. No cambia la configuración del cliente.

`progressive_duplication` ya funciona en clones completos con versiones de Git anteriores a 2.45, como la 2.43 de Ubuntu 24.04. Antes fallaba con `Cannot read committed files`. Un clon parcial sigue requiriendo Git 2.45 y ahora Ariki lo indica.

Los clones superficiales, el checkout predeterminado de GitHub Actions, ya no hacen fallar el control de documentación ni pierden resultados de salud y riesgo. Ariki ahora lee los resultados de Kimün separados de sus advertencias. Cuando Kimün informa un error y también emite métricas, el control muestra la causa del bloqueo.

`ariki ci` local ya no reutiliza un resultado aprobado si cambia la configuración efectiva, `.kimun.toml` o los metadatos observados de un escáner. Si cambia la herramienta detrás de un intermediario estable, usa la CI estricta. Antes, los ajustes fuera de Git, como un `.ariki.toml` ignorado, podían dar por válidas reglas más estrictas. Después de actualizar, la primera ejecución será completa.

Ahora Ariki avisa cuando un push no ejecuta tests. Si el repositorio tiene código y `test` está vacío en `[checks]`, el control de push y `ariki doctor` indican qué opción falta y sugieren un comando si lo detectan. El aviso nunca bloquea el push. En repositorios de documentación no aparece.

## 0.13.0 · Diagnóstico de fallos de hooks

Detecta comandos repetidos en Claude Code y Codex. Distingue fallos de bloqueos en eventos de Codex sin ejecutar hooks.

Con un cliente de Codex App Server, activa `ariki doctor --hooks --codex-stream-stdin` para recibir diagnósticos durante una sesión. El cliente debe enviar los eventos. Ariki no se conecta a una terminal existente ni recupera el historial.

## 0.12.0 · Calidad progresiva del proyecto

Activa por separado los controles de nota, complejidad y mantenibilidad para impedir que crezca la deuda heredada. La CI y el control de push usan el ancestro común. Los controles nuevos requieren mediciones recientes y se mantienen desactivados por defecto.

## 0.11.0 · Diagnóstico e instalación de hooks

`ariki init` añade los comandos de Ariki que faltan, conserva el orden, los filtros y los tiempos de espera existentes e indica qué eventos tienen ajustes personalizados o duplicados. Antes de escribir los archivos del proyecto, detiene la instalación si detecta JSON inválido, enlaces simbólicos en el archivo de hooks o su directorio inmediato, o comandos ambiguos como `$HOME/bin/ariki hook codex stop`. Revisa el archivo indicado antes de volver a intentarlo. Un handler de Ariki mal anidado o sin el tipo requerido también detiene la instalación.

Usa `ariki doctor --hooks` para revisar el registro y la actividad local. Para comparar el inventario actual de Codex, envía un solo objeto del arreglo `data` de `hooks/list` a `ariki doctor --hooks --codex-inventory-stdin` por la entrada estándar. Mantén privado el inventario. Si falta `command`, `command unverified` indica que la confianza solo corresponde a la posición indicada. Si el comando difiere, se desconocen la detección y la confianza. Comprueba por separado si el cliente aplicó la regla.

## 0.10.0 · Calidad progresiva y CI verificable

Los proyectos con deuda pueden impedir regresiones sin corregir todo el código anterior de una vez. Los controles progresivos se activan por proyecto. El límite predeterminado de duplicación sigue en 5 %.

Con `progressive_duplication = true`, Ariki mide ambas revisiones desde el ancestro común y aplica sus reglas de `.gitignore`. Bloquea las líneas duplicadas nuevas aunque baje el porcentaje. Los límites independientes de Kimün siguen vigentes.

Usa `ariki ci --strict --json` en automatizaciones. La CI estricta y la firma exigen resultados nuevos. Si falta una herramienta necesaria, la CI local puede devolver 0 con estado `incomplete`. El modo estricto devuelve 1 y Ariki rechaza la firma. Revisa `skipped` para conocer los controles desactivados o sin configurar.

Activa `progressive_lint = ["rubocop"]` en `[gate]` solo en repositorios con Ruby, Prism y RuboCop. Ariki compara cada aviso dentro de su clase y método. Si el archivo queda excluido o la comparación no se puede completar, el control falla. El comando de lint del proyecto sigue ejecutándose completo.

La primera ejecución tras actualizar vuelve a medir los controles porque caducan las entradas anteriores de la caché. La descripción del estado del commit ahora indica cuántos controles pasaron.

Si usas la biblioteca Rust, sustituye los campos `ok` y `detail` por `ci::Step::outcome`. El informe `Report` incluye la base resuelta. Usa `ok()` para confirmar el éxito completo y `failed()` para detectar un fallo comprobado.

## 0.8.1 · Análisis de impacto con Kimün

Ariki usa los códigos de causa de Kimün 0.54 para distinguir qué archivos analizó al buscar llamadas a funciones eliminadas. Si el código es desconocido, Ariki conserva la búsqueda por nombre. Las versiones anteriores de Kimün siguen siendo compatibles.

## 0.8.0 · Duplicación progresiva

Activa `progressive_duplication = true` en `[gate]` para impedir que crezca la duplicación heredada y bloquear líneas añadidas en bloques duplicados durante el push y en `ariki ci`. Los límites de duplicación definidos en `.kimun.toml` siguen vigentes.

## 0.7.3 · Revisa los hooks de Git antes de instalar

Con `ariki doctor --hooks` revisa los comandos configurados en Git y los archivos de hooks sin ejecutarlos. Si aparece una alerta, revisa su origen antes de instalar. Ariki conserva los archivos existentes.

Ariki comprueba cada directorio de la ruta de hooks para detectar enlaces simbólicos. Si reconoces una configuración local de Git, como Git LFS, revisa primero todos sus comandos. Usa `ariki doctor --hooks --approve-commands ID` en tu terminal para aprobar esa combinación exacta en este directorio de trabajo. Revoca la aprobación con `ariki doctor --hooks --forget-commands`. Solo se ofrece un ID si todos los comandos detectados coinciden con filtros reconocidos de Git LFS, ssh o gpg sin argumentos. El guard de shell bloquea las solicitudes directas de aprobación que el cliente del agente envía a Ariki.

Ariki repite la revisión estática al iniciar una sesión del agente y antes del control de cierre. Una alerta pausa las tareas de inicio, incluidas las actualizaciones programadas. Revisa los hooks en un entorno aislado y abre otra sesión tras resolver la alerta. Git y otras herramientas pueden ejecutar hooks por su cuenta.

Con Git anterior a 2.54, Ariki solo crea archivos nuevos en el directorio de hooks predeterminado de Git. Si hay otro gestor, usa Git 2.54 o posterior para conservarlo y registrar los hooks por nombre.

## 0.7.2 · Identifica qué hooks se ejecutaron

Ejecuta `ariki doctor --hooks` para comparar los hooks del usuario y del proyecto en Claude Code y Codex. El informe muestra llamadas recientes incluso cuando falta el archivo del proyecto.

## 0.7.1 · Elige una barra de estado para tu terminal

Usa `ariki statusline --config` con `claude`, `cursor`, `agy` o `codex` para ver la configuración sin editar tu perfil. Codex usa campos nativos.

## 0.7.0 · Diagnóstico de hooks de agentes

Ejecuta `ariki doctor --hooks` para revisar la configuración, simular una decisión de política en cuatro clientes y ver qué hooks llegaron a Ariki en este directorio de trabajo.

## 0.6.0 · Actualizaciones opcionales y configuración del proyecto

Elige si Ariki y Kimün se actualizan al iniciar cada sesión, una vez al día o nunca. Las actualizaciones son opcionales y usan Homebrew. El instalador detecta los lenguajes después de instalar Kimün y permite conservar el gestor de hooks de Git del proyecto.

## 0.5.2 · consultas de Git confiables en entornos aislados

### Corregido
- En un entorno aislado, los avisos de Git podían ocultar una importación rota o hacer que un repositorio limpio pareciera tener cambios. Ariki ahora separa los avisos de las rutas y el estado en `ariki guide`, la integración continua local, los análisis de seguridad obligatorios y la revisión de documentación antes del commit.
- Si Git falla o devuelve una lista incompleta de hashes, Ariki descarta el resultado. Así evita marcar archivos como eliminados por error. [Cómo diagnosticar avisos de Git](/es/docs/troubleshooting/).

### Sitio web
- Explora las guías por tarea, consulta la [referencia de comandos](/es/docs/reference/commands/) y descubre [por qué el proyecto se llama Ariki](/es/name/).

## 0.5.1 · avisos más precisos del grafo de código

### Corregido
- `ariki graph impact` conserva resultados por nombre en archivos donde Kimün no pudo leer funciones, evitando que una función homónima en otro archivo oculte una eliminación.
- Cuando Kimün detecta que un archivo eliminado sigue siendo importado, Ariki muestra la ruta eliminada y los archivos dependientes ([PR #24](https://github.com/ariki-tools/ariki/pull/24)).

### Sitio web
- Se publicó el gráfico bilingüe de salud del código de los primeros 49 commits con CSV descargable.
- Se agregaron guías bilingües para asistentes (`llms.txt`) y validación offline antes del despliegue.

## 0.5.0 · controles guiados y políticas compartidas

### Primeros pasos
- Nuevo `gate.stale_docs = true` opcional para detectar cambios de código sin actualizar guías vinculadas.
- Nuevo `ariki guide` para sugerir el siguiente paso según el estado de Git sin instalar nada.
- Nuevos `ariki policy` y `ariki ci --policy` para exigir controles obligatorios fijados fuera del checkout.

### Actualización
- El gate de push evalúa archivos modificados por defecto (`gate.push_scope = "changed"`). Usa `push_scope = "project"` bajo `[gate]` para comparar el puntaje global.
- Tras cada edición de un agente, Ariki ejecuta el formateador del proyecto automáticamente (`hooks.format = false` lo desactiva).

### Gates y herramientas
- **Autoformateo en edición:** ruff/black, rustfmt, gofmt, prettier o biome sin gastar tokens del modelo.
- **Perfiles de stack:** golangci-lint, squawk, zizmor, typos, buf y shfmt cuando están configurados o fijados en mise (vía `mise x`).
- **Seguridad y dependencias en push:** opengrep/semgrep, trivy (rechazando 0.69.4–0.69.6), osv-scanner y cargo-deny.
- **Grafo de código e índices SCIP:** consulta `km impact` primero y cae a ast-grep; se agregó `ariki index` para indexación SCIP anticipada.

## 0.4.1 · CI más ligera y gestor JS según lockfile

### Corregido
- Los proyectos JavaScript ahora ejecutan scripts con el gestor definido por su lockfile (bun, pnpm, yarn o npm).
- El workflow de CI generado por `ariki init --ci` se actualizó a `actions/checkout` v7 con pasos más ligeros.

## 0.4.0 · reglas para errores de agentes

### Gates
- Reglas ast-grep sobre líneas agregadas para errores frecuentes de agentes: tests enfocados/omitidos (`.only`), catch vacíos / `except: pass`, `_ = err`, debuggers (`debugger`, `dbg!`, `breakpoint()`, `binding.pry`) y stubs `todo!()` en TypeScript, JavaScript, Rust, Python, Go y Ruby, además de `sgconfig.yml`.

### Corregido
- `ariki wt sync` ya no rechaza fast-forward por un archivo sin seguimiento.
- Un linter ausente o un shim sin versión informa una nota en lugar de fallar el gate.

## 0.3.0 · primer lanzamiento público

### Gates y flujo de trabajo
- Retroalimentación por niveles para agentes de código y Git: edición, cambio (Stop), stage (`git commit`), push (`git push`), revisión agéntica por riesgo y CI local (`ariki ci` con `--signoff`).
- `ariki wt new|list|sync|clean` con protección de `main`, historial seguro y ramas apiladas.
- Generación de `justfile` por ecosistema (`ariki init`, `ariki setup`, `ariki doctor`) y omisión automática de linters ya ejecutados por pre-commit, lefthook, husky, lint-staged o simple-git-hooks.

### Seguridad y agentes
- Hooks de Git trasladados al `.git/config` local de cada clon (las versiones internas 0.1–0.2 usaban un `include.path` versionado; `ariki init` lo migra y `ariki doctor` advierte sobre includes locales).
- Adaptadores para Claude Code, Codex, Antigravity y Cursor, reglas de guard para shell, statusline y telemetría local en SQLite (`ariki stats`).
