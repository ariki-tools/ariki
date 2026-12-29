# Governance

Ariki is a community project. This document says who decides what, and how to become one
of them. It is short on purpose, and it changes through the same process it describes.

## Roles

- **Contributors**: anyone who opens an issue, a pull request, a review or a field report.
- **Maintainers** (`@ariki-tools/maintainers`, listed in [MAINTAINERS.md](MAINTAINERS.md)):
  review and merge pull requests, cut releases, triage issues and keep the gates green.
- **Lead maintainer**: breaks ties while the project has fewer than three maintainers.

A contributor becomes a maintainer after sustained, quality contributions (as a guide: ten
merged pull requests or equivalent reviews over at least three months), nominated by a
maintainer and accepted without objection by the others within a week. Maintainers who are
inactive for six months move to emeritus and can return by asking.

## Decisions

- **Pull requests.** Merge when required checks pass (including Kimün and DCO),
  an independent AI review is complete, maintainers have resolved objections and
  a maintainer explicitly approves. Record the review outcome and approval in the PR.
  The sole maintainer can approve their own work in a comment. With multiple maintainers,
  someone other than the author must approve. AI reviewers advise. Maintainers decide.
  No minimum wait applies, even for changes to defaults or rules.
- **RFCs for what affects every user**: a new default gate or guard rule, a change to the hook
  protocol, the configuration format or the data Ariki records. Open a pull request adding
  `docs/rfcs/NNNN-title.md` (motivation, design, alternatives, how we will measure it). A maintainer must
  explicitly accept the proposal in the pull request before implementation. The same
  review requirements apply. Silence does not count as approval.
- **Evidence over opinion.** Proposals to change thresholds or rules should bring data:
  `ariki stats --json` from real use, before and after.
- **Voting.** If discussion cannot resolve an objection, decide by a simple majority of maintainers; the lead maintainer
  breaks ties.

## Growing up

When there are at least three active maintainers from at least two organizations, they form a
steering group that replaces the lead maintainer's tie-break. If the project grows beyond what
volunteers can steward, the maintainers may propose moving it to a neutral foundation by RFC.

## Contributions and licensing

Code is MIT-licensed. There is no CLA: every commit carries a `Signed-off-by:` line under the
[Developer Certificate of Origin](https://developercertificate.org/) (`git commit -s`), checked in
CI. Copyright stays with each contributor.
