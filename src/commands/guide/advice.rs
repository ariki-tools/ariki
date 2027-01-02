use super::action::Action;

impl Action {
    pub(super) fn advice(self, task: super::Task) -> &'static str {
        use Action::*;
        match self {
            OpenProject => {
                "Open your project folder in a terminal. If it is a new project, run git init there. Then run ariki guide again."
            }
            ResolveConflicts => {
                "Resolve the conflicts listed by git status before checking your changes."
            }
            ReviewDiff => {
                "You have changes both inside and outside the next commit. Use git status --untracked-files=normal to find new files. Review git diff and git diff --cached for tracked files. Some linters read the working copy."
            }
            CheckStage => {
                "Run ariki check --stage to review what you prepared for the next commit."
            }
            Check if matches!(task, super::Task::Impact) => {
                "Run git status --untracked-files=normal and ariki check to review pending files. A Git diff can miss new files."
            }
            Check => {
                "Run ariki check to review your changes. Fix the first problem it reports, then run it again."
            }
            FirstChange => {
                "Create a project file, then run ariki check to review your first change."
            }
            Ci => {
                "Your working tree is clean. In a project you trust, run ariki ci to check the last commit and run project commands."
            }
            CompareReport => {
                "Choose a trusted local base independently of any report. Replace BASE with that revision. If you saved a report, replace report.json in ariki handoff --base BASE < report.json. A match checks Git revisions only. For fresh evidence in a trusted project, run ariki ci --fresh --base BASE."
            }
            CheckoutStats => {
                "Run ariki stats --current-checkout to see activity for this checkout, excluding other worktrees. An empty report cannot tell you whether checks ran."
            }
            InspectHooks => {
                "Run ariki doctor --hooks to inspect registrations and local evidence. Verify the outcome in your client before relying on a hook."
            }
            ImpactHead => {
                "Run ariki graph impact to look for callers affected by tracked changes since HEAD. Verify the candidates in context."
            }
            ImpactBase => {
                "Choose the intended comparison revision. Replace BASE in ariki graph impact --base BASE. Verify candidate callers before changing them."
            }
        }
    }
}
