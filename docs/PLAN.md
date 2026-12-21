# Plan: diskonaut

## Goal

Bring diskonaut onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing anything a user sees: the same keys, the same
screens cell for cell, the same config, flags and exit codes, the same scanning. Done when
§0 lists no pending item and `scripts/gates.sh`, with the `crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included (`dua-core` 7); dependabot groups
all updates into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md)):

- One loop instead of four threads trading messages: it reads one inbox (scanned entries,
  the end of the scan, keys and resizes) with a timeout, and runs the 100 ms scanning
  animation and the 250 ms flashes (a red path, the space freed) as timers on an injected
  clock. The scanner and the key reader stay threads that fill the inbox.
- Deleting goes through a `Disk` port of libdiskonaut, so it is tested with a fake.
- The screen draws where the old code drew, and nowhere else: a key that changed nothing
  draws nothing, as before.
- Keys are resolved against the keybinds once, into the set of actions they match; the
  screen applies each mode's order of precedence, as before.
- The title's "running as root" comes from a flag read at start, not an OS call while
  drawing.

## Interface

Unchanged: [README.md](../README.md).

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libdiskonaut | `model/`, `scan/`, `tiles/`, `format/`, `os/` | As today, documented |
| libdiskonaut | `clock/` | The `Clock` port (`SystemClock`, `ManualClock`) |
| libdiskonaut | `disk/` | The `Disk` port: removing an entry (`RealDisk`) |
| diskonaut-tui-ui | `tokens/` | The theme: tiles, dialogs, the title, the bottom line |
| diskonaut-tui-ui | `atoms/` | Text measuring, box-drawing lines that join, the too-small message |
| diskonaut-tui-ui | `molecules/` | The grid of boxes from plain cells; a dialog box |
| diskonaut | `cli/`, `config/`, `error/` | As today |
| diskonaut | `ui/` | The loop over its ports (inbox, clock, disk, draw); `input/`: keys into actions |
| diskonaut | `screens/explorer/` | The modes and what keys do; `view_model/`; `view/` |
| diskonaut | `widgets/` | The title, the bottom line, a tile's text, the dialogs, the key hints |
| diskonaut | `app/` | The terminal's setup and restore, the scanner and key threads, the loop run |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The split changes what is drawn | Every frame of 296 scripted sessions (37 scripts through scanning, keys, dialogs, deleting, resizing; 4 terminal sizes; both size modes) on a fixture tree, captured before the refactor and compared after | Nothing ships until they're identical |
| `dua-core` 7 scans differently | The same totals, entry counts and read failures as 6 on two real trees | Done (8ab6062) |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated (`dua-core` 7), dependabot grouped (8ab6062).
- [x] 1.2 Workspace lints for every crate; libdiskonaut's public API documented.
- [x] 1.3 libdiskonaut: the `Clock` and `Disk` ports.
- [x] 1.4 `diskonaut-tui-ui`: tokens, atoms, molecules, each tested on its own.
- [x] 1.5 The loop with its ports in `ui/`, `screens/explorer` as state + view model +
      view, `widgets/`, the fakes; `messages/`, `state/`, `input/` and the old `ui/` removed.
      Done when the frames are identical.
- [x] 1.6 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 8ab6062: same scan results; 5 % faster on `/usr/share`.
- 1.2 d1dfe84.
- 1.3: deleting goes through `RealDisk` already; the clock is used from step 1.5.
- 1.3 fdc5b07.
- 1.4: the binary draws with the moved atoms already (text, lines, the too-small
  message); the frames are identical. The grid and the dialogs are used from step 1.5.
  A dialog no longer panics below 50 columns (it takes half the width there too); the
  too-small screen kept that from happening.
- 1.5: the 2804 frames of 296 scripted sessions (4 sizes, both size modes, scanning,
  every key, every dialog, deleting, resizing) are identical, the one before a red path
  or a flash aside (it was replaced by the effect at the same moment). Run in a
  pseudo-terminal on a scratch folder, deleting shows "Deleting" and removes the file,
  Esc at the top turns the path red and back, and `q` `y` exits 0.
- 1.6: `scripts/gates.sh` passes with the `crates` gate; `stress.sh 20`: 20 x 3 test
  binaries, no failures. Release builds are stripped (`[profile.release]`); `deploy.yml`
  already stripped its binary. Only `libdiskonaut` is published to crates.io, as before, so
  the publish order is unchanged.
