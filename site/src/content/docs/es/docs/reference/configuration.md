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

## Duplicación progresiva

Activa `progressive_duplication = true` en `[gate]` para impedir que crezca la duplicación heredada y bloquear líneas añadidas en bloques duplicados durante el push y en `ariki ci`.

El límite predeterminado sigue en 5 %. Por encima de `max_dup_ratio`, el porcentaje debe mantenerse o bajar frente a una base distinta de HEAD. Incluso por debajo del límite, Kimün bloquea líneas añadidas dentro de duplicados, incluidos cambios en bloques existentes y archivos renombrados. Usa `ariki ci --base origin/main` con una base disponible y confiable. Actualiza todos los clientes antes de activar esta opción. Una medición incompleta bloquea la operación.

Los límites de duplicación definidos en `.kimun.toml` siguen vigentes. Si Kimün rechaza la medición, ejecuta `km dups --show-all --format json` para revisar el motivo. Por ejemplo, una deuda estable del 8 % puede pasar el control progresivo de Ariki y superar un límite independiente del 2 % de Kimün.
