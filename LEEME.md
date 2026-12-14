<p align="center"><img src="https://ariki.tools/assets/logo.svg" width="112" alt="logo de ariki: un moai con su pukao rojo"></p>

# ariki

**Mantén la calidad del código en su mejor nivel mientras la escriben agentes.** Una sola
instalación configura Claude Code, Codex, Antigravity (`agy`) y Cursor, además del propio git, para
que todo lo que escribe un agente se revise lo antes y lo más barato posible, y nada bajo tu
estándar llegue a un push.

ariki no agrega otro analizador más. Es el director: usa herramientas probadas, linters, detección
de secretos, un puntaje de salud del código, tus propios tests y otros modelos como revisores,
cada una en el momento en que es más barata y más útil, y le dice al agente qué corregir. Lee la
configuración que tu repositorio ya tiene y trabaja con ella. *Ariki* significa *jefe* en rapa
nui: el que mantiene a todo el equipo trabajando bien ([el nombre](#el-nombre)).
Sitio: [ariki.tools](https://ariki.tools) · [English](README.md).

## Feedback escalonado: primero lo más acotado y rápido

| Nivel | Cuándo | Qué corre | Tiempo típico |
|---|---|---|---|
| 0 · edición | el agente escribe un archivo | lo formatea con el formateador del proyecto (sin tokens) · linters de ese archivo · funciones con complejidad cognitiva sobre 15 · reglas para errores de agentes en las líneas que agregó | ~25 ms + linter |
| 1 · cambio | el agente dice que terminó (hook Stop) | lo que cambió esta sesión, contra HEAD (nunca el trabajo de otra; en plan mode solo avisa): linters, secretos, salud del código por archivo y por función · una vez, las llamadas que dejó atrás (grafo de código) | < 1 s |
| 1 · stage | `git commit` | **solo el stage**, exactamente lo que va a contener el commit, contra HEAD | < 1 s |
| 2 · push | `git push` | el proyecto completo contra la base del push: tendencia y piso de la salud del código, duplicación, seguridad de infra, enlaces muertos en docs, presupuesto de contexto de agentes, impacto · tu lint y tus tests | segundos |
| 3 · revisión | push, cuando el riesgo lo amerita | revisión agéntica: nada, un modelo rápido o un panel de proveedores en paralelo | 0 – minutos |
| 4 · CI | `ariki ci`, en tu máquina | el nivel 2 y los tests en paralelo sobre HEAD, con caché por árbol; `--signoff` marca el commit en GitHub | segundos |

El gate del stage extrae cada archivo en stage desde el índice y desde HEAD a directorios
temporales y los compara archivo por archivo y función por función. Un archivo falla si empeora y
queda bajo el puntaje del proyecto; una función falla si cruza el límite de complejidad o crece
estando sobre él. El código no tocado, lo borrado y lo que no está en stage nunca lo hacen fallar.

Cuando un gate falla dentro de un agente, los hallazgos vuelven al modelo (recortados, para ahorrar
tokens) y sigue trabajando hasta corregirlos. Nunca queda atrapado: tras tres paradas bloqueadas
seguidas, se le deja terminar.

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
un commit que la base no tiene, o todavía sin commits.

## CI local y tareas con just

`ariki ci` (o `just ci`) es la CI en tu máquina: los gates de salud contra la base, los secretos de
los commits que se suben, `just lint`, `just test` y cualquier `[ci] steps`, en paralelo, sobre
HEAD. Un árbol que pasó no vuelve a correr. `ariki ci --signoff` marca el estado `ariki/ci` del
commit en GitHub con `gh`, para que la protección de ramas lo exija y la CI hospedada quede solo
con lo que debe correr ahí (en la línea de `bin/ci` de Rails 8.1 y gh-signoff de Basecamp).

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
statusline registra cuánto cuesta cada sesión de Claude Code. Nada sale de tu máquina.
`ariki stats` muestra qué reglas se disparan, cuánto tarda cada gate y cuánto cuesta cada modelo
por cada 100 líneas. `ariki otel` imprime la configuración para enviar la telemetría propia de
Claude Code y Codex a cualquier backend OTLP.

## Instalación

ariki es un solo binario. Necesita git 2.54+ y kimün 0.53+; lo demás es opcional (ver
[Herramientas](#herramientas)). Sin Homebrew: `curl -fsSLO https://ariki.tools/install.sh && sh install.sh`,
que verifica el checksum del binario.

```bash
brew install ariki-tools/tap/ariki     # trae también git y kimün
ariki setup --yes                      # las herramientas que tu repositorio puede usar (Homebrew o cargo, nunca sudo)
cd tu-repo
ariki init                             # configura git y cada CLI de agente que encuentre
ariki doctor                           # qué está instalado y qué está configurado
ariki statusline --install             # opcional: la statusline en ~/.claude/settings.json
```

## Herramientas

ariki decide cuándo corre cada herramienta, sobre qué, y qué le llega de vuelta al agente. Solo
corren las instaladas; si falta una opcional, se omite con un aviso. `ariki doctor` muestra lo que tienes.

| Herramienta | Para qué | Niveles | `ariki setup` |
|---|---|---|---|
| [git](https://git-scm.com) 2.54+ | hooks con nombre, junto a cualquier otro gestor de hooks (git antiguo: hooks clásicos) | stage, push | requerido |
| [kimün](https://kimun.tools) 0.53+ | salud del código por archivo y proyecto, complejidad cognitiva, duplicación, problemas de infra, enlaces muertos, presupuesto de contexto, impacto; los lenguajes del repo | edición, stage, push, revisión | requerido |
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
- **Configuración de los agentes**: se combina; tus hooks, modelo y permisos se quedan, solo se
  reemplazan las entradas que llaman a `ariki hook`. Un archivo ilegible se respalda antes.
- **Archivos** que ya tienes (`.ariki.toml`, `.kimun.toml`, `AGENTS.md`, `CLAUDE.md`, CI) se respetan.
- **Statusline**: `ariki statusline --install` deja la tuya arriba y agrega las líneas de ariki
  debajo; `--replace` deja solo las de ariki.

## Comunidad

Licencia MIT. Los aportes se firman con DCO (`git commit -s`), sin CLA; las decisiones se
toman por consenso perezoso entre mantenedores y los cambios grandes pasan por un RFC:
[GOVERNANCE.md](GOVERNANCE.md), [CONTRIBUTING.md](CONTRIBUTING.md),
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md).

### ariki sobre ariki

ariki se construye bajo sus propios gates desde su primer commit en Rust y se los exige: salud
del código **A++** (98,3), 132 tests unitarios y 10 de punta a punta, y clippy sin advertencias.
El prototipo anterior, escrito sin gates, tenía 89,2 (A-). Desde entonces el código se duplicó y
su salud subió:

| Momento | Líneas de código | Archivos | Salud del código |
|---|---|---|---|
| Prototipo en Python, sin gates | 1.822 | 18 | 89,2 (A-) |
| Reescritura en Rust, primer commit bajo sus propios gates | 3.235 | 31 | 97,3 (A++) |
| 0.3.0, primera versión publicada | 5.140 | 58 | 97,9 (A++) |
| 0.4.1 | 5.372 | 64 | 97,9 (A++) |
| Hoy: formato automático, perfiles de stack, seguridad y dependencias en el push, grafo de código | 6.812 | 97 | 98,3 (A++) |

El gate de stage rechaza un archivo nuevo que parte bajo el puntaje del proyecto, así que las
funcionalidades llegan como módulos pequeños (el grafo de código son ocho archivos de 24 a 78
líneas); el gate de push impide que un archivo que toca pierda terreno; y la revisión, según el
riesgo, encontró bugs reales antes del merge, como una protección contra versiones comprometidas
de Trivy que ejecutaba justo el binario que debía verificar. Medido con kimün 0.53 y el
`.kimun.toml` actual sobre cada commit de main, diciembre de 2026.

Detalles de configuración, arquitectura y archivos generados: [README.md](README.md). Los argumentos: [docs/WHY.md](docs/WHY.md). La
investigación detrás de cada decisión: [docs/STATE_OF_THE_ART.md](docs/STATE_OF_THE_ART.md).
