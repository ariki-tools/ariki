# Language profile design questions

[Proposed RFC 0007](https://github.com/ariki-tools/ariki/pull/49) covers selection. The table describes examples for review before adopting a default.

| Repository | Expected evidence |
| --- | --- |
| Markdown and an agent settings file | JSON metadata alone should not install a JavaScript toolchain |
| A Python service and a Ruby service | The setup preview should name each selected tool, its directory and the reason |
| An existing project with a pinned formatter | Prefer the declared tool and show how Ariki resolved its version |
| A disabled linter with a progressive comparison rule | The rule should never enable the linter |

Test the preview against actual calls to a simulated installer. Run the plan twice, then compare the actions with doctor, edit, stage and CI. Verify an older configuration before proposing migration instructions. Keep [tool selection](../../ROADMAP.md) separate from deciding which findings block a change.
