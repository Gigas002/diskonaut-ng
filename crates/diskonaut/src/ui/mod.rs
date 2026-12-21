//! The explorer's loop: [`run`] drives the screen from an inbox (scanned entries, the end of
//! the scan, terminal events), a clock and the disk, all injected, and draws through a
//! function it is given, so the loop is tested without a terminal, a filesystem or waiting.
//!
//! It draws only when the screen says something changed. While scanning, it steps the
//! scanning animation every [`TICK`]; it wakes up when the path's red or the space freed's
//! flash ends; otherwise it waits for the inbox.

pub mod input;

use std::fs::Metadata;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use diskonaut_core::clock::Clock;
use diskonaut_core::disk::Disk;

use crate::screens::explorer::ExplorerScreen;
use input::Input;

#[cfg(test)]
mod tests;

/// How often the scanning animation steps, with the tiles of what was scanned so far.
pub const TICK: Duration = Duration::from_millis(100);

/// How long to wait when nothing is due.
const IDLE: Duration = Duration::from_secs(3600);

/// What comes into the loop.
#[derive(Debug)]
pub enum Msg {
    /// The scan read an entry.
    Entry(Metadata, PathBuf),
    /// The scan could not read an entry.
    ReadError,
    /// The scan finished.
    ScanDone,
    /// Something happened at the terminal.
    Input(Input),
}

/// Where messages come from.
pub trait Inbox {
    /// The next message, waiting at most `timeout`; none if none came.
    ///
    /// # Errors
    ///
    /// When no message can come any more.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Msg>>;
}

/// Messages from the scanner and key-reader threads.
#[derive(Debug)]
pub struct Channel(pub Receiver<Msg>);

impl Inbox for Channel {
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Msg>> {
        match self.0.recv_timeout(timeout) {
            Ok(msg) => Ok(Some(msg)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the scanner and the key reader are gone",
            )),
        }
    }
}

/// The loop's ports.
pub struct Ports<'a> {
    /// Where messages come from.
    pub inbox: &'a mut dyn Inbox,
    /// The time.
    pub clock: &'a dyn Clock,
    /// Where entries are deleted.
    pub disk: &'a dyn Disk,
    /// Fits the screen to the terminal and draws it.
    pub draw: &'a mut dyn FnMut(&mut ExplorerScreen) -> io::Result<()>,
}

/// Runs until the user quits.
///
/// # Errors
///
/// The inbox's or `draw`'s.
pub fn run(screen: &mut ExplorerScreen, ports: Ports<'_>) -> io::Result<()> {
    let Ports {
        inbox,
        clock,
        disk,
        draw,
    } = ports;
    let mut next_tick = clock.now();
    loop {
        let now = clock.now();
        if !screen.loaded && now >= next_tick {
            screen.loading_tick();
            next_tick = now + TICK;
        }
        screen.expire(now);
        if screen.take_dirty() {
            draw(screen)?;
        }
        // Deleting comes after drawing the dialog that says it is in progress.
        if let Some(file_to_delete) = screen.take_pending_delete() {
            let result = disk.remove(&file_to_delete.full_path());
            screen.deleted(&file_to_delete, result, clock.now());
            if screen.take_dirty() {
                draw(screen)?;
            }
        }
        if screen.should_quit() {
            return Ok(());
        }

        let mut wake = screen.next_deadline();
        if !screen.loaded {
            wake = Some(wake.map_or(next_tick, |at| at.min(next_tick)));
        }
        let timeout = wake.map_or(IDLE, |at| at.saturating_sub(clock.now()));
        match inbox.next(timeout)? {
            Some(Msg::Entry(metadata, path)) => screen.add_entry(&metadata, path),
            Some(Msg::ReadError) => screen.read_error(),
            Some(Msg::ScanDone) => screen.scan_done(),
            Some(Msg::Input(Input::Resize)) => screen.resize(),
            Some(Msg::Input(Input::Event(actions))) => screen.key(actions, clock.now()),
            None => {}
        }
    }
}
