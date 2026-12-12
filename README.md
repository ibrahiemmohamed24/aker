<p align="center">
  <img src="assets/logo.png" alt="Aker" width="180">
</p>

<h1 align="center">Aker</h1>

<p align="center">A gateway that decides what AI agents are allowed to do inside your systems.</p>

---

## The problem

Companies want AI agents that act, not just suggest: update a price, refund a customer, send a message, adjust stock. Very few are willing to give a language model write access to their production systems, because an agent can make mistakes, can be tricked by instructions hidden in an email or a document, can leak customer data, and usually leaves no clear record of what it did and why.

## The idea

Aker sits between agents and the systems they work on. An agent never touches a database or a tool directly; every request goes through Aker first, which decides whether it is:

- **allowed**, and passes it on,
- **denied**, and blocks it,
- **held for approval**, and asks a human before continuing.

Every decision is written to an audit log.

## Status

Early development. Nothing here is usable yet.

## Layout

| Crate | What it is |
|---|---|
| `aker-core` | Pure decision logic: takes a request and a policy, returns a decision. No network, no files, no clock. |
| `aker` | The binary: talks to agents and tools, writes the audit log, sends approval requests. |

## The name

In ancient Egyptian belief, Aker guarded the gates of the horizon. He was drawn as two lions sitting back to back, one watching what comes in and one watching what goes out.
