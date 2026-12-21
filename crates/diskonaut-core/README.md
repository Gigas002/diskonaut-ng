# diskonaut-core

diskonaut's library, without a terminal: the folder tree and its sizes, the scan that fills
it (`dua-core`), the treemap layout of a folder's entries and the board that selects among
them, sizes and text for display, and the ports a frontend drives. The binary
(`diskonaut`) draws the board and turns keys into moves.

May depend on: no workspace crate, and none of the restricted libraries
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `model` | `FileTree`, `Folder`, `File`: the scanned tree, where the user is in it, what was deleted |
| `scan` | `scan_folder`, `scan_into_tree`: the parallel walk |
| `tiles` | `Board`, `TreeMap`, `Tile`: entries laid out by size; the selection and zoom |
| `format` | `DisplaySize`, `truncate_middle`, `truncate_end` |
| `os` | Running as root; the size an entry takes on disk |
| `clock` | The `Clock` port: `SystemClock`, and `ManualClock` for tests |
| `disk` | The `Disk` port: removing an entry (`RealDisk`) |
