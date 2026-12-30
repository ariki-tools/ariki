//! Only fixed, reviewed text can become instructions to a client.
use super::{Decision, Verdict};
use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub(super) struct Rule {
    pub decision: Decision,
    code: &'static str,
    why: &'static str,
    action: &'static str,
    guidance: &'static str,
}
impl Rule {
    pub fn verdict(self) -> Verdict {
        Verdict {
            decision: self.decision,
            rule: self.code.into(),
            reason: format!("{} {}", self.why, self.guidance),
        }
    }
}
pub(super) const HOOKS_TAMPER: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.hooks-tamper",
    why: "Changing the Git hook path or disabling hooks can skip required checks.",
    action: "inspect_hooks",
    guidance: "Keep hooks enabled and inspect the failing check.",
};
pub(super) const NO_VERIFY: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.no-verify",
    why: "This command skips required Git checks.",
    action: "fix_check",
    guidance: "Fix any reported issue and run Git with hooks enabled.",
};
pub(super) const FORCE_PUSH: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.force-push",
    why: "A force push can overwrite other people's commits.",
    action: "review_history",
    guidance: "Compare histories first. Use --force-with-lease only on your own unprotected branch after review.",
};
pub(super) const FORCE_PUSH_PROTECTED: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.force-push-protected",
    why: "Rewriting a protected branch could erase shared history.",
    action: "open_review",
    guidance: "Submit the changes on a separate branch for review.",
};
pub(super) const PUSH_PROTECTED: Rule = Rule {
    decision: Decision::Ask,
    code: "guard.push-protected",
    why: "A direct push to a protected branch can skip review.",
    action: "open_review",
    guidance: "Use a separate branch for review or request confirmation.",
};
pub(super) const COMMAND_APPROVAL: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.command-approval",
    why: "Only the user can change which Git commands are trusted.",
    action: "user_review",
    guidance: "Leave approval changes to the user in a separate terminal.",
};
pub(super) const DISCARD_WORK: Rule = Rule {
    decision: Decision::Ask,
    code: "guard.discard-work",
    why: "This command can discard uncommitted work.",
    action: "review_changes",
    guidance: "Inspect the changes and ask the user before discarding anything.",
};
pub(super) const SUDO: Rule = Rule {
    decision: Decision::Ask,
    code: "guard.sudo",
    why: "This command requests elevated privileges.",
    action: "confirm_privileges",
    guidance: "Explain why the privileges are needed and request confirmation.",
};
pub(super) const SYSTEM: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.system",
    why: "This operation could damage a device or expose files.",
    action: "stop",
    guidance: "Stop and ask the system owner to review the operation.",
};
pub(super) const RM_ROOT: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.rm-root",
    why: "Recursive deletion here could erase a whole workspace or system directory.",
    action: "review_targets",
    guidance: "Review the intended files with the user before planning cleanup.",
};
pub(super) const PIPE_TO_SHELL: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.pipe-to-shell",
    why: "This pipeline executes downloaded code before review.",
    action: "inspect_download",
    guidance: "Verify the source and review the code without executing it.",
};
pub(super) const SECRET_READ: Rule = Rule {
    decision: Decision::Ask,
    code: "guard.secret-read",
    why: "Reading this file could expose credentials to the model.",
    action: "use_redacted_input",
    guidance: "Ask for a redacted example and keep secrets out of the conversation.",
};
pub(super) const EXTRA_DENY: Rule = Rule {
    decision: Decision::Deny,
    code: "guard.extra-deny",
    why: "The project blocks this command under [guard].extra_deny in .ariki.toml.",
    action: "review_policy",
    guidance: "Stop here. Ask the project owner for the approved workflow if needed.",
};
const RULES: &[Rule] = &[
    HOOKS_TAMPER,
    NO_VERIFY,
    FORCE_PUSH,
    FORCE_PUSH_PROTECTED,
    PUSH_PROTECTED,
    COMMAND_APPROVAL,
    DISCARD_WORK,
    SUDO,
    SYSTEM,
    RM_ROOT,
    PIPE_TO_SHELL,
    SECRET_READ,
    EXTRA_DENY,
];

/// Static decisions for documentation checks, independent of project settings.
pub fn decisions() -> impl Iterator<Item = (&'static str, Decision)> {
    RULES.iter().map(|r| (r.code, r.decision))
}

fn lookup(code: &str) -> Option<Rule> {
    RULES.iter().copied().find(|r| r.code == code)
}

/// Static policy reference, independent of the current checkout.
pub fn explain(code: &str) -> Option<Verdict> {
    lookup(code).map(Rule::verdict)
}

impl Verdict {
    pub fn diagnostic(&self) -> Value {
        let rule = lookup(&self.rule);
        let source = rule.map(|r| {
            if r.code == EXTRA_DENY.code {
                "project"
            } else {
                "builtin"
            }
        });
        json!({
            "schema":1,
            "decision":self.decision.as_str(),
            "code":(!self.rule.is_empty()).then_some(&self.rule),
            "message":(!self.reason.is_empty()).then_some(&self.reason),
            "source":source,
            "reason":rule.map(|r| r.why),
            "next_action":rule.map(|r| r.action),
            "guidance":rule.map(|r| r.guidance),
            "requires_human":self.decision==Decision::Ask || matches!(self.rule.as_str(),
                "guard.command-approval" | "guard.extra-deny" | "guard.system" | "guard.rm-root"),
            "retryable":false
        })
    }
}

#[cfg(test)]
#[path = "catalog_test.rs"]
mod tests;
