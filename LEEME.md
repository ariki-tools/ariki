<p align="center"><img src="https://ariki.tools/assets/logo.svg" width="112" alt="Logo de Ariki: un moai con su pukao rojo"></p>

# Ariki

[Versión 0.30.0](CHANGELOG.md) · Elige una tarea con `ariki guide --task`. Puedes usar `change` (predeterminada), `resume`, `history`, `hooks` o `impact`. Prueba `ariki guide --task history --json` para saber cómo consultar la actividad de esta copia. Usa `action` en tus scripts y muestra `advice` a quien lee.

Antes de usar `ariki wt clean`, ejecuta `ariki wt clean --dry-run`. Ariki conserva el worktree si Git emite advertencias al listar archivos o si hay marcas del índice como `assume-unchanged` o `skip-worktree` que pueden ocultar cambios locales. Esto incluye los checkouts parciales con entradas omitidas. Revisa esos archivos por separado. Ariki mantiene las marcas intactas.

[Versión 0.29.0](CHANGELOG.md) · `ariki wt clean` conserva los worktrees que un proceso está usando y los que tienen [archivos ignorados que no existen en otro lugar](https://ariki.tools/es/docs/guides/worktrees/#qué-conserva-clean), como `.env` o una base de datos local. Revisa antes con `--dry-run`.

[Versión 0.28.0](CHANGELOG.md) · Desde la raíz de Git, ejecuta `ariki stats --git-phases --checkout uno=.` para [ver qué hooks de Git registraron fallos](https://ariki.tools/es/docs/reference/data-and-privacy/#resultados-de-los-hooks-de-git) en los últimos siete días. Un reintento puede contar como otro evento.

[Versión 0.27.0](CHANGELOG.md) · Ejecuta `ariki graph callers parse --json` para [comprobar el estado de la búsqueda](https://ariki.tools/es/docs/reference/commands/#comprobar-una-búsqueda-de-llamadas) antes de usar los totales. Una llamada a `parse` podría pertenecer a otra biblioteca. Las búsquedas parciales o no disponibles devuelven un código de salida distinto de cero.

[Versión 0.26.0](CHANGELOG.md) · Compara la [actividad por copia de trabajo](https://ariki.tools/es/docs/reference/data-and-privacy/#comparar-copias-de-trabajo) con `ariki stats --checkout uno=. --checkout dos=../ejemplo --days 7`. Ejecuta el comando en la primera raíz de Git y sustituye `../ejemplo` por la segunda. Usa alias públicos porque aparecen en el informe.

[Versión 0.25.1](CHANGELOG.md) · Cuando el control progresivo encuentra líneas añadidas dentro de un bloque duplicado, Ariki muestra la ruta, el rango del bloque y el primer tramo donde coinciden.

[Versión 0.25.0](CHANGELOG.md) · Usa `ariki stats --current-checkout` para consultar la actividad registrada en esta copia de trabajo de Git. Sin filtros de copia verás la actividad local de todas las copias.

[Versión 0.24.1](CHANGELOG.md) · Stop ahora reinicia el contador si no detecta diferencias respecto al inicio de la sesión entre los archivos con cambios sin confirmar. Esto puede ocurrir tras un commit o al restaurar archivos a `HEAD`. Las ediciones posteriores pueden provocar hasta tres bloqueos consecutivos en la misma sesión.

[Versión 0.24.0](CHANGELOG.md) · Usa `ariki ci --fresh --json --health-details` para ver los resultados y tiempos de la selección de base en Git, los controles de Kimün y el análisis progresivo de RuboCop. El campo opcional `health_checks` no cambia el veredicto. Omite `--health-details` al compartir informes con versiones anteriores de Ariki.

[Versión 0.23.1](CHANGELOG.md) · Ejecuta `ariki stats` para actualizar la base de telemetría local. Ariki crea las bases con permisos exclusivos para su propietario (0600) y restringe las anteriores cuando puede verificar que son de Ariki. Si el almacenamiento es inseguro, los hooks mantienen sus decisiones y el historial puede quedar incompleto.

[Versión 0.23.0](CHANGELOG.md) · Usa `ariki handoff --base origin/main` con un informe local de CI por la entrada estándar. La coincidencia solo compara revisiones de Git. Repite las pruebas antes de confiar en el resultado.

[Versión 0.22.0](CHANGELOG.md) · Revisa `ariki setup` antes de instalar. Los archivos JSON y YAML genéricos por sí solos ya no sugieren Biome ni Actionlint. Si falta una herramienta, revisa la configuración del paquete y las versiones fijadas. Un plan incompleto devuelve un error. Con `--yes`, Ariki puede instalar herramientas para otras carpetas. Verifica por separado el lint de la raíz.

[Versión 0.21.0](CHANGELOG.md) · Con `ariki doctor --hooks --codex-inventory-stdin` puedes ver el tiempo límite de cada hook de Ariki en su archivo local. Si falta o no es válido, verás `unknown`. Revisa el evento en Codex antes de atribuir un fallo al tiempo de espera.

[Versión 0.20.0](CHANGELOG.md) · Usa `ariki sync --check` para detectar registros faltantes sin modificar el proyecto. Con `--json`, revisa `checked` y `not_detected` para conocer el alcance. El código 2 indica que falta evidencia.

[Versión 0.19.1](CHANGELOG.md) · Ariki avisa si Biome 2 excluye todo un lote de archivos. Los errores en archivos incluidos siguen bloqueando el cambio. Si no se analizó ningún archivo, también bloquean los archivos ausentes o demasiado grandes.

[Versión 0.19.0](CHANGELOG.md) · Usa `ariki knowledge check --against referencia.md < guia.md` para detectar diferencias entre los identificadores y valores de dos tablas. Puedes traducir las explicaciones y reordenar las filas. https://ariki.tools/es/docs/reference/commands/#knowledge

[Versión 0.18.0](CHANGELOG.md) · Usa `ariki knowledge check < reglas.md` para comparar la primera tabla con las decisiones de la versión instalada. Revisa los ejemplos por separado. https://ariki.tools/es/docs/reference/commands/#knowledge

[Versión 0.17.0](CHANGELOG.md) · Usa `ariki explain guard.extra-deny` para entender un bloqueo. `ariki guard --json "CMD"` evalúa el comando sin ejecutarlo y propone el siguiente paso sin mostrar el patrón del proyecto. https://ariki.tools/es/docs/reference/guard-rules/

[Versión 0.16.1](CHANGELOG.md) · `ariki stats` ahora muestra cuánto tardan los gates de Git. El tiempo de un push incluye su revisión.

[Versión 0.16.0](CHANGELOG.md) · Por defecto, `ariki init` pide omitir créditos automáticos de IA en commits y descripciones de PR o MR. Conserva las firmas y los créditos humanos. https://ariki.tools/es/docs/reference/configuration/#firmas-de-ia

La CI local informa de todos los escáneres no disponibles y detecta comandos en blanco. Los controles progresivos de salud también funcionan en clones completos con versiones de Git anteriores a 2.45.

Comparte los cupos de pruebas entre terminales y proyectos en macOS y Linux. Solo participan los comandos que ejecutes con `ariki run --resource tests --`. https://ariki.tools/es/docs/reference/commands/#cola-de-pruebas

Con un cliente de Codex App Server, activa `ariki doctor --hooks --codex-stream-stdin` para recibir diagnósticos durante una sesión. El cliente debe enviar los eventos. Ariki no se conecta a una terminal existente ni recupera el historial.

Los proyectos con deuda pueden impedir regresiones sin corregir todo el código anterior de una vez. Los controles progresivos se activan por proyecto. El límite predeterminado de duplicación sigue en 5 %.

Con `progressive_duplication = true`, Ariki mide ambas revisiones desde el ancestro común y aplica sus reglas de `.gitignore`. Bloquea las líneas duplicadas nuevas aunque baje el porcentaje. Los límites independientes de Kimün siguen vigentes.

Para los controles progresivos de duplicación, complejidad y mantenibilidad, un clon parcial necesita Git 2.45 o posterior. Con una versión anterior usa un clon completo. Ariki compara los archivos de los commits sin descargar objetos ausentes.

Usa `ariki ci --strict --json` en automatizaciones. La CI estricta y la firma exigen resultados nuevos. Si falta una herramienta necesaria, la CI local puede devolver 0 con estado `incomplete`. El modo estricto devuelve 1 y Ariki rechaza la firma. Revisa `skipped` para conocer los controles desactivados o sin configurar.

Revisa todos los pasos `unavailable` de `ariki ci --json`. Un control de salud fallido también puede informar de varios escáneres que no pudieron ejecutarse.

Activa `progressive_lint = ["rubocop"]` en `[gate]` solo en repositorios con Ruby, Prism y RuboCop. Ariki compara cada aviso dentro de su clase y método. Si el archivo queda excluido o la comparación no se puede completar, el control falla. El comando de lint del proyecto sigue ejecutándose completo.

Consulta la [guía de adopción con deuda heredada](docs/PROGRESSIVE_QUALITY.md) (en inglés) para elegir la base y revisar ejemplos y límites.

Ariki comprueba cada directorio de la ruta de hooks para detectar enlaces simbólicos. Si reconoces una configuración local de Git, como Git LFS, revisa primero todos sus comandos. Usa `ariki doctor --hooks --approve-commands ID` en tu terminal para aprobar esa combinación exacta en este directorio de trabajo. Revoca la aprobación con `ariki doctor --hooks --forget-commands`. Solo se ofrece un ID si todos los comandos detectados coinciden con filtros reconocidos de Git LFS, ssh o gpg sin argumentos. El guard de shell bloquea las solicitudes directas de aprobación que el cliente del agente envía a Ariki.

Ariki repite la revisión estática al iniciar una sesión del agente y antes del control de cierre. Una alerta pausa las tareas de inicio, incluidas las actualizaciones programadas. Revisa los hooks en un entorno aislado y abre otra sesión tras resolver la alerta. Git y otras herramientas pueden ejecutar hooks por su cuenta.

[Versión 0.5.1](CHANGELOG.md) · Al borrar un módulo, `ariki graph impact` puede
mostrar su ruta y los archivos que aún lo importan. Una función con el mismo
nombre en otro archivo ya no oculta la eliminación. Confirma cada aviso con una prueba.

Ejecuta `ariki guide` para saber por dónde empezar.

¿Retomas una rama? Ejecuta `ariki guide --task resume`. Resuelve primero los
conflictos y revisa los cambios pendientes. Cuando la copia esté limpia,
identifica la revisión de destino antes de consultar el informe. Si es
`origin/main` y tienes un informe de CI, ejecuta
`ariki handoff --base origin/main < report.json`. La coincidencia solo confirma
las revisiones de Git. Si falta el informe o necesitas resultados nuevos,
ejecuta `ariki ci --fresh --base origin/main` en un proyecto de confianza.
Usa en ambos comandos la misma base que elegiste por tu cuenta.

Al hacer push se evalúan los archivos modificados. Para seguir comparando el
puntaje global, usa `push_scope = "project"` en la sección `[gate]`.

**Detecta problemas mientras el cambio aún es pequeño.** Ariki ejecuta revisiones
de código en tu proyecto Git. Trabaja desde la terminal o conecta Claude Code,
Codex, Cursor o Antigravity. Tú decides qué debe hacer el programa y cómo probarlo.

[Prueba con un cambio pequeño](https://ariki.tools/es/docs/) · [Ver un caso real](https://ariki.tools/es/#dogfood)

Sitio: [ariki.tools](https://ariki.tools) · [English](README.md).

## Feedback escalonado: primero lo más acotado y rápido

| Nivel | Cuándo | Qué corre | Tiempo típico |
|---|---|---|---|
| 0 · edición | el agente escribe un archivo | lo formatea con el formateador del proyecto (sin tokens) · linters de ese archivo · funciones con complejidad cognitiva sobre 15 · reglas para errores de agentes en las líneas que agregó | ~25 ms + linter |
| 1 · cambio | el agente dice que terminó (hook Stop) | lo que cambió esta sesión, contra HEAD (puede haber ediciones simultáneas): linters, secretos, salud del código por archivo y por función · una vez, las llamadas que dejó atrás (grafo de código) | < 1 s |
| 1 · stage | `git commit` | **solo el stage**, exactamente lo que va a contener el commit, contra HEAD | < 1 s |
| 2 · push | `git push` | el proyecto completo contra la base del push: tendencia y piso de la salud del código, duplicación, seguridad de infra, enlaces muertos en docs, presupuesto de contexto de agentes, impacto · tu lint y tus tests | segundos |
| 3 · revisión | push, cuando el riesgo lo amerita | revisión agéntica: nada, un modelo rápido o un panel de proveedores en paralelo | 0 – minutos |
| 4 · CI | `ariki ci`, en tu máquina | el nivel 2 y los tests en paralelo sobre HEAD, con caché por árbol; `--signoff` marca el commit en GitHub | segundos |

Ariki compara los archivos preparados para el próximo commit con HEAD. Un archivo
nuevo debe alcanzar el puntaje del proyecto dentro de `commit_tolerance`. Uno
existente puede fallar si empeora más de esa tolerancia y queda bajo el puntaje
del proyecto. Las funciones también tienen un límite de complejidad. Algunos
analizadores leen el archivo del disco. Si preparaste solo una parte, revisa
`git diff` y `git diff --cached`.

Los hooks pueden devolver hallazgos al asistente para que lo intente de nuevo.
La sesión puede terminar con problemas pendientes. Mantén controles independientes en CI.

## Worktrees, nunca main

Cada cambio vive en su propia rama y worktree, a partir de la base más reciente; `main` solo se
mueve cuando se integra trabajo, y un commit en una rama protegida falla.

```bash
ariki wt new feat/carro   # fetch, avanza main, rama nueva en ../repo.worktrees/feat-carro
ariki wt new f1 --from f0 # apilada: sync pone f1 al día con f0 (con --all, las madres primero)
ariki wt sync             # fetch, avanza main, rebase (sin subir) o merge (ya subida) de esta rama
ariki wt clean            # borra los worktrees cuyo trabajo ya está en main: merge, rebase o squash
```

Al iniciar la sesión, ariki avanza la base en segundo plano y le avisa al agente cuando su rama va
atrasada; la statusline muestra `↓N`. Las ramas apiladas siguen a su madre (de `--from`, del
upstream o de la base del pull request) y `worktree.update = "merge"` nunca reescribe historia subida. `clean` nunca borra un worktree con cambios sin commit, con
un commit que la base no tiene, todavía sin commits, en uso por un proceso
o con archivos ignorados que no existen en otro lugar.

## CI local y tareas con just

`ariki ci` (o `just ci`) es la CI en tu máquina: los gates de salud contra la base, los secretos de
los commits que se suben, `just lint`, `just test` y cualquier `[ci] steps`, en paralelo, sobre
HEAD. Se pueden reutilizar resultados mientras no cambien los archivos, la base, la configuración ni los escáneres. Usa `ariki ci --fresh` para repetir los controles. `ariki ci --signoff` marca el estado `ariki/ci` del
commit en GitHub con `gh`, para que la protección de ramas lo exija y la CI hospedada quede solo
con lo que debe correr ahí (en la línea de `bin/ci` de Rails 8.1 y gh-signoff de Basecamp).

Usa `ariki ci --strict --json` en una copia limpia y de confianza. Si falta Kimün
o se habilitó el escaneo de secretos y falta Gitleaks, el paso figura como
`unavailable`. Sin otros fallos el informe indica `incomplete`. El comando local
conserva el código 0 en ese caso. Con `--strict` devuelve 1 y `--signoff` siempre
rechaza un informe incompleto. Una tarea exitosa solo acredita su código de salida.

Cada proyecto define qué significan sus tareas en un `justfile`: `just test` es `bin/rails test`
en Rails, `cargo test` en Rust, `npm run test` en Node. `ariki init` escribe uno según el ecosistema
(si ya existe, solo lo lee), los checks de ariki llaman a `just lint` y `just test`, y el resumen de
inicio de sesión lista las recetas para que los agentes las usen en vez de adivinar.

## El nombre

*Ariki* es la palabra rapa nui para **jefe**: los líderes hereditarios de Rapa Nui (Isla de
Pascua), cuyo primer *ariki mau*, jefe supremo, fue Hotu Matu'a según la tradición de la isla. La
palabra se comparte en toda la Polinesia: *ariki* en maorí, *aliʻi* en hawaiano, *ariʻi* en
tahitiano. Un jefe no hace cada tarea; mantiene a todo el equipo trabajando bien. Ese es el trabajo
de ariki con los agentes: no escribe el código ni reemplaza tus herramientas, hace que cada agente y
cada herramienta cumplan el mismo estándar.

El logo es un **moai**, el rostro de piedra de un ancestro que vela por su comunidad, de pie sobre
un **ahu**, la plataforma de piedra, y con un **pukao** rojo, el tocado de los jefes, tallado en la
escoria roja de Puna Pau. En el sitio, las piedras del ahu son los niveles de feedback de ariki:
edición, stage, push, revisión, CI. Son patrimonio del pueblo rapa nui; los usamos con respeto (ver
[brand/README.md](brand/README.md)).

## Barandas

Antes de cada comando de shell del agente (unos 15 ms):

- **se niega**: `--no-verify`, `git commit -n`, desactivar o redirigir hooks, force push sin lease,
  reescribir `main`, `curl … | sh`, `rm -rf` de `/`, `~`, `.`, `.git`, `*`;
- **pregunta a una persona**: `reset --hard`, `clean -f`, `stash drop`, `sudo`, leer `.env`, llaves
  SSH o credenciales de nube;
- tus propias reglas: `extra_deny = ["terraform\\s+destroy"]`.

Prueba un comando: `ariki guard "git push --force origin main"`. Para sandbox y amenazas de tipo
malware, suma una capa de seguridad como Sage: ariki cuida el proceso de calidad, no reemplaza un
sandbox.

## Revisión agéntica según el riesgo

`ariki review` (y el pre-push, con `review.mode = "auto"`) calcula el riesgo del diff: tamaño,
dispersión, rutas sensibles (auth, cripto, migraciones, CI, infra, pagos), lockfiles cambiados, llamadores sin tests
(`km impact`), las llamadas que el cambio dejó atrás (`ariki graph impact`) y la caída de la salud
del código. Bajo 25 no gasta tokens; bajo 60 usa un agente con
modelo rápido; desde 60, todos los agentes configurados con modelo profundo, en paralelo. Un
hallazgo de severidad `block_on` (por defecto `critical`) bloquea el push.

## Observabilidad

Cada hook, gate y revisión queda en una base SQLite local (`~/.local/share/ariki/ariki.db`), y la
statusline registra cuánto cuesta cada sesión de Claude Code. Protege los registros locales, que pueden incluir comandos marcados. Los revisores externos y las herramientas del proyecto pueden enviar datos a otros servicios.
`ariki stats` muestra qué reglas se disparan, cuánto tarda cada gate y cuánto cuesta cada modelo
por cada 100 líneas. `ariki otel` imprime la configuración para enviar la telemetría propia de
Claude Code y Codex a cualquier backend OTLP.

## Instalación

ariki es un solo binario. Necesita git 2.54+ y kimün 0.53+; lo demás es opcional (ver
[Herramientas](#herramientas)). Sin Homebrew: `curl -fsSLO https://ariki.tools/install.sh && sh install.sh`,
que verifica el checksum del binario.

```bash
brew install ariki-tools/tap/ariki     # trae también git y kimün
cd tu-repo
ariki setup                            # ver las herramientas propuestas para este proyecto
git switch -c chore/ariki
ariki init                             # registrar hooks de Git y de los asistentes detectados
git status --short                     # revisar los archivos generados
ariki doctor                           # qué está instalado y qué está configurado
ariki doctor --hooks                   # Diagnóstico de hooks de agentes
ariki statusline --install             # opcional: la statusline en ~/.claude/settings.json
ariki statusline --config cursor       # también claude, agy, codex
```

Si un hook parece inactivo, usa `ariki doctor --hooks` para revisar por separado su registro y sus llamadas recientes. Un bloqueo puede indicar que la protección funcionó. En Codex, revisa los hooks nuevos o modificados con `/hooks`. También puedes [comparar un inventario de Codex](https://ariki.tools/es/docs/troubleshooting/#comparar-un-inventario-de-codex) con las definiciones locales.

Las actualizaciones son opcionales. Usa `ariki updates daily` para actualizar Ariki y Kimün al iniciar una sesión como máximo cada 24 horas, `ariki updates session` para cada inicio o `ariki updates off` para desactivarlas. Si tu proyecto ya gestiona los hooks de Git, prueba `ariki init --no-git-hooks`. [Opciones de Homebrew](https://ariki.tools/es/docs/getting-started/install/).

## Herramientas

ariki decide cuándo corre cada herramienta, sobre qué, y qué le llega de vuelta al agente. Solo
corren las instaladas; si falta una opcional, se omite con un aviso. `ariki doctor` muestra lo que tienes.

| Herramienta | Para qué | Niveles | `ariki setup` |
|---|---|---|---|
| [git](https://git-scm.com) 2.54+ | hooks con nombre, junto a cualquier otro gestor de hooks (git antiguo: hooks clásicos) | stage, push | requerido |
| [kimün](https://kimun.tools) 0.53+ | salud del código por archivo y proyecto, complejidad cognitiva, duplicación, problemas de infra, enlaces muertos, presupuesto de contexto, impacto | edición, stage, push, revisión | requerido |
| [gitleaks](https://github.com/gitleaks/gitleaks) | secretos en el stage y en los cambios del agente | cambio, stage | recomendado |
| [ast-grep](https://ast-grep.github.io) | errores típicos de agentes que los linters no ven: tests enfocados u omitidos, errores tragados, llamadas al debugger, stubs olvidados; solo en líneas agregadas; más tu `sgconfig.yml` · el grafo de código: llamadores de lo que un cambio quita o cambia de firma | edición, cambio, stage, revisión | recomendado |
| [shfmt](https://github.com/mvdan/sh) | formato de shell, si el proyecto lo eligió (claves de shfmt en `.editorconfig`, o fijado en mise): formatea los scripts editados y se revisa en el commit | edición, stage | de tu proyecto |
| [ruff](https://docs.astral.sh/ruff/) | lint y formato de Python | edición, stage | si hay Python |
| [biome](https://biomejs.dev) | JS, TS, JSON, CSS, salvo que el proyecto use eslint o prettier | edición, stage | si hay JS/TS |
| [shellcheck](https://www.shellcheck.net) · [rubocop](https://rubocop.org) · [hadolint](https://github.com/hadolint/hadolint) · [actionlint](https://github.com/rhysd/actionlint) | shell · Ruby · Dockerfiles · workflows de GitHub | edición, stage | si están presentes |
| rustfmt · gofmt · dart format | formato de Rust, Go, Dart | edición, stage | vienen con el toolchain |
| eslint · prettier · black | tu propio estilo, cuando el proyecto lo configura | edición, stage | de tu proyecto |
| [golangci-lint](https://golangci-lint.run) · [squawk](https://squawkhq.com) · [zizmor](https://docs.zizmor.sh) · [typos](https://github.com/crate-ci/typos) · [buf](https://buf.build) | perfiles por stack: paquetes Go, migraciones Postgres, seguridad de workflows, ortografía, Protobuf (`buf lint`, en las líneas que agrega un cambio); solo si el proyecto los eligió (su archivo de config, o fijados en mise, y entonces corren con `mise x`), desde el directorio más cercano con su config | edición, stage | de tu proyecto |
| [opengrep](https://opengrep.dev) · [trivy](https://trivy.dev) | seguridad en el push, sobre lo que el push cambia, si el proyecto los eligió: opengrep con tus propias reglas (`.opengrep.yml` o `.semgrep.yml`; solo hallazgos nuevos, semgrep si no hay opengrep), trivy para Dockerfiles, IaC y lockfiles (`trivy.yaml`, `.trivyignore` o fijado; altos y críticos; rechaza las versiones comprometidas 0.69.4–0.69.6). Fíjalos con mise | push, ci | de tu proyecto |
| [osv-scanner](https://google.github.io/osv-scanner/) · [cargo-deny](https://embarkstudios.github.io/cargo-deny/) | dependencias en el push, cuando el push cambia un lockfile y el proyecto los eligió: osv-scanner (`osv-scanner.toml` o fijado) informa las vulnerabilidades conocidas que agrega el push, contra el lockfile de la base; consulta a osv.dev por los paquetes, como en tu CI. cargo-deny (`deny.toml`) revisa avisos, prohibiciones, licencias y fuentes cuando cambia `Cargo.lock`, un `Cargo.toml` o `deny.toml`, en cada workspace que toca el push; juzga el workspace completo, así que un aviso nuevo sobre un crate no tocado también falla | push, ci | de tu proyecto |
| tus comandos de lint y tests | `checks.lint`, `checks.test`, detectados por `ariki init` | push | tuyos |
| [just](https://just.systems) | las tareas del proyecto: ariki llama a `just lint`, `just test` | push, ci | recomendado |
| [gh](https://cli.github.com) | solo `ariki ci --signoff` | ci | tuyo |
| claude · codex · agy · cursor-agent | los agentes que ariki conecta, y revisores de diffs riesgosos | todos, revisión | tuyos |

## Tu configuración existente

En `.ariki.toml` define solo las opciones que quieras cambiar. Ariki toma las demás
de los [valores predeterminados](templates/ariki.toml) y rechaza las claves desconocidas.
Consulta el ejemplo de la [guía de configuración](https://ariki.tools/es/docs/reference/configuration/).

`ariki init` es idempotente: lee lo que el repositorio ya tiene, escribe solo lo que falta y te dice qué respetó.

- **Gestores de hooks** (husky, lefthook, pre-commit, simple-git-hooks, lint-staged) siguen
  corriendo; los de ariki son hooks con nombre a su lado. Al hacer commit, ariki lee su
  configuración y se salta los linters (y gitleaks) que ya corren; mientras el agente edita, los
  corre todos.
- **Estilo**: con eslint o prettier configurados, ariki los corre desde `node_modules/.bin` en vez
  de biome; con `[tool.black]` sin configuración de ruff, black en vez de `ruff format`. Cada
  linter lee la configuración del propio proyecto.
- **Comandos**: `checks.lint` pasa a ser tu `npm run lint`, `make lint` o `just lint`; si no hay,
  el habitual del ecosistema (`cargo clippy`, `go vet`). `checks.test` es tu script de tests.
  Si está vacío y el repositorio tiene código, el push y `ariki doctor` avisan que no se ejecutan tests.
  La CI local marca los comandos de lint y tests en blanco como `not_configured`. Si una entrada de `ci.steps` está en blanco, el control falla e identifica su posición. El push y doctor también avisan si faltan tests para scripts `.sh` y `.bash` versionados.
- **Configuración de los agentes**. `ariki init` añade los comandos que faltan y conserva el orden, los filtros y los tiempos de espera de los hooks. Indica qué eventos requieren revisión con `ariki doctor --hooks`. Si detecta JSON inválido, un enlace simbólico en el archivo de hooks o su directorio inmediato, o un comando ambiguo, detiene la instalación. El JSON inválido queda intacto sin generar una copia de seguridad. Un handler de Ariki mal anidado o sin el tipo requerido también detiene la instalación.
- **Archivos** que ya tienes (`.ariki.toml`, `.kimun.toml`, `CLAUDE.md`, CI) se respetan. Ariki añade una instrucción sobre créditos de IA en `AGENTS.md` para Codex, Cursor y Antigravity. Para Claude Code usa `.claude/settings.json`.
- **Statusline**: `ariki statusline --install` deja la tuya arriba y agrega las líneas de ariki
  debajo; `--replace` deja solo las de ariki.

## Comunidad

En este repositorio usamos `stale_docs = true` en `[gate]`. Actualiza Ariki antes
de configurar esta opción. Si modificas código que una guía cubre o enlaza,
revisa el texto y prepara ambos archivos en el mismo commit. Prueba primero
`ariki check` y luego `ariki check --stage`. El control detecta si se modificó
la guía. Una persona debe confirmar que la explicación sea correcta.
Consulta el [ejemplo completo](README.md#keep-instructions-close-to-the-change).


Licencia MIT. Tus aportes son bienvenidos. Firma cada commit con DCO (`git commit -s`). No se exige un CLA.
Cada cambio requiere revisión independiente por IA, controles automáticos en verde y la
aprobación explícita de un mantenedor. No hay un plazo mínimo de espera.
Los cambios que afectan a todos los usuarios requieren un RFC.

[GOVERNANCE.md](GOVERNANCE.md), [CONTRIBUTING.md](CONTRIBUTING.md),
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md).

### Cómo usamos Ariki en el propio proyecto

[Explora los primeros 49 commits](https://ariki.tools/es/history/) o descarga
[las mediciones](site/public/assets/history.csv). El prototipo en Python obtuvo 89,18.
El primer commit en Rust obtuvo 97,29 y la versión 0.5.0 alcanzó 98,48.
La mayor parte de la diferencia coincide con la reescritura. Los ocho commits
marcados como `fix` incluyen una corrección de seguridad. Estos datos no permiten
calcular la tasa de errores ni aislar el efecto de los hooks.

En el [PR #26](https://github.com/ariki-tools/ariki/pull/26), el primer borrador
local obtuvo 97,8580 frente a una base de 98,3084. Tras la primera refactorización
llegamos a 98,3504. Al ejecutar `ariki check --stage` a mano, cuatro archivos
todavía incumplían las reglas. Separamos responsabilidades y repetimos la revisión.
Pasó con 98,4479 (commit `16e2ef3`).

Todas las mediciones dieron A++. Compara los números con kimün 0.53.0 y la misma
configuración. El puntaje describe la estructura del código. Las pruebas y la
revisión humana siguen siendo necesarias.

Detalles de configuración, arquitectura y archivos generados: [README.md](README.md). Los argumentos: [docs/WHY.md](docs/WHY.md). La
investigación detrás de cada decisión: [docs/STATE_OF_THE_ART.md](docs/STATE_OF_THE_ART.md).
