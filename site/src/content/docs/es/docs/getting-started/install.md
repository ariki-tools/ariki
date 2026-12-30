---
title: Instalación y herramientas
description: Instala Ariki en macOS o Linux y conoce los linters, escáneres de seguridad y analizadores que coordina.
---

Ariki es un único binario. Requiere **git 2.54+** (para hooks con nombre) y **kimün 0.53+** (`km`) para medir la salud del código; todo lo demás es opcional.

## Instalar

### Homebrew (recomendado)

```bash
brew install ariki-tools/tap/ariki     # macOS y Linux; incluye git y kimün
```

### Script de instalación

Descarga el instalador, revísalo y ejecútalo. Elige el binario para tu máquina, verifica su suma SHA-256 e instala en `~/.local/bin`:

```bash
curl -fsSLO https://ariki.tools/install.sh
less install.sh
sh install.sh
```

### Desde el código fuente

```bash
cargo install --git https://github.com/ariki-tools/ariki
```

### Instalar herramientas para tu repositorio

Deja que Ariki muestre o instale las herramientas útiles para los lenguajes de tu repositorio. Usa Homebrew o cargo, nunca `sudo`, y sin `--yes` solo muestra el plan:

```bash
ariki setup          # ver el plan
ariki setup --yes    # instalar herramientas recomendadas
ariki doctor         # ver versiones instaladas y configuración
```

## Actualizaciones automáticas con Homebrew

Ariki deja las actualizaciones automáticas desactivadas por defecto. Para mantener Ariki y Kimün al día en tu equipo, ejecuta `ariki updates daily`. Al iniciar la primera sesión de un asistente después de 24 horas, Ariki consulta las actualizaciones en segundo plano. La primera sesión tras configurar esta opción puede hacerlo de inmediato. Todas las sesiones comparten un bloqueo y la fecha del último intento, incluso si falló. Una sesión que empieza en un repositorio donde la revisión de hooks de Git muestra una alerta no programa actualizaciones; consulta [Revisa los hooks de Git antes de instalar](/es/docs/troubleshooting/#revisa-los-hooks-de-git-antes-de-instalar).

```bash
ariki updates                              # consultar preferencias y último resultado
ariki updates daily                        # Ariki y Kimün
ariki updates session --tools ariki,kimun,gitleaks,ast-grep,just
ariki updates off                          # dejar de programar actualizaciones
```

Elige herramientas que ya hayas instalado con Homebrew. Cada comando con un modo reemplaza la selección. Homebrew también puede actualizar dependencias. Si una terminal sigue usando una versión anterior, revisa `ariki doctor` y `which -a ariki km`. La siguiente invocación mediante un enlace de Homebrew usará la versión nueva. Los procesos en curso conservan la versión con la que arrancaron.

La configuración se guarda en `~/.config/ariki/updates.toml` y vale para todos tus proyectos. El modo por sesión comprueba cada evento de inicio, incluso al reanudar si el cliente envía otro inicio. El modo diario necesita una sesión que lo active. Si solo usas Git, actualiza manualmente con tu gestor de paquetes. Esta versión admite las rutas estándar de Homebrew en macOS y Linux.

## Proyectos con un gestor de hooks de Git

Usa `ariki init --no-git-hooks` para configurar los asistentes y los archivos del proyecto sin tocar los hooks de Git. Se conservan también los hooks de Ariki registrados previamente. Revisa `git hook list pre-commit` y elige un único lugar para ejecutar la comprobación del commit. Sin `--no-git-hooks`, `ariki init` se detiene con un error mientras `ariki doctor --hooks` informe una alerta sobre hooks de Git.

`ariki setup --yes` ahora verifica Git y Kimün antes de detectar las herramientas de cada lenguaje. Revisa el plan con `ariki setup`. Si Homebrew pide confianza, revisa la fórmula antes de autorizarla. Ariki nunca concede confianza a un tap automáticamente.

### Cómo se eligen las herramientas

Ejecuta `ariki setup` desde un repositorio de confianza para ver el plan. Ariki revisa los archivos de Git y los nuevos que Git no ignora. Omite enlaces simbólicos y directorios de dependencias como `node_modules`, `vendor`, `.venv` y `target`. Git y Kimün siguen siendo requisitos. Los controles de seguridad se mantienen.

- Un archivo de configuración de un agente no requiere un entorno JavaScript. Para JSON o JSONC, Ariki solo recomienda Biome si el proyecto lo configura.
- Un archivo YAML solo recomienda Actionlint si está directamente en `.github/workflows/`. Por ejemplo, si cambias la versión de macOS en `.github/workflows/ci.yml`, Ariki sigue recomendando Actionlint porque se guía por la ruta del archivo.
- Si el plan está incompleto, el comando devuelve un código de error. Con `--yes`, puede instalar herramientas de otras carpetas antes de informar del error.
- Para TypeScript en un paquete con ESLint, restaura las dependencias de ese paquete. Si fijaste Ruff en la configuración de mise, instala la versión del proyecto.

Esta selección cubre las recomendaciones de instalación. Los controles de calidad siguen usando su configuración actual. Si no se puede leer el inventario o una configuración necesaria, corrige el problema y vuelve a revisar el plan.

## Herramientas

Ariki no analiza código por sí mismo. Decide cuándo corre cada herramienta, sobre qué alcance y qué respuesta vuelve a ti o a tu agente. Solo corren las herramientas instaladas; si falta una opcional se omite con un aviso.

| Herramienta | Para qué | Niveles | `ariki setup` |
|---|---|---|---|
| [git](https://git-scm.com) 2.54+ | Hooks con nombre junto a cualquier gestor de hooks (en versiones anteriores usa hooks clásicos) | stage, push | requerido |
| [kimün](https://kimun.tools) 0.53+ (`km`) | Salud del código, complejidad cognitiva, duplicación, problemas de infraestructura, enlaces muertos, presupuesto de contexto e impacto | edición, stage, push, revisión | requerido |
| [gitleaks](https://github.com/gitleaks/gitleaks) | Secretos en el stage y en los cambios del agente | cambio, stage | recomendado |
| [ast-grep](https://ast-grep.github.io) | Errores típicos de agentes en líneas agregadas (tests enfocados/omitidos, catch vacíos, debuggers, stubs `todo!()`), reglas `sgconfig.yml` y grafo de llamadas | edición, cambio, stage, revisión | recomendado |
| [golangci-lint](https://golangci-lint.run), [squawk](https://squawkhq.com), [zizmor](https://docs.zizmor.sh), [typos](https://github.com/crate-ci/typos), [buf](https://buf.build) | Perfiles de stack: Go, migraciones Postgres, seguridad de workflows, ortografía y Protobuf (`buf lint`), cuando el proyecto los configura o fija en mise | edición, stage | de tu proyecto |
| [shfmt](https://github.com/mvdan/sh) | Formato de scripts shell cuando está configurado en `.editorconfig` o fijado en mise | edición, stage | de tu proyecto |
| [opengrep](https://opengrep.dev), [trivy](https://trivy.dev) | Seguridad en push sobre lo modificado: opengrep (`.opengrep.yml`/`.semgrep.yml`), trivy para Dockerfiles, IaC y lockfiles (rechaza 0.69.4–0.69.6) | push, ci | de tu proyecto |
| [osv-scanner](https://google.github.io/osv-scanner/), [cargo-deny](https://embarkstudios.github.io/cargo-deny/) | Dependencias al cambiar lockfiles: osv-scanner (vulnerabilidades nuevas vs base) y cargo-deny (avisos, licencias y fuentes por workspace) | push, ci | de tu proyecto |
| [ruff](https://docs.astral.sh/ruff/) | Lint y formato de Python | edición, stage | si hay Python |
| [biome](https://biomejs.dev) | JS, TS, JSON y CSS (salvo que uses eslint/prettier) | edición, stage | si hay JS/TS |
| [shellcheck](https://www.shellcheck.net), [rubocop](https://rubocop.org), [hadolint](https://github.com/hadolint/hadolint), [actionlint](https://github.com/rhysd/actionlint) | Shell, Ruby, Dockerfiles y workflows de GitHub Actions | edición, stage | si aplica |
| rustfmt, gofmt, dart format | Formato de Rust, Go y Dart | edición, stage | del toolchain |
| eslint, prettier, black | Estilo propio de JS/TS o Python cuando está configurado | edición, stage | de tu proyecto |
| [just](https://just.systems) | Tareas del proyecto (`just lint`, `just test`, `just ci`) | push, ci | recomendado |
| [gh](https://cli.github.com) | Estado de commit en GitHub para `ariki ci --signoff` | ci | tuyo |
| claude, codex, agy, cursor-agent | Agentes conectados y revisores en modo headless | todos, revisión | tuyos |
