# Coordinating a change across clients

Use an issue for the expected outcome and a separate worktree for each change. Before editing shared files, agree who will integrate the configuration, command interface and release notes. An RFC follows the [governance process](../../GOVERNANCE.md).

## Handoff checklist

- Record the base and head revisions, affected files and unresolved decisions.
- Separate synthetic tests from a live client run. A registration alone cannot show whether the client enforced a decision.
- Report which checks ran, which were unavailable and where a reviewer can reproduce the result. Keep private paths, raw payloads and credentials out of reports.
- Recheck evidence after changes to the base, project policy or tool versions. Review permissions in the receiving client.

The integration owner checks overlapping changes, release metadata and English and Spanish documentation. Follow the [release checklist](../LAUNCH.md#release-checklist) after review. A merged proposal alone does not change the installed CLI.
