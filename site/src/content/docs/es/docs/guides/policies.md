---
title: Políticas de equipo
description: Exige controles obligatorios fijados entre varios repositorios con ariki policy y ariki ci --policy.
---

Los proyectos individuales pueden omitir las políticas y empezar con `ariki guide`. Usa una política cuando varios repositorios deben cumplir los mismos controles obligatorios sin depender de la configuración del proyecto ni de cuentas de agentes.

## 1. Aprovisionar una política

Guarda el archivo de política, los binarios y las reglas en un volumen confiable de solo lectura fuera del checkout. Usa rutas absolutas y calcula resúmenes SHA-256 en minúsculas con `shasum -a 256 ARCHIVO`:

```toml
schema = 1

[[checks]]
id = "history"
provider = "gitleaks"
executable = "/opt/checks/gitleaks"
sha256 = "<resumen del binario>"
rules = "/opt/checks/gitleaks.toml"
rules_sha256 = "<resumen de reglas>"
timeout_seconds = 60

[[checks]]
id = "maintainability"
provider = "external"
executable = "/opt/checks/maintainability"
sha256 = "<resumen del adaptador>"
timeout_seconds = 90
```

## 2. Inspeccionar y ejecutar

```bash
ariki policy --file /opt/checks/team.toml --explain --json
ariki policy --file /opt/checks/team.toml --base "$BASE_SHA" --policy-sha256 "$POLICY_SHA256" --json
ariki ci --policy /opt/checks/team.toml --base "$BASE_SHA" --policy-sha256 "$POLICY_SHA256"
```

- `--explain` valida rutas, resúmenes SHA-256 y permisos de ejecución sin correr proveedores.
- La ejecución requiere un checkout limpio con historial completo en `BASE..HEAD`.
- `ariki policy` ignora la configuración del proyecto; úsalo en CI protegida para aportes no confiables.
- `ariki ci --policy` evalúa primero la política y luego corre los controles del proyecto desde cero.

Consulta el contrato completo de proveedores en [`docs/policy.md`](https://github.com/ariki-tools/ariki/blob/main/docs/policy.md).
