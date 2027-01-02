---
title: Worktrees
description: Keep main clean and work on isolated or stacked branches with ariki wt.
---

A Git worktree is a separate folder for a branch. Working in worktrees keeps `main` clean and lets humans and agents run parallel tasks without mixing files.

```bash
ariki wt new feat/cart     # fetch, fast-forward main, new branch in ../repo.worktrees/feat-cart
ariki wt new f1 --from f0  # stacked on f0: sync tracks f0 until f0 lands in main
ariki wt list              # list every worktree and how far behind base (↓N)
ariki wt sync              # fetch, fast-forward base, rebase (unpushed) or merge (pushed)
ariki wt sync --all        # update every clean worktree (parents first)
ariki wt clean             # remove worktrees whose work is already in main (--dry-run to preview)
```

## Safety guarantees

- **`main` is protected:** Committing on a branch in `guard.protected_branches` fails with instructions to open a worktree (the very first commit of a new repo is allowed). Disable with `worktree.protect_base = false`.
- **Shared history is never rewritten:** Unpushed branches rebase; pushed branches receive a signed-off merge (`worktree.update = "merge"` always merges; `"rebase"` always rebases). Conflicts abort cleanly.
- **What `clean` checks:** A worktree is removed only when its commits are in the base (merged, rebased, or squashed). Uncommitted changes, unlanded commits, empty branches, worktrees in use and local files are kept. See [what clean keeps](#what-clean-keeps).
- **Stacked branches:** `ariki wt sync --all` updates parent branches first and automatically re-parents a branch to `main` once its parent lands.
- **Local-only repos:** Without a remote, land a branch from the main checkout with `git merge --ff-only feat/cart`.

## What clean keeps

A merged branch proves that its commits are safe. It says nothing about files that Git ignores, so `ariki wt clean` also checks these before removing a worktree:

- **Processes:** the worktree stays while the current folder of a process is inside it. The report shows the name and the pid. Ariki sees your own processes and does not look for files they hold open.
- **Ignored files:** the worktree stays if it has ignored files that exist nowhere else, such as `.env` or a local database. Exact copies of files in the main checkout do not count.

Folders that a tool rebuilds, such as `node_modules`, `target` or `dist`, do not count either. `worktree.regenerable` holds the default names and your list replaces it. Add your own in `.ariki.toml`:

```toml
[worktree]
also_regenerable = ["tmp", "api/bin"] # a name anywhere, or a path from the root
```

If Ariki cannot list the processes or the ignored files, it keeps the worktree. Run `ariki wt clean --dry-run` to see the reason for each one.

Cleanup rechecks the checkout before removal. Git can delete the branch only at the inspected commit. A later commit keeps the branch even if the folder is already gone. Neither preview nor cleanup prunes records of missing worktrees. A symbolic link cannot establish that an ignored file has another copy.

Avoid concurrent writes during cleanup. The filesystem and Git references cannot be locked together.

If the checkout directory is unavailable, the report says so. If another checkout already selected the branch when Git deleted it, Ariki tries to restore the missing reference without replacing a newer commit.

Before using `ariki wt clean`, run `ariki wt clean --dry-run`. Cleanup keeps a checkout if Git warns during a file listing or if index flags such as `assume-unchanged` or `skip-worktree` can hide local changes. This includes sparse checkouts with skipped entries. Review those files separately. Ariki leaves the flags intact.
