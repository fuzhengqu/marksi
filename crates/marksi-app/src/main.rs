#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod actions;
mod app_state;
mod app_state_actions;
mod app_state_ops;
mod dialogs;
mod editor;
mod shell;
mod sidebar;
mod tab_state;
mod theme;

#[cfg(test)]
mod ui_tests;

use std::path::PathBuf;

use gpui::{prelude::*, px, size, App, Bounds, WindowBounds, WindowOptions};
use marksi_core::single_instance::{app_data_dir, claim, Claim};

use crate::actions::bind_default_keys;
use crate::app_state::StudioApp;

fn print_help() {
    println!(
        "MarkSI v{}\n\
         A focused, pure-Rust + GPUI native Markdown studio.\n\n\
         USAGE:\n\
           marksi [OPTIONS] [FILE_OR_FOLDER]\n\n\
         OPTIONS:\n\
           -h, --help       Show this help message and exit\n\
           -V, --version    Show version information and exit",
        marksi_core::APP_VERSION
    );
}

fn parse_cli() -> Option<Option<PathBuf>> {
    let mut target: Option<PathBuf> = None;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-V" | "--version" => {
                println!("MarkSI {}", marksi_core::APP_VERSION);
                return None;
            }
            "-h" | "--help" => {
                print_help();
                return None;
            }
            other if !other.starts_with('-') && target.is_none() => {
                target = Some(PathBuf::from(other));
            }
            _ => {}
        }
    }
    Some(target)
}

fn main() {
    let Some(initial_target) = parse_cli() else {
        return;
    };

    // Single-instance claim with hardened CSPRNG + 8 KiB bounded handoff.
    let handoff_path = initial_target
        .as_ref()
        .filter(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned());
    let _primary_guard =
        app_data_dir("marksi").and_then(|dir| match claim(&dir, handoff_path.as_deref()) {
            Claim::Secondary => std::process::exit(0),
            Claim::Primary(primary) => {
                let _ = primary.start(|_incoming_path| {});
                None::<()>
            }
            Claim::Unavailable => None,
        });

    gpui_platform::application().run(move |cx: &mut App| {
        bind_default_keys(cx);
        let bounds = Bounds::centered(None, size(px(1360.0), px(860.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| {
                let view = cx.new(|cx| StudioApp::new(initial_target.clone(), cx));
                let focus = view.read(cx).editor_focus.clone();
                focus.focus(window, cx);
                view
            },
        )
        .detach();
        cx.activate(true);
    });
}
