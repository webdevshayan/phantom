// The windowed release build must not allocate a console: the subsystem
// attribute keeps Windows from flashing a terminal that dies with the
// process. Debug builds keep the console for developer output.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use phantom_desktop::headless;
use phantom_desktop::infra::boot;
use phantom_desktop::infra::paths;

const USAGE: &str = "phantom — the Phantom browser desktop shell

usage:
  phantom [--profile-dir <path>] [--headless] [--version]

options:
  --profile-dir <path>  override the profile directory (default: platform data dir)
  --headless            restore and report session state, then exit
  --version             print the version and exit";

fn main() {
    boot::install();
    boot::log("process start");
    let outcome = std::panic::catch_unwind(run);
    if let Err(payload) = outcome {
        let message = boot::panic_message(payload.as_ref());
        boot::log(&format!("fatal: {message}"));
        boot::fatal_error(&format!("Phantom failed to start: {message}"));
        std::process::exit(101);
    }
}

fn run() {
    let mut profile = paths::profile_dir();
    let mut headless_mode = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--headless" => headless_mode = true,
            "--version" => {
                println!("phantom {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--profile-dir" => match args.next() {
                Some(dir) => profile = PathBuf::from(dir),
                None => {
                    boot::log("--profile-dir given without a path");
                    eprintln!("phantom: --profile-dir needs a path\n{USAGE}");
                    std::process::exit(2);
                }
            },
            "--help" | "-h" => {
                println!("{USAGE}");
                return;
            }
            other => {
                boot::log(&format!("unknown option '{other}'"));
                eprintln!("phantom: unknown option '{other}'\n{USAGE}");
                std::process::exit(2);
            }
        }
    }

    boot::log(&format!("profile resolved: {}", profile.display()));

    if headless_mode {
        std::process::exit(headless::run(&profile));
    }

    #[cfg(feature = "ui-shell")]
    {
        boot::log("launching the windowed shell");
        phantom_desktop::ui::launch(profile);
    }
    #[cfg(not(feature = "ui-shell"))]
    {
        boot::log("no ui-shell feature in this build; running headless");
        eprintln!("phantom: this build has no ui-shell feature; running headless instead");
        std::process::exit(headless::run(&profile));
    }
}
