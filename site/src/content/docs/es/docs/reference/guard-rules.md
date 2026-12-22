---
title: Reglas de guard
description: Comandos de shell bloqueados o confirmados con una persona antes de que un agente los ejecute.
---

Antes de cualquier comando de shell que ejecute un agente (~15 ms), Ariki lo evalúa contra estas reglas. Prueba cualquier comando con `ariki guard "…"`.

| Regla | Decisión | Detecta |
|---|---|---|
| `guard.no-verify` | **deny** | `--no-verify`, `git commit -n` |
| `guard.hooks-tamper` | **deny** | `core.hooksPath`, `HUSKY=0`, `LEFTHOOK=0`, `SKIP_HOOKS` |
| `guard.command-approval` | **deny** | `ariki` con `--approve-commands` o `--forget-commands`, y rutas que nombran el directorio de aprobaciones junto a una `/`. No detecta el nombre del directorio sin barra |
| `guard.force-push` | **deny** | `push --force`, `-f`, `+rama` sin `--force-with-lease` |
| `guard.force-push-protected` | **deny** | Cualquier force push a `guard.protected_branches` |
| `guard.pipe-to-shell` | **deny** | `curl … \| sh` y tuberías similares hacia shell |
| `guard.rm-root` | **deny** | `rm` recursivo sobre `/`, `~`, `.`, `..`, `.git`, `*` |
| `guard.system` | **deny** | `chmod 777`, `mkfs`, `dd of=/dev/…` |
| `guard.discard-work` | **ask** | `reset --hard`, `clean -f`, `checkout -- .`, `stash drop` |
| `guard.sudo` | **ask** | `sudo`, `doas` |
| `guard.secret-read` | **ask** | Lectura de `.env` (no `.env.example`), claves privadas y credenciales cloud |
| `guard.push-protected` | **ask** | Push directo a `main` (con `block_push_to_protected`) |
| `guard.extra-deny` | **deny** | Tus expresiones regulares en `guard.extra_deny` |

:::note[No reemplaza un sandbox]
Ariki cuida el proceso de calidad; combínalo con el sandbox de tu agente y una capa de seguridad dedicada para código no confiable.
:::
