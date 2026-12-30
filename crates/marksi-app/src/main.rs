#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod actions;
mod app_state;
mod app_state_actions;
mod app_state_files;
mod app_state_ops;
mod dialogs;
mod editor;
mod remote_images;
mod shell;
mod sidebar;
mod tab_state;
mod theme;

#[cfg(test)]
mod ui_tests;
#[cfg(test)]
mod ui_tests_dialogs;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

use gpui::{
    prelude::*, px, size, App, Bounds, TitlebarOptions, WindowBounds, WindowDecorations,
    WindowHandle, WindowOptions,
};
use marksi_core::settings::AppSettings;
use marksi_core::single_instance::{app_data_dir, claim, Claim};

use crate::actions::bind_default_keys;
use crate::app_state::StudioApp;
use crate::tab_state::ToastTone;

const MIN_WINDOW_WIDTH: f32 = 640.0;
const MIN_WINDOW_HEIGHT: f32 = 480.0;
const DEFAULT_WINDOW_WIDTH: f32 = 1280.0;
const DEFAULT_WINDOW_HEIGHT: f32 = 820.0;

static NEXT_WINDOW_SEQ: AtomicU64 = AtomicU64::new(1);
static OPEN_WINDOWS: Mutex<Vec<WindowHandle<StudioApp>>> = Mutex::new(Vec::new());

fn register_window(handle: WindowHandle<StudioApp>) {
    if let Ok(mut windows) = OPEN_WINDOWS.lock() {
        if !windows.contains(&handle) {
            windows.push(handle);
        }
    }
}

/// Delivers a file or folder forwarded by a second MarkSI launch to the first
/// open editor window (preferring the main window, falling back to secondaries
/// when it has been closed).
fn deliver_handoff(cx: &mut App, raw: &str) {
    let path = PathBuf::from(raw);
    let handles: Vec<WindowHandle<StudioApp>> = OPEN_WINDOWS
        .lock()
        .map(|windows| windows.clone())
        .unwrap_or_default();
    for handle in &handles {
        let opened = handle.update(cx, |app, window, cx| {
            match app.open_target(&path) {
                Ok(()) => {
                    app.menu_open = false;
                    app.active_menu = None;
                    window.activate_window();
                }
                Err(err) => {
                    app.show_toast(err, ToastTone::Error, cx);
                }
            }
            cx.notify();
        });
        if opened.is_ok() {
            break;
        }
    }
    if let Ok(mut windows) = OPEN_WINDOWS.lock() {
        windows.retain(|handle| handle.update(cx, |_app, _window, _cx| {}).is_ok());
    }
}

fn print_help() {
    println!(
        "MarkSI v{}\n\
         A focused, local-first Markdown studio.\n\n\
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

/// Opens a primary or independent secondary MarkSI editor window, respecting
/// `native_title_bar` and persisted window bounds (`main:src/lib/windowFrame.ts`).
pub fn open_editor_window(initial_target: Option<PathBuf>, is_main: bool, cx: &mut App) {
    let data_dir =
        app_data_dir("marksi").unwrap_or_else(|| std::env::temp_dir().join("marksi-studio"));
    let settings = AppSettings::load_from(&data_dir.join("settings.json"));
    let native_title_bar = settings.native_title_bar;
    let initial_title = format!("{} — MarkSI", settings.language.untitled_filename());

    let window_bounds = if is_main && settings.remember_window_frame {
        settings.window_bounds.as_ref().map(|b| {
            let w = b.width.clamp(MIN_WINDOW_WIDTH, 20_000.0);
            let h = b.height.clamp(MIN_WINDOW_HEIGHT, 20_000.0);
            let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
            if b.maximized {
                WindowBounds::Maximized(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            }
        })
    } else {
        None
    }
    .unwrap_or_else(|| {
        WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(DEFAULT_WINDOW_WIDTH), px(DEFAULT_WINDOW_HEIGHT)),
            cx,
        ))
    });

    let options = WindowOptions {
        window_bounds: Some(window_bounds),
        titlebar: Some(TitlebarOptions {
            title: Some(initial_title.into()),
            appears_transparent: !native_title_bar,
            traffic_light_position: None,
        }),
        window_decorations: Some(if native_title_bar {
            WindowDecorations::Server
        } else {
            WindowDecorations::Client
        }),
        window_min_size: Some(size(px(MIN_WINDOW_WIDTH), px(MIN_WINDOW_HEIGHT))),
        ..Default::default()
    };

    let open_task = cx.open_window(options, move |window, cx| {
        let view = cx.new(|cx| {
            if is_main {
                StudioApp::new(initial_target.clone(), cx)
            } else {
                let seq = NEXT_WINDOW_SEQ.fetch_add(1, Ordering::Relaxed);
                StudioApp::new_secondary(format!("editor-{seq}"), cx)
            }
        });
        let focus = view.read(cx).editor_focus.clone();
        focus.focus(window, cx);
        view
    });
    cx.spawn(async move |_cx| {
        if let Ok(handle) = open_task.await {
            register_window(handle);
        }
    })
    .detach();
}

fn main() {
    let Some(initial_target) = parse_cli() else {
        return;
    };

    // Single-instance claim with hardened CSPRNG + 8 KiB bounded handoff.
    let (handoff_tx, handoff_rx) = mpsc::channel::<String>();
    let handoff_path = initial_target
        .as_ref()
        .filter(|p| p.is_file() || p.is_dir())
        .map(|p| p.to_string_lossy().into_owned());
    let _primary_guard =
        app_data_dir("marksi").and_then(|dir| match claim(&dir, handoff_path.as_deref()) {
            Claim::Secondary => std::process::exit(0),
            Claim::Primary(primary) => {
                let tx = handoff_tx.clone();
                let _ = primary.start(move |incoming_path| {
                    if let Some(path) = incoming_path {
                        let _ = tx.send(path);
                    }
                });
                None::<()>
            }
            Claim::Unavailable => None,
        });

    gpui_platform::application().run(move |cx: &mut App| {
        bind_default_keys(cx);
        open_editor_window(initial_target.clone(), true, cx);
        cx.activate(true);
        cx.spawn(async move |cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(80))
                .await;
            for path in handoff_rx.try_iter() {
                cx.update(|cx| deliver_handoff(cx, &path));
            }
        })
        .detach();
    });
}
