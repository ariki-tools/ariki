---
title: Instalación y herramientas
description: Instala Ariki en macOS o Linux, consulta qué herramientas necesita tu proyecto y comprueba qué controles se ejecutaron.
---

Elige un método de instalación. Homebrew incluye Git y Kimün. Si usas el script o Cargo, comprueba esos dos requisitos por separado.

## Instalar

### Homebrew (recomendado)

```bash
brew install ariki-tools/tap/ariki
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

## Herramientas

[Requisitos](#qué-necesito) · [Por lenguaje](#cómo-se-eligen-las-herramientas) · [Instalación](#instalar-herramientas-para-tu-repositorio) · [Verificación](#qué-controles-se-ejecutaron)

**Empieza con una vista previa.** En un proyecto Git de confianza, ejecuta este comando para ver qué encontró Ariki y qué propone instalar. Puedes consultar el plan sin instalar nada.

```bash
ariki setup
```

Por ejemplo, si usas Homebrew y falta Ruff en un proyecto Python, podrías ver esta línea.

`→ brew install ruff` — Ruff analiza y da formato al código Python.

- **✓ Disponible** — Ariki encontró el comando.
- **→ Propuesta** — revisa el paquete y el comando de instalación.
- **✗ Requiere atención** — revisa la versión y tu `PATH` o instala la herramienta manualmente.
- **⚠ Aviso** — lee el motivo. Si el plan está incompleto, corrige el inventario o la configuración y vuelve a consultarlo.

### ¿Qué necesito?

**Requisitos de instalación** · [Git](https://git-scm.com) 2.54+ admite hooks con nombre. [Kimün](https://kimun.tools) 0.53+ (`km`) mide mantenibilidad, complejidad y duplicación. Las versiones anteriores de Git tienen soporte limitado para hooks clásicos.

**Recomendadas para cualquier proyecto**

- [Gitleaks](https://github.com/gitleaks/gitleaks) busca secretos expuestos en ediciones de agentes, cambios preparados y commits en CI.
- [ast-grep](https://ast-grep.github.io) detecta patrones como pruebas omitidas en líneas nuevas, aplica reglas del proyecto y ayuda a encontrar llamadas a funciones.
- [just](https://just.systems) ejecuta tareas del proyecto. Ariki puede detectar `just lint` y `just test`.

### Cómo se eligen las herramientas

Ariki examina los archivos rastreados y los nuevos que Git no ignora. Omite enlaces simbólicos y directorios como `node_modules`, `vendor`, `.venv` y `target`. En un monorepo, revisa la configuración de cada paquete y las versiones fijadas con mise.

<details class="tool-group"><summary>Python · Ruff y Black</summary>

Para archivos `.py`, Ariki puede recomendar [Ruff](https://docs.astral.sh/ruff/) para analizar y dar formato. Si configuras [Black](https://black.readthedocs.io/) en `[tool.black]`, puede proponer Black para el formato y Ruff para el análisis. Respeta la versión de Ruff fijada por el proyecto.

</details>

<details class="tool-group"><summary>JavaScript, TypeScript, CSS y JSON · Biome, ESLint, Prettier</summary>

JavaScript, TypeScript o CSS pueden activar una recomendación de [Biome](https://biomejs.dev). Si el paquete configura ESLint o Prettier, restaura sus dependencias. JSON y JSONC solo sugieren Biome si ya está configurado. Un README y un JSON de agente por sí solos no requieren herramientas de JavaScript.

</details>

<details class="tool-group"><summary>Ruby, shell y Docker · RuboCop, ShellCheck, Hadolint</summary>

Ariki puede proponer [RuboCop](https://rubocop.org) para Ruby, [ShellCheck](https://www.shellcheck.net) para scripts de shell y [Hadolint](https://github.com/hadolint/hadolint) para Dockerfiles. Instala [shfmt](https://github.com/mvdan/sh) si lo configuras en `.editorconfig` o fijas su versión con mise.

</details>

<details class="tool-group"><summary>GitHub Actions · Actionlint y zizmor</summary>

Solo los archivos YAML situados directamente en `.github/workflows/` activan la recomendación de [Actionlint](https://github.com/rhysd/actionlint). Instala [zizmor](https://docs.zizmor.sh) si el proyecto lo configura para revisar la seguridad de los flujos.

</details>

<details class="tool-group"><summary>Rust, Go, Dart, SQL, Protobuf y ortografía</summary>

Usa `rustfmt`, `gofmt` o `dart format` del entorno del lenguaje. Instala las herramientas que configure tu proyecto para paquetes Go ([golangci-lint](https://golangci-lint.run)), migraciones PostgreSQL ([Squawk](https://squawkhq.com)), Protobuf ([Buf](https://buf.build)) y ortografía ([typos](https://github.com/crate-ci/typos)).

</details>

<details class="tool-group"><summary>Seguridad y dependencias · herramientas del proyecto para push y CI</summary>

- [Opengrep](https://opengrep.dev) busca hallazgos nuevos con `.opengrep.yml` o `.semgrep.yml`. [Semgrep](https://semgrep.dev) puede sustituirlo si Opengrep no está instalado ni fijado.
- [Trivy](https://trivy.dev) revisa Dockerfiles, infraestructura y archivos de bloqueo en busca de hallazgos graves o críticos. Ariki rechaza las versiones 0.69.4 a 0.69.6.
- Si cambian los archivos de bloqueo, [OSV-Scanner](https://google.github.io/osv-scanner/) compara vulnerabilidades con la base. [cargo-deny](https://embarkstudios.github.io/cargo-deny/) revisa alertas, prohibiciones, licencias y fuentes en los espacios de trabajo Rust afectados.

</details>

<details class="tool-group"><summary>Agentes de programación y estado en GitHub</summary>

Puedes usar Ariki sin IA. Instala `claude`, `codex`, `agy` o `cursor-agent` según tu integración. [GitHub CLI](https://cli.github.com) (`gh`) publica el estado del commit con `ariki ci --signoff`.

</details>

### Instalar herramientas para tu repositorio

Si apruebas el plan completo, ejecuta el siguiente comando. Para instalar solo algunas herramientas, usa tu gestor de paquetes. Ariki prefiere Homebrew y admite Cargo para algunos paquetes. Nunca ejecuta `sudo` ni concede confianza a un tap por ti.

```bash
ariki setup --yes
```

Ariki comprueba primero Git y Kimün. Si falta un requisito o el plan está incompleto, devuelve un código distinto de cero. Algunas herramientas podrían haberse instalado. Incluso con código cero pueden faltar herramientas opcionales.

### ¿Qué controles se ejecutaron?

Ejecuta `ariki doctor` para ver qué está disponible. Luego ejecuta `ariki check` sobre un cambio guardado. Contrasta los resultados con la [configuración del proyecto](/es/docs/reference/configuration/). Instalar una herramienta por sí solo no vuelve obligatorio un control.

Para [CI local](/es/docs/guides/local-ci/), trabaja en un proyecto de confianza y una rama con los cambios confirmados y el directorio limpio. `ariki ci --strict --json` puede ejecutar pruebas del proyecto y falla si hay pasos no disponibles. Revisa por separado los controles omitidos. El modo estricto no activa los controles deshabilitados.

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
