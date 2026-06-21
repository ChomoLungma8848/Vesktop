# finch — native Rust / Wayland-first Discord client (Plan B)

A from-scratch, **text-first** Discord client in native Rust. The goal is to
drop the Web client (the "heavy passenger") and land in the **30–80 MB RAM**
band instead of the SPA's 300–600 MB+.

> **Codename `finch`** — small, light, text-first. Rename freely; the crate
> directories follow the roadmap and the `finch-` prefix maps onto
> home-manager `programs.finch.settings`.

This workspace lives alongside the existing (Electron) Vesktop tree and shares
nothing with it — it is a clean-sheet implementation of "Plan B".

## ⚠️ Read this before running anything

Driving Discord's Gateway/REST with a **user token** is a self-bot and
**violates Discord's Terms of Service**. It carries a real account-ban risk,
and Discord can break or block this project at any time.

- **Use a disposable ALT account only.** Never put a real/main-account token
  anywhere near this code, especially in Phase 1.
- Decide your risk tolerance *before* starting. "A working client" and "never
  losing an account" are in tension.

## The three design principles

1. **Text first.** Voice/video are out of scope for v1 (DAVE E2E + a bespoke
   UDP voice protocol is a separate, months-long project — possibly never).
2. **Validate the most uncertain thing first.** Before any UI, the headless
   Phase 1 PoC proves a user account can actually reach the Gateway. If that
   dies, the project dies — so it goes first.
3. **Memory discipline from day one.** The SQLite disk cache is not a later
   bolt-on; the design keeps almost nothing resident from the start.

## Workspace layout

```
native/
├── protocol/   # Gateway + REST — the layer that talks to Discord   (Phase 1)
├── store/      # SQLite cache + memory discipline                   (Phase 2)
├── core/       # app state + typed event bus (UI⇄plugin seam)       (Phase 2)
├── ui/         # GTK4 + libadwaita views                            (Phase 3)
├── plugins/    # plugin host (WASM/Lua)                             (Phase 5)
└── app/        # the binary that binds it all; Phase 1 PoC lives here
```

## Current status — Phase 0 ✅ + Phase 1 (code complete, untested vs. Discord)

- **Phase 0 — done.** Reproducible dev shell (`flake.nix` pins the toolchain
  from `rust-toolchain.toml` and provides GTK4/libadwaita/pkg-config/Wayland).
  `cargo build` is green across the whole workspace; `cargo clippy` is clean.
- **Phase 1 — implemented, awaiting the go/no-go gate.** The headless PoC is
  written and compiles:
  - REST: `GET /users/@me`, `GET /users/@me/guilds`, `POST /channels/{id}/messages`
    with raw user-token auth (`protocol/src/rest.rs`).
  - Gateway: `zlib-stream` transport (`gateway/inflater.rs`), user-shaped
    IDENTIFY/RESUME (`gateway/identify.rs`), HELLO→IDENTIFY→heartbeat→READY plus
    sequence tracking, op1/op7/op9 handling and RESUME-based reconnect with
    backoff (`gateway/connection.rs`).
  - Live `MESSAGE_CREATE` is parsed and printed.

  **The gate is still open:** none of this has been run against Discord (that
  requires an alt-account token and a deliberate ToS-risk decision). Running the
  PoC successfully — READY + live receive + send — is what flips Phase 1 to
  "passed" and greenlights everything after it.

## Build & run the Phase 1 PoC

With Nix:

```sh
cd native
nix develop
cargo build
```

Without Nix (rustup will honor `rust-toolchain.toml`); a C compiler is needed
for bundled SQLite:

```sh
cd native
cargo build
```

Run the PoC (**alt account only**):

```sh
export DISCORD_TOKEN="<alt-account user token>"
# optional: also verify outbound by sending one message on startup
export POC_SEND_CHANNEL="<channel id>"
export POC_SEND_CONTENT="hello from finch"

RUST_LOG=info cargo run -p finch-app --bin finch-poc
```

A successful run logs `GET /users/@me`, the guild count, `READY as <you>`, and
then streams incoming messages as `[guild … #<channel>] <author>: <text>`.

## Known landmines (documented in code, to verify during the Phase 1 run)

- User IDENTIFY `properties`/superproperties differ from the bot shape and are
  fingerprinted against the REST `User-Agent`; `client_build_number` and
  `capabilities` drift over time (`gateway/identify.rs`).
- Large guilds need **lazy guild subscription (op 14)** for members/presence.
- Unread tracking needs `READ_STATE`; intents behave differently for users.

## Roadmap

| Phase | Scope | State |
|------:|-------|-------|
| 0 | Decisions, Nix flake, workspace skeleton | ✅ done |
| 1 | Headless protocol PoC (REST + Gateway) | ✅ code complete · ⏳ gate |
| 2 | State model + SQLite cache + event bus | scaffolded |
| 3 | Minimal GTK4 UI (read + send), 3-pane, virtualised list | scaffolded |
| 4 | Wayland integration: notifications, tray (ksni), TOML config, CSS theming | planned |
| 5 | Plugin system (WASM via extism/wasmtime, optional Lua) | scaffolded |
| 6 | QoL: rich presence (arRPC-style), attachments, reactions, multi-account | planned |

### Explicitly out of scope
Voice/video, full web-platform parity, complete embed fidelity.
