---
title: Configuración
description: Configura umbrales, linters, escáneres SAST, reglas de guard y revisores en .ariki.toml.
---

`.ariki.toml` guarda solo lo que sobrescribes; cada clave y valor por defecto está en [`templates/ariki.toml`](https://github.com/ariki-tools/ariki/blob/main/templates/ariki.toml). Las claves desconocidas producen error para que una errata nunca desactive un gate en silencio.

## Ejemplo de `.ariki.toml`

```toml
[gate]
fail_below = "A-"            # nota mínima del proyecto en push
cognitive_max = 12           # más estricto que el valor por defecto 15
stale_docs = true            # avisar si cambia código sin actualizar guías vinculadas
push_scope = "changed"       # o "project" para comparar el puntaje global

[commit]
signoff = true               # exigir Developer Certificate of Origin (git commit -s)

[checks]
lint = "cargo clippy --all-targets -- -D warnings"
test = "cargo test --quiet"
# required_sast = "opengrep" # o "semgrep" con archivo de reglas en la raíz

[guard]
extra_deny = ["terraform\\s+destroy", "kubectl\\s+delete\\s+ns"]

[review]
agents = ["claude", "codex"]
models.codex = { deep = "gpt-6" }
```

## Exigir un escáner SAST

Agrega `required_sast = "opengrep"` o `required_sast = "semgrep"` en `[checks]` y versiona `.opengrep.yml` o `.semgrep.yml` en la raíz del repositorio. Con un escáner obligatorio, `ariki push-check`, el hook `pre-push` y `ariki ci` analizan desde un checkout limpio y bloquean si falta la herramienta, las reglas o hay hallazgos.
