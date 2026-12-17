---
title: Quickstart
description: Run your first manual check with Ariki in under two minutes, without an AI account or hook changes.
---

Start with Git in a project you trust. You can check a change without an AI account. Project commands can run code on your machine, so inspect unfamiliar projects first.

## 1. Install Ariki

```bash
brew install ariki-tools/tap/ariki     # macOS and Linux; brings git and kimün too
```

Need another install method? See [Install & tools](/docs/getting-started/install/).

## 2. Inspect your repository

Run `ariki doctor` and `ariki guide` in your project folder. `ariki guide` looks at Git and suggests one next step without running project tests or installing anything.

```bash
ariki doctor
ariki guide
```

## 3. Check an uncommitted edit

Make a small edit on a branch (for example, changing a button label), then inspect it:

```bash
git diff
ariki check
```

Read the first finding. If a function has too many branches, extract one decision into a named helper, run `ariki check` again, and verify the behavior with a test. An empty report only covers the checks that ran.

## 4. Check what you stage for commit

Select files with `git add` and check only the stage:

```bash
git diff --cached
ariki check --stage
```

When you are ready for automatic checks on every edit, commit, and push, continue to [Enable hooks](/docs/getting-started/enable-hooks/).
