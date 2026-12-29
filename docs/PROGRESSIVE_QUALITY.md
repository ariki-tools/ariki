# Adopting Ariki with inherited debt

Keep the default 5% ceiling in a new repository. When adopting an existing project, measure a clean target first. If that target already exceeds the goal, review the findings with the owners and propose this small change through the normal review process.

```toml
[gate]
max_dup_ratio = 5.0
progressive_duplication = true
```

Run `ariki ci --fresh --base origin/parent` in a clean checkout. Replace the example ref with the actual parent. Record the tool versions, base and head SHAs, both counts, both percentages, target and outcome in CI logs. Keep full Kimün reports private because they may include source text. Recheck the final integrated tree after rebasing or merging the parent.

## How to read the comparison

| Base | Head | Decision |
| --- | --- | --- |
| 12 of 100 | 12 of 100, no new duplicate lines | Inherited debt can pass |
| 12 of 100 | 10 of 100, no new duplicate lines | Reduction can pass |
| 12 of 100 | 14 of 200 | Growth fails even though the ratio falls |
| 12 of 100 | 12 of 100, one copy replaces another | Added lines in a detected block fail |
| 5 of 100 | 5 of 90 | Crossing the target fails |

Kimün identifies duplicate groups. Ariki selects a unique common ancestor, intersects current blocks with added lines and enforces volume and ratio independently. The score comparison uses the same ancestor because it can also flag duplicate growth. Above the target, Kimün's trend gate still runs. Hard limits in `.kimun.toml` remain binding. Check those before adoption, including historical settings that may reject a baseline scan. Missing evidence fails the progressive gate.

Moves and renames are treated as additions. A move of a duplicated block can therefore require cleanup. Generated files can dilute the percentage, never the absolute count. Detection extends only to the files and blocks Kimün actually analyzes. Require independent review of ignore rules, source classification, thresholds and changes to the CI job. The comparison does not certify a policy change. Keep trusted CI configuration outside untrusted contributions where required.

Kimün applies each revision’s tracked `.gitignore` rules to its snapshot. Ariki creates an empty `.git` directory for that purpose. It copies no hooks or local Git settings. Review changes to ignore rules separately because they can change which files count.

## GitLab merge requests

Use a protected runner configuration with reviewed, pinned tools and complete history. This shell example belongs in an existing MR job with `GIT_DEPTH: "0"`. The detached pipeline uses its immutable diff base. For a merged result or train, compare the synthetic revision to its first parent. Verify that the checkout is the pipeline commit. Do not guess a default branch if history is missing.

```sh
set -eu
test "$(git rev-parse HEAD)" = "${CI_COMMIT_SHA:?}"
case "${CI_MERGE_REQUEST_EVENT_TYPE:?}" in
  detached) base=${CI_MERGE_REQUEST_DIFF_BASE_SHA:?} ;;
  merged_result|merge_train) base=$(git rev-parse --verify HEAD^1) ;;
  *) exit 1 ;;
esac
git merge-base --is-ancestor "$base" HEAD
ariki ci --fresh --base "$base"
```

Keep the [GitLab pipeline definitions](https://docs.gitlab.com/ci/pipelines/merge_request_pipelines/) in mind when choosing the range. A pre-push check may use an earlier remote tip. It cannot infer every stacked MR target. Run the explicit MR check as well. The fixed duplication gate in `templates/ci.yml` remains independent.

## Cost and other checks

Use a full clone. In a partial clone Ariki needs Git 2.45 or newer to disable lazy fetching when it lists snapshot trees, reads committed blobs or diffs for duplicate blocks. Those checks require the relevant trees and blobs to be present locally. Each revision streams committed files through one Git process into a private temporary directory. A path collision or a reserved Git directory stops the check. Kimün must report `total_code_lines` and `duplicated_lines` (tested with 0.54.0). Percentages are calculated from these counts.

On clean trees Ariki checks the live counts against the committed HEAD and compares two object snapshots. If the counts disagree, inspect local filters and ignored output. A push with local edits still measures the working tree. CI requires a clean checkout and runs health before project commands to avoid generated output changing the scope. It needs disk space for the regular files of that revision. No checkout filters run. Symlinks and submodules are not materialized. Progressive CI deliberately ignores cached successes. Timing depends on the size of the tree and the other checks. Compare repeated cold jobs on the same runner. Do not reuse a pass after changing the base, scope, policy or scanner version.

- Cognitive complexity already compares changed functions to their previous values at edit and stage. Keep the configured limit.
- Maintainability has a score trend and a separate grade floor. A legacy project below the floor can still fail. Review that independently.
- Coverage depends on the test runner. A successful command is not evidence of coverage. Require a measured report before considering a changed-line policy.
- Secrets, infrastructure and required scanners retain their own controls. Never treat a missing scan as inherited debt.

[SonarQube quality gates](https://docs.sonarsource.com/sonarqube-server/2025.2/quality-standards-administration/managing-quality-gates/introduction-to-quality-gates) distinguish new code and overall quality. Ariki checks detected copies even on small changes. [GitLab Code Quality](https://docs.gitlab.com/ci/testing/code_quality/) compares findings using fingerprints. A percentage alone cannot establish whether the same code is still duplicated.

For an offline experiment on interpreting newly visible matches, see [clone provenance](CLONE_PROVENANCE.md).
