# diskonaut-tui-ui

diskonaut's terminal design system, on `ratatui`: the look and the reusable pieces. **No
disk logic**: it depends on no workspace crate, and every piece takes plain values
(rectangles, text, a few flags), so it is tested on its own. The binary (`diskonaut`)
builds its widgets and its screen from it.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

Three levels, each built only from those below it (docs/ARCHITECTURE.md §4.1):

| Level | Module | What |
| ----- | ------ | ---- |
| tokens | `tokens::theme` | tiles (file, folder, selected), small files, dialogs (danger, neutral, warning), the title, the bottom line |
| atoms | `atoms::text` | text width in columns; centring |
| | `atoms::lines` | box-drawing lines that join into junctions; boxes, plain or filled |
| | `atoms::too_small` | the message shown when the terminal is too small |
| molecules | `molecules::grid` | boxes that share borders, each with a name and a size; the selection; the corner of small files |
| | `molecules::dialog` | a filled box in the middle of the screen with centred lines |

Paths name the level (`diskonaut_tui_ui::molecules::grid::Grid`); the crate root
re-exports nothing.
