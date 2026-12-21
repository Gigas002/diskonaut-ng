//! diskonaut: a terminal disk-space navigator. Scans a folder, shows its entries as a
//! treemap sized by what they take, and deletes what the user picks.

mod app;
mod cli;
mod config;
mod error;
mod screens;
#[cfg(test)]
mod testing;
mod ui;
mod widgets;

use ::std::io::{self, IsTerminal};
use ::std::path::PathBuf;
use ::std::process;
use clap::Parser;
use cli::Opt;
use diskonaut_core::ScanOptions;
use error::Error;

use config::DiskonautConfig;

fn main() {
    if let Err(err) = try_main() {
        eprintln!("Error: {}", err);
        process::exit(2);
    }
}

fn try_main() -> Result<(), Error> {
    let opts = Opt::parse();

    let config_path = opts
        .config
        .clone()
        .or_else(config::default_config_path)
        .unwrap_or_else(|| PathBuf::from("config"));
    let diskonaut_config =
        DiskonautConfig::load(opts.config.as_deref()).map_err(|source| Error::Config {
            path: config_path.clone(),
            source,
        })?;
    let keybinds = diskonaut_config
        .keybinds()
        .map_err(|source| Error::Config {
            path: config_path,
            source,
        })?;
    let scan_options = ScanOptions {
        parallel: true,
        show_apparent_size: opts.apparent_size || diskonaut_config.base.apparent_size,
        one_file_system: opts.one_file_system || diskonaut_config.base.one_file_system,
    };

    // Everything that can fail before the UI runs goes first, while the
    // terminal is still in cooked mode.
    let folder = opts.resolve_folder()?;
    // The UI draws to stdout and reads the cursor position back through
    // the terminal: piped, it waited for a reply that never came and panicked.
    if !io::stdout().is_terminal() {
        return Err(Error::NoStdout);
    }

    app::run(folder, scan_options, keybinds)?;
    Ok(())
}
