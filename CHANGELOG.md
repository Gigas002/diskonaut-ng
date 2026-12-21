# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The crates moved into `crates/`, each in the folder of its name.
- **Breaking**: `libdiskonaut` is now `diskonaut-core` (Rust path
  `diskonaut_core`); depend on `diskonaut-core` instead.
- Tags no longer publish to crates.io for now: a release is on GitHub only.

## [0.14.0] - 2026-12-08

### Added

- libdiskonaut: `clock` (`Clock`, `SystemClock`, `ManualClock`) and `disk` (`Disk`, `RealDisk`), the ports a frontend is tested through.
- `-x` / `--one-file-system` (and `[base] one-file-system`) stays on the scanned folder's filesystem, like `du -x`: `diskonaut -x /` no longer walks `/proc` (where `-a` counted `/proc/kcore` as 128T), `/sys`, other disks or network mounts. In libdiskonaut, `ScanOptions` has a matching `one_file_system` field.

### Changed

- Dependency bumps: `dua-core` 5 → 7.
- Pressing the parent key at the top of the scan repeatedly keeps the path red until 250 ms after the last press, instead of flickering once per press.
- Unknown keys in the config file (`apparent_size` for `apparent-size`, a misspelled action) are an error instead of being ignored silently.

### Fixed

- Folders could show fewer files than their size and count said: when the parallel scan reported a folder after entries inside it, the folder was replaced by an empty one (744 folders of a 116k-entry scan). Their files were missing from the treemap and could not be deleted, and later deletions could underflow the counts.
- diskonaut crashed on file and folder names that aren't UTF-8 (valid on Linux, e.g. Latin-1 names from old archives): when asked to delete one, and at start-up when the scanned folder's own path had one. They are now shown lossily.
- Text is measured in terminal columns instead of bytes: non-ASCII names (Cyrillic, CJK, accents) were shortened although they fit, the delete prompt centered them wrongly (and debug builds panicked), and error messages with non-ASCII text crashed the error box. A selected name too long for the bottom line is shortened instead of not shown.
- A folder that doesn't exist (or a panic) left the terminal in raw mode, with no echo and no line editing, until `reset`. The folder is now checked before the terminal is touched, raw mode is always left again, and a panic restores the terminal before its message. Errors go to stderr.
- Piping diskonaut's output (`diskonaut | less`) hung for seconds, then panicked and left the terminal raw; it now refuses with an error.
- Keybinds to an uppercase letter or a shifted symbol (`delete = "D"`, `quit = "?"`) never fired, because terminals report those with Shift held; `shift+a` likewise. `Ctrl+C`-style names with capitals are accepted.
- The controls line said `<BACKSPACE> - delete` although delete is `d` (since 0.12.2), and every on-screen hint (controls line, `(y/n)`, `<ESC> to dismiss`) showed the default keys even when the config changed them; they now show the configured keys.
- Files with several hard links were counted once per link, so folders using them (git's helpers, ostree/flatpak, `cp -l` backups) looked bigger than they are. Like `du`, a file's space is now counted once; the other links are listed with no size.
- A symlink whose target no longer exists couldn't be deleted ("No such file or directory").

## [0.13.0] - 2026-09-04

### Changed

- Directory walk: **`jwalk` → `dua-core`**.
- `ratatui`'s `crossterm` feature is used instead of a direct `crossterm` dependency.
- `README.md` trimmed down.
- Dependency bumps: `clap` 4.6.5 → 4.6.6, `thiserror` 2.0.18 → 2.0.20, `toml` 1.1.2+spec-1.1.0 → 1.1.4+spec-1.1.0, `ratatui` 0.30.0 → 0.30.2, `actions/checkout` 6 → 7, `codecov/codecov-action` 6 → 7.

### Fixed

- TUI not rendering on initial start, caused by a race between the stdin event-reader thread and the terminal's cursor-position query during startup.

### Added

- `docs/ARCHITECTURE.md`.

## [0.12.2] - 2026-05-28

### Added

- TOML config (`version = 1`, `[base]`, `[keybinds]`) with default `~/.config/diskonaut/config.toml` and `-c` / `--config` override; see `example/config.toml`.
- `libdiskonaut` uses the repository root `README.md` on [crates.io](https://crates.io/crates/libdiskonaut).

### Changed

- Delete keybind: `Backspace` → `d`.

### Removed

- `-x` / `--disable-delete-confirmation` CLI flag; deletions always require confirmation.

## [0.12.1] - 2026-05-28

### Changed

- Fixed `Deploy` job

## [0.12.0] - 2026-05-28

### Added

- Cargo workspace with **`libdiskonaut`** (scan, model, treemap, formatting) and **`diskonaut`** (CLI + TUI).
- Unit tests colocated per module (`tests.rs` siblings) in both crates.
- GitHub Actions CI: `fmt`, `typos`, `cargo deny`, `clippy`, `test`, and `doc` workflows.
- Block-usage sizing on Unix via `rustix` / `st_blocks` (replaces the `filesize` crate).
- CLI flags unchanged in spirit: `-a` / `--apparent-size`, `-x` / `--disable-delete-confirmation`, optional scan path argument.

### Changed

- Rust **2024** edition (workspace).
- TUI stack: **`tui` → `ratatui`** (with `crossterm` 0.29).
- CLI: **`structopt` → `clap` v4** (derive).
- Errors: **`failure` → `thiserror`** at crate boundaries.
- POSIX helpers: **`nix`, `filesize` → `rustix`** (e.g. admin / root indicator).
- Directory walk: **`jwalk` 0.8**.

### Removed

- **Windows** support (`winapi`, Windows-specific OS code, and Windows CI).
- **`insta`** snapshot / integration UI tests (replaced by focused unit tests; manual TUI smoke test for UI).
- Dependencies dropped as part of the migration: `failure`, `structopt`, `nix`, `filesize`, `tui`.
