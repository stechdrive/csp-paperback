use std::path::PathBuf;

use tauri::{LogicalSize, Manager, Size};
use tauri_plugin_fs::FsExt;
mod export_file;

fn launch_file_args() -> Vec<String> {
    std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().to_string())
        .collect()
}

fn has_quick_export_args() -> bool {
    launch_file_args()
        .iter()
        .any(|arg| is_quick_export_file(arg))
}

fn is_quick_export_file(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".clip") || lower.ends_with(".psd") || lower.ends_with(".xdts")
}

#[tauri::command]
fn get_launch_args() -> Vec<String> {
    launch_file_args()
}

#[tauri::command]
fn open_releases_page(window: tauri::WebviewWindow) -> Result<(), String> {
    if window.label() != "main" {
        return Err("Only the main window can open the releases page".into());
    }
    let url = include_str!("../../src/platform/releases-url.txt").trim();
    open::that_detached(url).map_err(|error| error.to_string())
}

#[tauri::command]
fn allow_launch_file_paths(app: tauri::AppHandle) -> Result<(), String> {
    let scope = app.fs_scope();

    for arg in launch_file_args()
        .into_iter()
        .filter(|path| is_quick_export_file(path))
    {
        let lower = arg.to_ascii_lowercase();
        let is_output_source = lower.ends_with(".clip") || lower.ends_with(".xdts");
        let path = PathBuf::from(arg);
        scope.allow_file(&path).map_err(|error| error.to_string())?;

        if is_output_source {
            if let Some(parent) = path.parent() {
                scope
                    .allow_directory(parent, true)
                    .map_err(|error| error.to_string())?;
            }
        }
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            get_launch_args,
            allow_launch_file_paths,
            open_releases_page,
            export_file::write_export_file
        ])
        .setup(|app| {
            if has_quick_export_args() {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.set_title("CSP Paperback クイック書き出し");
                    let _ = window.set_min_size(Some(Size::Logical(LogicalSize {
                        width: 480.0,
                        height: 360.0,
                    })));
                    let _ = window.set_resizable(true);
                    let _ = window.set_size(Size::Logical(LogicalSize {
                        width: 640.0,
                        height: 520.0,
                    }));
                    let _ = window.center();
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
