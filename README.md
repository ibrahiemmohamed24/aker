<p align="center">
  <img src="assets/logo.png" alt="Aker" width="180">
</p>

<h1 align="center">Aker</h1>

<p align="center">A gateway that decides what AI agents are allowed to do inside your systems.</p>

<p align="center">
  <a href="https://github.com/ibrahiemmohamed24/aker/actions/workflows/ci.yml"><img src="https://github.com/ibrahiemmohamed24/aker/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="License: Apache-2.0"></a>
</p>

---

## The problem

Companies want AI agents that act, not just suggest: update a price, refund a customer, send a message, adjust stock. Very few are willing to give a language model write access to their production systems, because an agent can make mistakes, can be tricked by instructions hidden in an email or a document, can leak customer data, and usually leaves no clear record of what it did and why.

## The idea

Aker sits between agents and the systems they work on. An agent never touches a database or a tool directly; every request goes through Aker first, which decides whether it is:

- **allowed**, and passes it on,
- **denied**, and blocks it,
- **held for approval**, and asks a human before continuing.

Two rules shape every decision:

- **Deny by default.** If no rule covers a request, it does not happen.
- **The strictest rule wins.** When rules disagree, deny beats approval, and approval beats allow, whatever order they were written in.

## Status

Early development. Not ready for production use.

What works today:

- The decision core, covered by unit tests.
- Policies loaded from a TOML file. Unknown fields or values reject the whole file, so a typo can never silently change a rule.
- Continuous integration: formatting, lints and tests run on every push.

## Try it

You need a recent stable Rust toolchain.

```sh
git clone https://github.com/ibrahiemmohamed24/aker.git
cd aker
cargo run -- policies/example.toml
```

A policy looks like this:

```toml
# Anything not listed here is denied.

[[rules]]
tool = "read_orders"
effect = "allow"

[[rules]]
tool = "refund"
effect = "require_approval"

[[rules]]
tool = "delete_product"
effect = "deny"
```

## Layout

| Path | What it is |
|---|---|
| `crates/aker-core` | Pure decision logic: takes a request and a policy, returns a decision. No network, no files, no clock. |
| `crates/aker` | The binary: reads the policy file, and will talk to agents and tools, write the audit log and send approval requests. |
| `policies/` | Example policy files. |

## Roadmap

- Human approval for held requests
- Conditions inside rules, such as limits on amounts
- The gateway itself: receiving agent requests over the network
- An append-only audit log, with a way to undo changes
- A sandbox for any code an agent runs
- Inspecting what comes back from systems before it reaches the model

## The name

In ancient Egyptian belief, Aker guarded the gates of the horizon. He was drawn as two lions sitting back to back, one watching what comes in and one watching what goes out.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
