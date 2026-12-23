# Ariki roadmap

Ariki should help someone building their first project understand a failing check and help an established team prove what changed in a large repository. [Start with the vision](docs/architecture/vision.md) or [install the released CLI](README.md).

## What to work on next

The numbers below are tracking issues. Each row describes a proposal. The [changelog](CHANGELOG.md) records what actually shipped.

| Work | First useful result | Dependency |
| --- | --- | --- |
| [Inherited duplication](https://github.com/ariki-tools/ariki/issues/54) | Explain what the branch inherited and catch a new copy even when the project grows | Verify the actual branch point and preserve existing budgets |
| [Hook reliability](https://github.com/ariki-tools/ariki/issues/50) | Show which handler needs review and prove a controlled denial | [Live client experiment](docs/rfcs/0004-live-hook-verification.md) |
| [Language profiles](https://github.com/ariki-tools/ariki/issues/51) | Preview exactly which tools each directory needs | [Profile proposal](docs/architecture/language-profiles.md) |
| [Progressive lint](https://github.com/ariki-tools/ariki/issues/52) | Prevent a fix in one method from hiding a new violation in another | Agree on selection before integrating [#44](https://github.com/ariki-tools/ariki/pull/44) |
| [Required checks](https://github.com/ariki-tools/ariki/issues/53) | Separate passed, skipped, unavailable and failed checks | Reconcile [#42](https://github.com/ariki-tools/ariki/pull/42) with fresh evidence for each gate |
| [Cross-client handoffs](https://github.com/ariki-tools/ariki/issues/55) | Resume a task with verifiable results and no inherited permissions | [Outcome attribution](docs/rfcs/0006-hook-outcomes.md) and [handoff proposal](docs/rfcs/0005-session-handoff.md) |

## Working in parallel

Start with independent work on duplication, client evidence and the profile contract. Reconcile shared configuration before extending progressive lint. Validate each change from a downstream checkout before recommending adoption. See the [coordination guide](docs/architecture/governance.md).

Before a stable release, demonstrate a clean install and an upgrade, a repository with inherited debt, a mixed-language repository and a contributor working without an agent. Publish measured results and list unsupported cases.

[Earlier roadmap and deferred ideas](https://github.com/ariki-tools/ariki/blob/8860bbd/docs/ROADMAP.md)
