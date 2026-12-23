# Idea: Weather display (external companion vs. offline contract)

Status: idea capture — **blocked by privacy contract as an in-app feature**.

## Problem

The user asked to show local weather alongside system, network, and VPN info.

## Conflict with project constraints

`pulse` enforces a strict offline/no-network contract (FR-036): `scripts/privacy-strace.sh` fails if `pulse`, `pulse tui`, or `pulse explain` opens any internet socket. Fetching live weather requires an outbound HTTP request to an external weather API, which directly violates that guarantee and introduces API availability, location privacy, and TLS/HTTP dependency issues (zero new crates rule in `Cargo.lock`).

## Recommended alternative

Keep `pulse` 100% offline and combine `pulse status --json` with a tiny external shell/bar script (e.g., for Waybar, tmux, or Hyprland) that merges local system metrics with whatever weather source the user chooses.

If in-app weather is still desired later, it would need an explicit contract amendment and a strictly opt-in, off-by-default path (for example, reading a pre-fetched local cache file written by a user timer, rather than making network calls inside `pulse` itself).

## Constraints

- Do not add HTTP/TLS crates or outbound sockets to the default `pulse` binary.
- `scripts/privacy-strace.sh` must continue to pass unchanged for `pulse`, `pulse tui`, and `pulse explain`.
