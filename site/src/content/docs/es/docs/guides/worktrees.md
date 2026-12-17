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
- **`clean` nunca pierde trabajo:** solo elimina worktrees cuyos commits ya están en la base (merge, rebase o squash).
- **Ramas apiladas:** `ariki wt sync --all` actualiza primero los padres y reasigna la rama a `main` cuando el padre se integra.
