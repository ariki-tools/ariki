---
title: Reglas de guard
description: Comandos de shell bloqueados o confirmados con una persona antes de que un agente los ejecute.
---

Ariki solo evalúa los comandos que el cliente le envía. Si ves un bloqueo, busca el código entre corchetes. Por ejemplo, `guard.extra-deny` significa que una regla de `[guard].extra_deny` en `.ariki.toml` restringe la operación. Detente y consulta el procedimiento con quien mantiene el proyecto.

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

## Interpretar una decisión

```sh
ariki explain guard.extra-deny
ariki explain guard.sudo --json
ariki guard --json "git status"
```

`explain` consulta el catálogo integrado. Devuelve 0 para reglas conocidas, aunque estén desactivadas. `guard` usa la configuración actual sin ejecutar el comando. Devuelve 0 para `allow` y 1 para `ask` o `deny`. Un error sin decisión válida deja el resultado sin verificar.

En el esquema JSON 1 usa `decision`, `code` y `next_action` para automatizar. `reason` y `guidance` son para lectura. `source` distingue `builtin` de `project`. Si se permite el comando, el código, la acción, el motivo, la orientación y el origen son nulos. `retryable` es falso porque repetir la misma solicitud no cambia la política. El campo `message` identifica la regla por su posición en la lista, contando desde 1, sin mostrar el patrón. `requires_human` indica que se necesita la intervención de una persona. Solo `ask` solicita confirmación. Un `deny` sigue bloqueado. En Codex, Ariki bloquea también las solicitudes de confirmación y explica el motivo. Cursor recibe mensajes separados para la persona y el agente.

:::note[No reemplaza un sandbox]
Ariki cuida el proceso de calidad; combínalo con el sandbox de tu agente y una capa de seguridad dedicada para código no confiable.
:::
