//! The terminal's setup and restore, the scanner and key-reader threads that fill the loop's
//! inbox, and the explorer run in the loop.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::thread::{self, park_timeout};
use std::time::Duration;

use diskonaut_core::clock::SystemClock;
use diskonaut_core::disk::RealDisk;
use diskonaut_core::os::is_user_admin;
use diskonaut_core::{ScanItem, ScanOptions, scan_folder};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::read;
use ratatui::crossterm::terminal::{disable_raw_mode, enable_raw_mode};

use crate::config::Keybinds;
use crate::screens::explorer::{ExplorerScreen, view, view_model};
use crate::ui::input::{input, needs_quit_delay};
use crate::ui::{self, Channel, Msg, Ports};
use crate::widgets::hints::KeyHints;

/// How long the key reader pauses after a key that may end the program.
const QUIT_DELAY: Duration = Duration::from_millis(100);

/// Leaves raw mode when dropped, however the run ends.
struct RawMode;

impl RawMode {
    fn enable() -> io::Result<Self> {
        enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

/// Give the terminal back (cooked mode, a visible cursor) before a panic
/// message is printed: a panic would otherwise leave the shell unusable.
fn restore_terminal_on_panic() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = ratatui::crossterm::execute!(io::stdout(), ratatui::crossterm::cursor::Show);
        default_hook(info);
    }));
}

/// Reads terminal events into `inbox` until the loop is gone; after a key that may end the
/// program it pauses, and stops if the program is ending, so it doesn't take a key meant
/// for the shell.
fn read_keys(inbox: &SyncSender<Msg>, keybinds: &Keybinds, running: &AtomicBool) {
    while let Ok(event) = read() {
        let delay = needs_quit_delay(&event, keybinds);
        if inbox.send(Msg::Input(input(&event, keybinds))).is_err() {
            break;
        }
        if delay {
            park_timeout(QUIT_DELAY);
            if !running.load(Ordering::Acquire) {
                break;
            }
        }
    }
}

/// Scans `path` into `inbox`, then says the scan is done; stops early if the loop is gone.
fn scan(inbox: &SyncSender<Msg>, path: &PathBuf, options: ScanOptions) {
    for item in scan_folder(path, options) {
        let msg = match item {
            ScanItem::Entry { metadata, path } => Msg::Entry(metadata, path),
            ScanItem::ReadError => Msg::ReadError,
        };
        if inbox.send(msg).is_err() {
            return;
        }
    }
    let _ = inbox.send(Msg::ScanDone);
}

/// Scans `path` and runs the explorer on the terminal until the user quits.
///
/// # Errors
///
/// When the terminal can't be set up, read or drawn on.
pub fn run(path: PathBuf, scan_options: ScanOptions, keybinds: Keybinds) -> io::Result<()> {
    restore_terminal_on_panic();
    let _raw_mode = RawMode::enable()?;
    // Set up before anything reads stdin: clearing queries the cursor position and reads
    // the reply off stdin, which a key reader already polling could take.
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    terminal.clear()?;
    terminal.hide_cursor()?;

    let (sender, receiver) = mpsc::sync_channel(100);
    let running = Arc::new(AtomicBool::new(true));
    let key_reader = thread::Builder::new().name("stdin_handler".into()).spawn({
        let sender = sender.clone();
        let keybinds = keybinds.clone();
        let running = Arc::clone(&running);
        move || read_keys(&sender, &keybinds, &running)
    })?;
    let scanner = thread::Builder::new().name("hd_scanner".into()).spawn({
        let path = path.clone();
        move || scan(&sender, &path, scan_options)
    })?;

    let mut screen = ExplorerScreen::new(
        path,
        scan_options.show_apparent_size,
        KeyHints::new(&keybinds),
        is_user_admin(),
    );
    let result = ui::run(
        &mut screen,
        Ports {
            inbox: &mut Channel(receiver),
            clock: &SystemClock::start(),
            disk: &RealDisk,
            draw: &mut |screen| {
                terminal
                    .draw(|frame| {
                        screen.fit(frame.area());
                        view::draw(frame, &view_model::build(screen, frame.area()));
                    })
                    .map(drop)
            },
        },
    );
    running.store(false, Ordering::Release);
    terminal.clear()?;
    terminal.show_cursor()?;
    let _ = scanner.join();
    let _ = key_reader.join();
    result
}
