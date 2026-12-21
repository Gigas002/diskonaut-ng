//! Fakes at the loop's ports and fixtures for the tests: a scripted inbox that advances a
//! manual clock when the loop waits, a disk that records what it was asked to delete,
//! scanned screens of temporary folders, and frames as text.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use diskonaut_core::clock::ManualClock;
use diskonaut_core::disk::Disk;
use diskonaut_core::{ScanItem, ScanOptions, scan_folder};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

use crate::config::Keybinds;
use crate::screens::explorer::{ExplorerScreen, view, view_model};
use crate::ui::Msg;
use crate::ui::input::{Input, input};
use crate::widgets::hints::KeyHints;

/// A step of a scripted inbox.
pub enum Step {
    /// This message comes in.
    Msg(Msg),
    /// Nothing comes before the loop's timeout: the clock moves on by it.
    Wait,
}

/// The loop's inbox, from a script; when the script runs out, no message can come any
/// more, which ends the loop with an error.
pub struct ScriptedInbox<'a> {
    steps: VecDeque<Step>,
    clock: &'a ManualClock,
    /// Every timeout the loop asked for, in order.
    pub timeouts: Vec<Duration>,
}

impl<'a> ScriptedInbox<'a> {
    /// An inbox playing `steps`, moving `clock` on when the loop waits.
    pub fn new(steps: impl IntoIterator<Item = Step>, clock: &'a ManualClock) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            clock,
            timeouts: vec![],
        }
    }
}

impl crate::ui::Inbox for ScriptedInbox<'_> {
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Msg>> {
        self.timeouts.push(timeout);
        match self.steps.pop_front() {
            Some(Step::Msg(msg)) => Ok(Some(msg)),
            Some(Step::Wait) => {
                self.clock.advance(timeout);
                Ok(None)
            }
            None => Err(io::Error::new(io::ErrorKind::UnexpectedEof, "script over")),
        }
    }
}

/// A disk that deletes nothing: it records the paths, in a log shared with the test, and
/// fails with `fail` when set.
#[derive(Default)]
pub struct FakeDisk<'a> {
    /// What happened, in order: `remove <path>`, and whatever the test adds.
    pub log: Option<&'a RefCell<Vec<String>>>,
    /// The error every removal fails with.
    pub fail: Option<io::ErrorKind>,
    /// The paths removed.
    pub removed: RefCell<Vec<PathBuf>>,
}

impl Disk for FakeDisk<'_> {
    fn remove(&self, path: &Path) -> io::Result<()> {
        if let Some(log) = self.log {
            log.borrow_mut().push(format!("remove {}", path.display()));
        }
        self.removed.borrow_mut().push(path.to_path_buf());
        match self.fail {
            Some(kind) => Err(io::Error::new(kind, "refused by the fake disk")),
            None => Ok(()),
        }
    }
}

/// A key press.
pub fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

/// A character key press.
pub fn char_key(c: char) -> Event {
    key(KeyCode::Char(c))
}

/// `event` under the default keys, as the loop gets it.
pub fn msg(event: &Event) -> Step {
    Step::Msg(Msg::Input(input(event, &Keybinds::default())))
}

/// The actions of `event` under the default keys.
pub fn actions(event: &Event) -> crate::ui::input::Actions {
    match input(event, &Keybinds::default()) {
        Input::Event(actions) => actions,
        Input::Resize => panic!("a resize has no actions"),
    }
}

/// Creates `path` (and its folders) holding `len` bytes.
pub fn file(path: &Path, len: usize) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create folders");
    }
    File::create(path)
        .and_then(|mut file| file.write_all(&vec![0u8; len]))
        .expect("create file");
}

/// The entries of `dir`, scanned one by one, as messages.
pub fn scan_msgs(dir: &Path) -> Vec<Step> {
    let options = ScanOptions {
        parallel: false,
        show_apparent_size: true,
        one_file_system: false,
    };
    scan_folder(dir, options)
        .map(|item| match item {
            ScanItem::Entry { metadata, path } => Step::Msg(Msg::Entry(metadata, path)),
            ScanItem::ReadError => Step::Msg(Msg::ReadError),
        })
        .collect()
}

/// A screen of `dir` under `keybinds`, scanning.
pub fn screen_with(dir: &Path, keybinds: &Keybinds) -> ExplorerScreen {
    ExplorerScreen::new(dir.to_path_buf(), true, KeyHints::new(keybinds), false)
}

/// A screen of `dir`, scanned and fitted to `width` by `height`.
pub fn scanned(dir: &Path, width: u16, height: u16) -> ExplorerScreen {
    let mut screen = screen_with(dir, &Keybinds::default());
    for step in scan_msgs(dir) {
        match step {
            Step::Msg(Msg::Entry(metadata, path)) => screen.add_entry(&metadata, path),
            Step::Msg(Msg::ReadError) => screen.read_error(),
            _ => {}
        }
    }
    screen.scan_done();
    screen.fit(Rect::new(0, 0, width, height));
    screen.take_dirty();
    screen
}

/// A terminal of `width` by `height` that tests draw on.
pub fn terminal(width: u16, height: u16) -> Terminal<TestBackend> {
    Terminal::new(TestBackend::new(width, height)).expect("test terminal")
}

/// Fits `screen` to `terminal` and draws it, as the program does.
pub fn draw(terminal: &mut Terminal<TestBackend>, screen: &mut ExplorerScreen) {
    terminal
        .draw(|frame| {
            screen.fit(frame.area());
            view::draw(frame, &view_model::build(screen, frame.area()));
        })
        .expect("draw");
}

/// The text of what `terminal` shows, a line per row.
pub fn text(terminal: &Terminal<TestBackend>) -> String {
    let buffer = terminal.backend().buffer();
    let width = buffer.area.width as usize;
    buffer
        .content
        .chunks(width)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
