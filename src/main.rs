#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! deskneko — the cat that chases the mouse on the Windows desktop.
//!
//! Native layered window in Rust, no webview.

mod app;
mod autostart;
mod config;
mod i18n;
mod pet_window;
mod sprites;

use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::Console::{
    AttachConsole, GetStdHandle, SetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE,
    STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

static CONSOLE: AtomicBool = AtomicBool::new(false);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// When the executable is built with `windows_subsystem = "windows"` (release),
/// it has no console of its own. If launched from a terminal, it "borrows" the
/// parent process's console so `--help` and messages show up there.
///
/// If a valid stdout already exists (inherited console or redirect to a
/// file/pipe), nothing is touched — otherwise `deskneko --help > out.txt`
/// would write to the console instead of the file.
fn attach_parent_console() {
    unsafe {
        let existing = GetStdHandle(STD_OUTPUT_HANDLE);
        if !existing.is_null() && existing != INVALID_HANDLE_VALUE {
            CONSOLE.store(true, Ordering::Relaxed);
            return;
        }

        if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
            return;
        }

        let handle = CreateFileW(
            wide("CONOUT$").as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE {
            return;
        }
        SetStdHandle(STD_OUTPUT_HANDLE, handle);
        SetStdHandle(STD_ERROR_HANDLE, handle);
        CONSOLE.store(true, Ordering::Relaxed);
    }
}

fn report_error(message: &str) {
    eprintln!("deskneko: {message}");
    if CONSOLE.load(Ordering::Relaxed) {
        return;
    }
    // With no console, a double-click would die silently.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(message).as_ptr(),
            wide("deskneko").as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn main() -> ExitCode {
    attach_parent_console();

    let saved = config::State::load();
    let parsed = config::Options::parse(std::env::args().skip(1), &saved);
    let options = parsed.options;
    for warning in &parsed.warnings {
        eprintln!("deskneko: {}", warning.text(options.lang));
    }

    if options.help {
        print!("{}", i18n::help(options.lang));
        return ExitCode::SUCCESS;
    }

    if let Some(enable) = options.autostart {
        return match autostart::set(enable, options.lang) {
            Ok(message) => {
                println!("{message}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                report_error(&error);
                ExitCode::FAILURE
            }
        };
    }

    // Options passed on the CLI become persisted state (next to the .exe).
    let current = config::State {
        skin: options.skin.clone(),
        click_through: options.click_through,
        lang: options.lang,
    };
    if current != saved {
        if let Err(error) = current.save() {
            let path = config::State::path()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            eprintln!(
                "deskneko: {}",
                i18n::Msg::StateSaveFailed {
                    path,
                    error: error.to_string(),
                }
                .text(options.lang)
            );
        }
    }

    match pet_window::run(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            report_error(&error);
            ExitCode::FAILURE
        }
    }
}
