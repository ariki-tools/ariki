---
title: Reglas de guard
description: Comandos de shell bloqueados o confirmados con una persona antes de que un agente los ejecute.
---

Ariki solo evalúa los comandos que el cliente le envía. Si ves un bloqueo, busca el código entre corchetes. Por ejemplo, `guard.extra-deny` significa que una regla de `[guard].extra_deny` en `.ariki.toml` restringe la operación. Detente y consulta el procedimiento con quien mantiene el proyecto.

La tabla describe cada regla por separado. Los ejemplos son coincidencias habituales. Las opciones, los prefijos y el orden de las reglas pueden cambiar el resultado. Dentro del grupo de operaciones destructivas se usa la primera coincidencia activa. Una solicitud de confirmación puede tener prioridad sobre una prohibición posterior. Comprueba siempre la orden completa con `ariki guard`.

| Regla | Decisión | Detecta |
|---|---|---|
| `guard.no-verify` | **deny** | `--no-verify` en un comando `git`, `git commit -n` |
| `guard.hooks-tamper` | **deny** | `core.hooksPath`, `HUSKY=0`, `LEFTHOOK=0`, `SKIP_HOOKS`, `ARIKI_SKIP`. Se permiten las consultas exactas de solo lectura `git config --get core.hooksPath` |
| `guard.command-approval` | **deny** | `ariki` con `--approve-commands` o `--forget-commands`, y rutas que nombran el directorio de aprobaciones junto a una `/`. No detecta el nombre del directorio sin barra |
| `guard.force-push` | **deny** | `push --force`, `-f`, `+rama` sin `--force-with-lease` ni `--force-if-includes` |
| `guard.force-push-protected` | **deny** | Un push forzado cuando Ariki reconoce una rama protegida, incluso con lease. La regla general `guard.force-push` puede actuar primero. |
| `guard.pipe-to-shell` | **deny** | `curl … \| sh` y tuberías similares hacia shell |
| `guard.rm-root` | **deny** | `rm` recursivo sobre `/`, `~`, `$HOME`, `.`, `..`, `.git`, `*` |
| `guard.system` | **deny** | `chmod 777`, `mkfs.<tipo>`, `dd if=… of=/dev/…` |
| `guard.discard-work` | **ask** | `reset --hard`, `clean -f`, `checkout -- .`, `restore .`, `stash drop`, `stash clear`, con el orden de argumentos indicado cuando el subcomando va justo después de `git` |
| `guard.sudo` | **ask** | `sudo`, `doas` |
| `guard.secret-read` | **ask** | `.env` (no `.env.example`), claves privadas y credenciales cloud o de registros pasadas a lectores comunes como `cat`, `head`, `grep`, `cp` o `curl`. La detección depende del lector y de la sintaxis de los argumentos |
| `guard.push-protected` | **ask** | Un push cuando Ariki reconoce una rama protegida y `block_push_to_protected` está activo. |
| `guard.extra-deny` | **deny** | Tus expresiones regulares en `guard.extra_deny`. Un patrón que no es una expresión regular válida se omite |

**Protege también las ramas en el servidor Git.** Ariki compara partes de los argumentos con `guard.protected_branches`. Puede pasar por alto destinos implícitos, nombres de rama con barras y algunas formas de indicar el destino. El resultado local no garantiza que el destino sea seguro.

Cada una de estas reglas depende de un ajuste en `[guard]`.

| Ajuste | Reglas |
|---|---|
| `block_no_verify` | `guard.no-verify`, `guard.hooks-tamper` |
| `block_force_push` | `guard.force-push` |
| `block_push_to_protected` | `guard.push-protected` |
| `ask_destructive` | `guard.discard-work`, `guard.sudo` |
| `ask_secrets` | `guard.secret-read` |

## Interpretar una decisión

```sh
ariki explain guard.extra-deny
ariki explain guard.sudo --json
ariki guard --json "git status"
```

`explain` consulta el catálogo integrado. Devuelve 0 para reglas conocidas, aunque estén desactivadas. `guard` usa la configuración actual sin ejecutar el comando. Devuelve 0 para `allow` y 1 para `ask` o `deny`. Un error sin decisión válida deja el resultado sin verificar.

En el esquema JSON 1 usa `decision`, `code` y `next_action` para automatizar. `reason` y `guidance` son para lectura. `source` distingue `builtin` de `project`. Si se permite el comando, el código, la acción, el mensaje, el motivo, la orientación y el origen son nulos. `retryable` es falso porque repetir la misma solicitud no cambia la política. Un patrón del proyecto que coincide con la línea de comandos se informa antes que las reglas integradas. El campo `message` indica la posición de la primera entrada del proyecto que coincide, contando desde 1 en el orden de la configuración, sin mostrar el patrón. `requires_human` indica que se necesita la intervención de una persona. Solo `ask` solicita confirmación. Un `deny` sigue bloqueado. En Codex, Ariki bloquea también las solicitudes de confirmación y explica el motivo. Cursor recibe mensajes separados para la persona y el agente.

Si `ariki guard` no puede cargar la configuración, escribe un error breve en stderr sin repetir líneas del archivo ni valores rechazados. Si stdout está vacío, no hay decisión. Detente y revisa los permisos, la sintaxis y los ajustes de `.ariki.toml`.

Los hooks del cliente funcionan de otra manera. Si no pueden cargar la configuración, avisan por stderr y usan los ajustes predeterminados. Las reglas del proyecto como `extra_deny` quedan fuera. Corrige la configuración antes de continuar.

:::note[No reemplaza un sandbox]
Ariki cuida el proceso de calidad; combínalo con el sandbox de tu agente y una capa de seguridad dedicada para código no confiable.
:::
