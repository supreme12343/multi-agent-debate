# 17 — Multi-Agent Debate

Proposer / critic / judge agents with distinct deterministic heuristics
(benefit-seeking, risk-seeking, balanced scoring) debate a proposal over
several rounds and produce a scored verdict. Std-only, offline, no API keys.

## Run

```sh
cargo run
cargo run -- --rounds 3 "Build a local offline backup tool that saves time, tested prototype, 2 week pilot, rollback plan"
cargo test
```

## Example output

```
=== Multi-Agent Debate ===
Proposal: Build a local offline tool that automates backups, ...
[Proposer] 5 benefit signal(s) found; impact rated 8.1/10.
[Critic] 0 risk signal(s) and 0 vague term(s); risk rated 0.0/10.
[Judge] Round 1: running total 8.80/10 (confidence 33%).
...
VERDICT:     APPROVE
```

## License

AGPL-3.0-only. See [../LICENSE](../LICENSE).

## UI

Agent Console (Raylight design, same for all 20 tools): `cargo run --bin ui -- 7878`, then open http://127.0.0.1:7878 — see [UI.md](UI.md).
