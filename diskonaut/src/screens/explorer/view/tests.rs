use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::ffi::OsStrExt;

use crate::config::{KeyBinding, Keybinds};
use crate::screens::explorer::{ExplorerScreen, Mode};
use crate::testing::{draw, file, scanned, screen_with, terminal, text};

fn mode_name(mode: &Mode) -> &'static str {
    match mode {
        Mode::Loading => "Loading",
        Mode::Normal => "Normal",
        Mode::ScreenTooSmall => "ScreenTooSmall",
        Mode::DeleteFile(_) => "DeleteFile",
        Mode::ErrorMessage(_) => "ErrorMessage",
        Mode::Exiting { .. } => "Exiting",
        Mode::WarningMessage => "WarningMessage",
    }
}

/// Every screen at every size, with names wider in bytes than in columns (Cyrillic, CJK,
/// emoji) and longer than any terminal: drawing must never panic (it would leave the
/// terminal in raw mode).
#[test]
fn drawing_never_panics() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path();
    let names = [
        "a".repeat(200),
        "ж".repeat(100),
        "漢字".repeat(40),
        "🦀".repeat(60),
        "x".to_string(),
    ];
    for (i, name) in names.iter().enumerate() {
        file(&dir.join(name), 4096 * (i + 1));
    }
    fs::create_dir(dir.join("ü".repeat(120))).unwrap();
    // Not UTF-8 (Latin-1 "été"): valid on Linux, shown lossily.
    File::create(dir.join(OsStr::from_bytes(b"\xe9t\xe9")))
        .and_then(|mut f| f.write_all(&[0u8; 8192]))
        .unwrap();
    let latin1_folder = dir.join(OsStr::from_bytes(b"d\xe9j\xe0"));
    file(&latin1_folder.join("inside"), 16384);

    let sizes = (1..60u16)
        .step_by(4)
        .flat_map(|w| (1..20u16).step_by(3).map(move |h| (w, h)))
        .chain(
            (60..200u16)
                .step_by(13)
                .flat_map(|w| (20..60u16).step_by(11).map(move |h| (w, h))),
        );
    let mut panics = vec![];
    for (width, height) in sizes {
        let mut screen = scanned(dir, width, height);
        let mut term = terminal(width, height);
        // Inside the non-UTF-8 folder, for the title's path.
        let latin1 = latin1_folder.file_name().unwrap();
        if width % 2 == 0 && screen.file_tree.item_in_current_folder(latin1).is_some() {
            screen.file_tree.enter_folder(latin1);
            let folder = screen.file_tree.get_current_folder();
            screen.board.change_files(folder);
        }
        let tiles = screen.board.tiles.len();
        for selected in 0..tiles.max(1) {
            if tiles > 0 {
                screen.board.set_selected_index(&selected);
            }
            let mut modes = vec![
                Mode::Loading,
                Mode::Normal,
                Mode::ErrorMessage("é".repeat(300)),
                Mode::Exiting { app_loaded: true },
                Mode::Exiting { app_loaded: false },
                Mode::WarningMessage,
            ];
            if let Some(file) = screen.file_to_delete() {
                modes.push(Mode::DeleteFile(file));
            }
            for mode in modes {
                for deleting in [false, true] {
                    let label = format!("{width}x{height} tile {selected} {}", mode_name(&mode));
                    screen.mode = mode.clone();
                    screen.deleting = deleting;
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        draw(&mut term, &mut screen)
                    }));
                    if result.is_err() {
                        panics.push(label);
                    }
                }
            }
        }
    }
    assert!(
        panics.is_empty(),
        "{} panics, e.g. {:?}",
        panics.len(),
        &panics[..panics.len().min(10)]
    );
}

/// The legend and prompts name the configured keys: the legend used to say
/// `<BACKSPACE> - delete`, although delete has been `d` since 0.12.2.
#[test]
fn hints_show_the_configured_keys() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("file"), 4096);
    let shown = |keybinds: &Keybinds, delete: bool| {
        let fresh = scanned(dir.path(), 160, 30);
        let mut screen = ExplorerScreen {
            hints: screen_with(dir.path(), keybinds).hints,
            ..fresh
        };
        screen.board.set_selected_index(&0);
        if delete {
            screen.mode = Mode::DeleteFile(screen.file_to_delete().unwrap());
        }
        let mut term = terminal(160, 30);
        draw(&mut term, &mut screen);
        text(&term)
    };
    let default = shown(&Keybinds::default(), false);
    assert!(default.contains("<d> - delete"), "{default}");
    assert!(!default.contains("BACKSPACE"), "{default}");

    let keybinds = Keybinds {
        delete: KeyBinding::char('x'),
        quit: KeyBinding::char('Q'),
        confirm: KeyBinding::char('Y'),
        ..Keybinds::default()
    };
    let custom = shown(&keybinds, false);
    assert!(
        custom.contains("<x> - delete") && custom.contains("<Q> - quit"),
        "{custom}"
    );
    let prompt = shown(&keybinds, true);
    assert!(prompt.contains("(Y/n)"), "{prompt}");
}
