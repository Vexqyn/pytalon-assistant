//! Pytalon — a functional, customizable assistant engine, built in pure Rust.
//!
//! Version 2.3.1 — the first native Rust release.

mod app;
mod assistant;
mod console;
mod memory;
mod plugins;
mod sandbox;
mod static_database;

use std::panic::AssertUnwindSafe;

fn main() {
    console::init();

    let outcome = std::panic::catch_unwind(AssertUnwindSafe(app::teaching::run));

    match outcome {
        Ok(()) => {}
        Err(payload) => match console::as_app_exit(&*payload) {
            Some(console::AppExit::Interrupted) | Some(console::AppExit::Eof) => {
                // Mirror the Python path: one friendly line, then the memory save.
                let _ = std::panic::catch_unwind(AssertUnwindSafe(|| {
                    app::teaching::interrupted_farewell();
                }));
            }
            Some(console::AppExit::Clean) => {}
            None => {
                console::save_history();
                std::panic::resume_unwind(payload);
            }
        },
    }

    console::save_history();
}
