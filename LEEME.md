# ariki

**Gates de calidad, barandas y observabilidad para agentes de programación.** Una sola
instalación configura Claude Code, Codex, Antigravity (`agy`) y Cursor, además del propio git, para
que todo lo que escribe un agente se revise lo antes y lo más barato posible, y nada bajo tu
estándar llegue a un push.

*Ariki* significa *jefe* en rapa nui: el que mantiene a todo el equipo trabajando bien. Está
construido sobre [kimün](https://kimun.tools) (`km`) y se complementa con
[lonko](https://github.com/lnds/lonko), la TUI para vigilar sesiones de Claude Code.
Sitio: [ariki.tools](https://ariki.tools) · [English](README.md).

## Feedback escalonado: primero lo más acotado y rápido

| Nivel | Cuándo | Qué corre | Tiempo típico |
|---|---|---|---|
| 0 · edición | el agente escribe un archivo | linters de ese archivo · funciones con complejidad cognitiva sobre 15 | ~25 ms + linter |
| 1 · cambio | el agente dice que terminó (hook Stop) | los cambios sin commit contra HEAD: linters, secretos, kimün por archivo y por función | < 1 s |
| 1 · stage | `git commit` | **solo el stage**, exactamente lo que va a contener el commit, contra HEAD | < 1 s |
| 2 · push | `git push` | kimün completo contra la base del push: tendencia y piso del puntaje, duplicación, seguridad de infra, enlaces muertos en docs, presupuesto de contexto de agentes, impacto · tus tests | segundos |
| 3 · revisión | push, cuando el riesgo lo amerita | revisión agéntica: nada, un modelo rápido o un panel de proveedores en paralelo | 0 – minutos |
| 4 · CI | pull request | el nivel 2 otra vez, como fuente de verdad | — |

El gate del stage extrae cada archivo en stage desde el índice y desde HEAD a directorios
temporales y los compara archivo por archivo y función por función. Un archivo falla si empeora y
queda bajo el puntaje del proyecto; una función falla si cruza el límite de complejidad o crece
estando sobre él. El código no tocado, lo borrado y lo que no está en stage nunca lo hacen fallar.

Cuando un gate falla dentro de un agente, los hallazgos vuelven al modelo (recortados, para ahorrar
tokens) y sigue trabajando hasta corregirlos. Nunca queda atrapado: tras tres paradas bloqueadas
seguidas, se le deja terminar.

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
dispersión, rutas sensibles (auth, cripto, migraciones, CI, infra, pagos), llamadores sin tests
(`km impact`) y la caída del puntaje de kimün. Bajo 25 no gasta tokens; bajo 60 usa un agente con
modelo rápido; desde 60, todos los agentes configurados con modelo profundo, en paralelo. Un
hallazgo de severidad `block_on` (por defecto `critical`) bloquea el push.

## Observabilidad

Cada hook, gate y revisión queda en una base SQLite local (`~/.local/share/ariki/ariki.db`), y la
statusline registra cuánto cuesta cada sesión de Claude Code. Nada sale de tu máquina.
`ariki stats` muestra qué reglas se disparan, cuánto tarda cada gate y cuánto cuesta cada modelo
por cada 100 líneas. `ariki otel` imprime la configuración para enviar la telemetría propia de
Claude Code y Codex a cualquier backend OTLP.

## Instalación

Requisitos: git (2.54+ para hooks con nombre) y kimün (0.53+). ariki es un solo binario. Sin Homebrew: `curl -fsSLO https://ariki.tools/install.sh && sh install.sh`, que verifica el checksum del binario.

```bash
brew install ariki-tools/tap/ariki     # también instala kimün
ariki setup --yes                      # git, kimün, gitleaks y los linters de tus lenguajes
cd tu-repo
ariki init                             # configura git y cada CLI de agente que encuentre
ariki doctor                           # qué está instalado y qué está configurado
ariki statusline --install             # opcional: la statusline en ~/.claude/settings.json
```

`ariki init` es idempotente y no pisa nada: solo reemplaza entradas que ya llaman a `ariki hook`.
Los hooks de git son hooks con nombre (`ariki-stage`, `ariki-commit-msg`, `ariki-push`) en
`.ariki/hooks.gitconfig`, así que conviven con lefthook, husky, just o lo que uses.

## Comunidad

Licencia MIT. Los aportes se firman con DCO (`git commit -s`), sin CLA; las decisiones se
toman por consenso perezoso entre mantenedores y los cambios grandes pasan por un RFC:
[GOVERNANCE.md](GOVERNANCE.md), [CONTRIBUTING.md](CONTRIBUTING.md),
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md).

ariki se exige a sí mismo sus gates: nota **A++** en kimün (97,3), 47 tests y clippy sin
advertencias.

Detalles de configuración, arquitectura y archivos generados: [README.md](README.md). Los argumentos: [docs/WHY.md](docs/WHY.md). La
investigación detrás de cada decisión: [docs/STATE_OF_THE_ART.md](docs/STATE_OF_THE_ART.md).
