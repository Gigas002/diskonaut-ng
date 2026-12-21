# diskonaut

The diskonaut binary: the command line, the config file, and the terminal explorer that
draws the scan as a treemap and deletes what the user picks. Scanning, the tree and the
treemap's layout are `diskonaut-core`'s; the look is `diskonaut-tui-ui`'s.

May depend on: `diskonaut-core`, `diskonaut-tui-ui`; restricted libraries: `clap`,
`ratatui`, `toml` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `error` | The flags, the config file and its keys, the errors reported before the screen |
| `ui` | The loop over its ports (an inbox of scanned entries and terminal events, a `Clock`, a `Disk`, a draw function); `input`: events into the actions the keys match |
| `screens/explorer` | The one screen: state and keys (`mod.rs`), `view_model/`, `view/` |
| `widgets` | The title, the bottom lines, a tile's box, the dialogs, the key names |
| `app` | The terminal's setup and restore, the scanner and key-reader threads |
| `testing` | Fakes at the ports and fixtures, for the tests |
