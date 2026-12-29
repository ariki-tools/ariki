---
title: Activar hooks
description: Conecta Ariki con Git y tus agentes de código sin reemplazar tus gestores de hooks ni linters actuales.
---

Un hook es un comando que se ejecuta automáticamente ante un evento como editar, hacer commit o hacer push. Parte con el árbol limpio en una rama propia dentro de un repositorio de confianza:

```bash
git switch -c chore/ariki
ariki init
ariki doctor
git hook list pre-commit
git hook list pre-push
git status --short
```

En Git 2.54+ busca `ariki-stage` y `ariki-push`. Revisa cada archivo generado antes de agregarlo. Cada clon registra sus propios hooks locales de Git.

Para conservar los créditos actuales, configura [`agent_attribution = "preserve"`](/es/docs/reference/configuration/#firmas-de-ia) en la sección `[commit]` antes de ejecutar `ariki init`.

## Archivos generados

| Archivo | ¿Versionar? | Qué hace |
|---|---|---|
| `.ariki.toml` | sí | Umbrales e interruptores (solo lo que cambia respecto a los valores por defecto) |
| `.git/config` | no | Hooks locales con nombre `ariki-stage`, `ariki-commit-msg`, `ariki-push` y `ariki-index` |
| `justfile` | sí | Tareas del ecosistema (`just test`, `just lint`, `just fmt`, `just ci`); si existe solo se lee |
| `.kimun.toml` | sí | Analizador de salud calibrado para tu repositorio (`km init`) |
| `.claude/settings.json`, `.codex/hooks.json`, `.agents/hooks.json`, `.cursor/hooks.json` | sí | Hooks de agentes, fusionados con tu configuración existente |
| `AGENTS.md`, `CLAUDE.md` | sí | Ariki añade una instrucción sobre créditos de IA en `AGENTS.md` para Codex, Cursor y Antigravity. Para Claude Code usa `.claude/settings.json`. |
| `.github/workflows/ariki.yml` | sí | Con `--ci`: controles de push en cada pull request |

:::note[Por qué los hooks de Git viven en `.git/config` local]
Un archivo versionado incluido mediante `include.path` permitiría que cualquier rama defina `core.fsmonitor` o ejecute comandos al hacer checkout. `ariki doctor` advierte sobre esos includes y `ariki init` migra el formato anterior a 0.3.
:::

## Respeta tu configuración existente

`ariki init` inspecciona el repositorio antes de escribir, agrega solo lo que falta e informa lo que conservó:

- **Gestores de hooks:** husky, lefthook, pre-commit, simple-git-hooks y lint-staged siguen funcionando. En commit, Ariki lee su configuración y evita duplicar linters (y gitleaks) que ya corren.
- **Estilo y formateadores:** si existe configuración de eslint o prettier, corre desde `node_modules/.bin` en vez de biome; `[tool.black]` sin ruff usa black en vez de `ruff format`.
- **Comandos:** detecta `just`, `npm`, `make` o los comandos habituales del ecosistema (`cargo clippy`, `go vet`).
- **Ajustes de agentes**. `ariki init` añade los comandos de Ariki que faltan y conserva los hooks existentes, su orden, filtros y tiempos de espera. Revisa los ajustes personalizados y duplicados con `ariki doctor --hooks`. Si el JSON es inválido, Ariki detiene la instalación y deja el archivo intacto sin crear una copia de seguridad.
- **Statusline:** mantiene tu barra arriba salvo que pases `--replace`.

Por seguridad, la instalación se detiene si un archivo de configuración de hooks seleccionado o su directorio inmediato es un enlace simbólico. Si Ariki detecta un comando ambiguo como `$HOME/bin/ariki hook codex stop`, revisa el archivo antes de volver a intentarlo. Usa `ariki` directamente o una ruta absoluta literal al ejecutable. Si la ruta contiene espacios, enciérrala entre comillas simples. Un handler de Ariki mal anidado o sin el tipo requerido también detiene la instalación.

Si `ariki doctor --hooks` muestra `invalid handler (review)`, revisa la estructura del evento. Si muestra `ambiguous launcher (review)`, revisa el comando indirecto antes de instalar. Por ejemplo, un grupo válido de Codex dentro de `hooks.Stop` se ve así.

```json
{"hooks":[{"type":"command","command":"ariki hook codex stop","timeout":180}]}
```
