---
title: Worktrees de Git
description: Mantén main limpio y trabaja en ramas aisladas o apiladas con ariki wt.
---

Un worktree de Git es una carpeta separada para cada rama. Trabajar en worktrees mantiene `main` limpio y permite que personas y agentes trabajen en paralelo sin mezclar archivos.

```bash
ariki wt new feat/cart     # fetch, fast-forward a main, nueva rama en ../repo.worktrees/feat-cart
ariki wt new f1 --from f0  # apilada sobre f0: sync sigue a f0 hasta que aterrice en main
ariki wt list              # lista todos los worktrees y cuántos commits están atrás (↓N)
ariki wt sync              # fetch, fast-forward a la base, rebase (sin push) o merge (con push)
ariki wt sync --all        # actualiza todos los worktrees limpios (padres primero)
ariki wt clean             # elimina worktrees ya integrados en main (--dry-run para ver)
```

## Garantías de seguridad

- **`main` está protegido:** hacer commit en una rama de `guard.protected_branches` falla e indica abrir un worktree (se permite el primer commit de un repo nuevo). Se desactiva con `worktree.protect_base = false`.
- **Nunca reescribe historia compartida:** las ramas no publicadas hacen rebase; las publicadas hacen merge firmado (`worktree.update = "merge"` siempre hace merge). Los conflictos se abortan limpiamente.
- **Qué comprueba `clean`:** solo elimina worktrees cuyos commits ya están en la base (merge, rebase o squash). Conserva los worktrees en uso y los que tienen archivos locales. Consulta [qué conserva clean](#qué-conserva-clean).
- **Ramas apiladas:** `ariki wt sync --all` actualiza primero los padres y reasigna la rama a `main` cuando el padre se integra.

## Qué conserva clean

Una rama integrada demuestra que sus commits están a salvo. No dice nada de los archivos que Git ignora, así que `ariki wt clean` también comprueba esto antes de eliminar un worktree:

- **Procesos:** el worktree se queda mientras la carpeta actual de un proceso esté dentro. El informe muestra el nombre y el pid. Ariki ve tus propios procesos y no busca los archivos que tengan abiertos.
- **Archivos ignorados:** el worktree se queda si tiene archivos ignorados que no existen en otro lugar, como `.env` o una base de datos local. Las copias exactas de archivos de la copia principal no cuentan.

Tampoco cuentan las carpetas que una herramienta vuelve a crear, como `node_modules`, `target` o `dist`. `worktree.regenerable` contiene los nombres predeterminados y tu lista la reemplaza. Agrega los tuyos en `.ariki.toml`:

```toml
[worktree]
also_regenerable = ["tmp", "api/bin"] # un nombre en cualquier lugar, o una ruta desde la raíz
```

Si Ariki no puede listar los procesos o los archivos ignorados, conserva el worktree. Ejecuta `ariki wt clean --dry-run` para ver el motivo de cada uno.

Antes de eliminar la carpeta, Ariki vuelve a comprobar el worktree. Git solo puede eliminar la rama si conserva el commit revisado. Un commit posterior protege la rama aunque la carpeta ya se haya eliminado. Ni la vista previa ni la limpieza purgan registros de worktrees ausentes. Un enlace simbólico no demuestra que exista otra copia de un archivo ignorado.

Evita escribir en el worktree durante la limpieza. El sistema de archivos y las referencias de Git no se pueden bloquear juntos.

El informe indica si la carpeta no está disponible. Si otro worktree ya había seleccionado la rama cuando Git la eliminó, Ariki intenta restaurar la referencia ausente sin reemplazar un commit más reciente.

Antes de usar `ariki wt clean`, ejecuta `ariki wt clean --dry-run`. Ariki conserva el worktree si Git emite advertencias al listar archivos o si hay marcas del índice como `assume-unchanged` o `skip-worktree` que pueden ocultar cambios locales. Esto incluye los checkouts parciales con entradas omitidas. Revisa esos archivos por separado. Ariki mantiene las marcas intactas.
