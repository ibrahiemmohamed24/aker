use std::{env, fs};

use aker_core::{Policy, Request, decide};
use anyhow::{Context, Result};

fn main() -> Result<()> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| "policies/example.toml".to_string());

    let text = fs::read_to_string(&path)
        .with_context(|| format!("could not read policy file `{path}`"))?;
    let policy = Policy::from_toml(&text)?;

    println!("loaded {} rules from {path}", policy.rules.len());

    for tool in ["read_orders", "refund", "delete_product", "drop_database"] {
        let request = Request {
            agent: "demo-agent".into(),
            tool: tool.into(),
        };
        println!("{tool:<16} -> {:?}", decide(&policy, &request));
    }

    Ok(())
}
