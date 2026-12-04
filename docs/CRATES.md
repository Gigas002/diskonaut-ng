# The crates

Every crate of diskonaut-ng, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first. The
template's `scripts/check_crates.py` (the `crates` gate) checks every manifest against the
table and the diagram below. The layers and why they exist are in
[ARCHITECTURE.md](ARCHITECTURE.md) §1 and §14; what the code doesn't follow yet is in its
§0, "Migration pending".

The crates sit at the repository root, each in the folder of its name (planned ones
included), not in `crates/`.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        diskonaut[diskonaut]
    end
    subgraph l1 [Design system: no domain logic]
        diskonaut_tui_ui[diskonaut-tui-ui: planned]
    end
    subgraph l2 [Domain and use cases]
        libdiskonaut[libdiskonaut]
    end

    diskonaut --> libdiskonaut
    diskonaut --> diskonaut_tui_ui
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `libdiskonaut` |  |  |  |
| `diskonaut-tui-ui` |  |  | `ratatui` |
| `diskonaut` | `diskonaut-tui-ui`, `libdiskonaut` |  | `clap`, `ratatui`, `toml` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  display protocol, a command line, a file format or a backend. Each may appear only in the
  crates that list it; every other library is free to use by the rules of ARCHITECTURE.md
  §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `ratatui`, `serde_json`, `toml`, `tracing-subscriber`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Crate | Layer | Owns | Never |
| ----- | ----- | ---- | ----- |
| `libdiskonaut` | Domain and use cases | The disk-usage model, scanning, the treemap layout (tiles), formatting; headless | the terminal |
| `diskonaut-tui-ui` (planned) | Design system | The terminal's look: `tokens/` (the theme), `atoms/`, `molecules/`, from plain values | domain types; it never depends on a workspace crate |
| `diskonaut` | Frontend | The binary: cli, config, the loop, input, screens (state, view model, view) and widgets (today `ui/`, `state/`, `messages/`) | scanning, the layout maths |

**Headless first**: everything diskonaut-ng does runs without a UI, so every frontend and the
tests share it and behave the same; a frontend only reads input and draws.
