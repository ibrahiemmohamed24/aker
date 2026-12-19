use aker_core::{Effect, Policy, Request, Rule, decide};

fn main() {
    let policy = Policy {
        rules: vec![
            Rule {
                tool: "read_orders".into(),
                effect: Effect::Allow,
            },
            Rule {
                tool: "refund".into(),
                effect: Effect::RequireApproval,
            },
            Rule {
                tool: "delete_product".into(),
                effect: Effect::Deny,
            },
        ],
    };

    for tool in ["read_orders", "refund", "delete_product", "drop_database"] {
        let request = Request {
            agent: "demo-agent".into(),
            tool: tool.into(),
        };
        println!("{tool:<16} -> {:?}", decide(&policy, &request));
    }
}
