//! The decision core of Aker.
//! Pure logic: no network, no files, no clock.

/// What an agent is asking to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub agent: String,
    pub tool: String,
}

/// What a single rule says should happen.
/// Declaration order matters: each variant is stricter than the one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    Allow,
    RequireApproval,
    Deny,
}

/// One line in the policy: which tool, and what to do with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub tool: String,
    pub effect: Effect,
}

/// The whole policy: a list of rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    pub rules: Vec<Rule>,
}

/// The final answer for one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    RequireApproval { reason: String },
    Deny { reason: String },
}

/// Decide what to do with a request.
/// No matching rule means deny. If several rules match, the strictest wins.
pub fn decide(policy: &Policy, request: &Request) -> Decision {
    let strictest = policy
        .rules
        .iter()
        .filter(|rule| rule.tool == request.tool)
        .map(|rule| rule.effect)
        .max();

    match strictest {
        None => Decision::Deny {
            reason: format!("no rule covers tool `{}`", request.tool),
        },
        Some(Effect::Allow) => Decision::Allow,
        Some(Effect::RequireApproval) => Decision::RequireApproval {
            reason: format!("tool `{}` needs human approval", request.tool),
        },
        Some(Effect::Deny) => Decision::Deny {
            reason: format!("tool `{}` is denied by policy", request.tool),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(tool: &str) -> Request {
        Request {
            agent: "test-agent".into(),
            tool: tool.into(),
        }
    }

    fn rule(tool: &str, effect: Effect) -> Rule {
        Rule {
            tool: tool.into(),
            effect,
        }
    }

    #[test]
    fn unknown_tool_is_denied() {
        let policy = Policy::default();
        assert!(matches!(
            decide(&policy, &request("anything")),
            Decision::Deny { .. }
        ));
    }

    #[test]
    fn allowed_tool_is_allowed() {
        let policy = Policy {
            rules: vec![rule("read", Effect::Allow)],
        };
        assert_eq!(decide(&policy, &request("read")), Decision::Allow);
    }

    #[test]
    fn deny_beats_allow_in_any_order() {
        let a = Policy {
            rules: vec![rule("x", Effect::Allow), rule("x", Effect::Deny)],
        };
        let b = Policy {
            rules: vec![rule("x", Effect::Deny), rule("x", Effect::Allow)],
        };
        assert!(matches!(decide(&a, &request("x")), Decision::Deny { .. }));
        assert!(matches!(decide(&b, &request("x")), Decision::Deny { .. }));
    }

    #[test]
    fn approval_beats_allow() {
        let policy = Policy {
            rules: vec![
                rule("refund", Effect::Allow),
                rule("refund", Effect::RequireApproval),
            ],
        };
        assert!(matches!(
            decide(&policy, &request("refund")),
            Decision::RequireApproval { .. }
        ));
    }

    #[test]
    fn strictness_order_is_locked() {
        assert!(Effect::Allow < Effect::RequireApproval);
        assert!(Effect::RequireApproval < Effect::Deny);
    }
}
