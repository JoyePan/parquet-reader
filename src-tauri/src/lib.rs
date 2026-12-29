mod storage;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use storage::{BatchReplaceRequest, CellEdit, FileSnapshot, NewColumn, Page, ReplaceResult, TableInfo};
use tauri::{Emitter, Manager};
use tauri_plugin_store::StoreExt;

const STORAGE_FILE: &str = "settings.json";
const THEME_STORAGE_KEY: &str = "parquet-reader-theme";
const OPEN_EVENT: &str = "parquet-reader://open-files";

#[cfg(target_os = "windows")]
const FILE_TYPE_ICON: &[u8] = include_bytes!("../icons/file-parquet.ico");

#[derive(Default)]
struct PendingFiles(Mutex<Vec<String>>);

#[derive(Serialize)]
struct FolderEntry {
    path: String,
    rel_path: String,
}

async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|err| err.to_string())?
}

#[tauri::command]
async fn create_parquet(path: PathBuf, columns: Vec<NewColumn>) -> Result<TableInfo, String> {
    blocking(move || storage::create_table(&path, columns)).await
}

#[tauri::command]
async fn open_parquet(path: String) -> Result<TableInfo, String> {
    blocking(move || storage::open_table(Path::new(&path))).await
}

#[tauri::command]
async fn read_parquet_page(file: FileSnapshot, offset: usize) -> Result<Page, String> {
    blocking(move || storage::read_page(&file, offset)).await
}

#[tauri::command]
async fn validate_parquet_cell(file: FileSnapshot, edit: CellEdit) -> Result<(), String> {
    blocking(move || storage::validate_edit(&file, &edit)).await
}

#[tauri::command]
async fn save_parquet(
    file: FileSnapshot,
    edits: Vec<CellEdit>,
    destination: Option<PathBuf>,
) -> Result<FileSnapshot, String> {
    blocking(move || storage::save_table(&file, edits, destination.as_deref())).await
}

#[tauri::command]
async fn export_parquet(
    file: FileSnapshot,
    edits: Vec<CellEdit>,
    destination: PathBuf,
    format: String,
) -> Result<(), String> {
    blocking(move || storage::export_table(&file, edits, &destination, &format)).await
}

#[tauri::command]
async fn append_parquet_row(
    file: FileSnapshot,
    edits: Vec<CellEdit>,
    values: Vec<Option<String>>,
) -> Result<TableInfo, String> {
    blocking(move || storage::append_row(&file, edits, values)).await
}

#[tauri::command]
async fn delete_parquet_row(
    file: FileSnapshot,
    edits: Vec<CellEdit>,
    row: usize,
) -> Result<TableInfo, String> {
    blocking(move || storage::delete_row(&file, edits, row)).await
}

#[tauri::command]
async fn batch_replace_parquet(request: BatchReplaceRequest) -> Result<ReplaceResult, String> {
    blocking(move || storage::batch_replace(request)).await
}

#[tauri::command]
async fn list_parquet_files(root: String) -> Result<Vec<FolderEntry>, String> {
    blocking(move || {
        let root = PathBuf::from(root);
        std::fs::read_dir(&root).map_err(|err| err.to_string())?;
        let files = walkdir::WalkDir::new(&root)
            .into_iter()
            .filter_entry(|entry| {
                let name = entry.file_name().to_string_lossy();
                entry.depth() == 0
                    || !(name.starts_with('.') || name == "node_modules" || name == "target")
            })
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_file() && storage::is_parquet(entry.path()))
            .filter_map(|entry| {
                let path = entry.path();
                Some(FolderEntry {
                    path: path.to_str()?.into(),
                    rel_path: path.strip_prefix(&root).ok()?.to_str()?.into(),
                })
            })
            .collect();
        Ok(files)
    })
    .await
}

#[cfg(target_os = "windows")]
fn apply_frame_theme(window: &tauri::WebviewWindow, is_dark: bool) {
    let _ = window_vibrancy::apply_mica(window, Some(is_dark));
}

#[cfg(not(target_os = "windows"))]
fn apply_frame_theme(_window: &tauri::WebviewWindow, _is_dark: bool) {}

#[tauri::command]
fn set_theme_mode(window: tauri::WebviewWindow, theme_mode: &str) -> Result<(), String> {
    let theme = match theme_mode {
        "dark" => Some(tauri::Theme::Dark),
        "light" => Some(tauri::Theme::Light),
        _ => None,
    };
    window.set_theme(theme).map_err(|err| err.to_string())
}

#[tauri::command]
fn set_effective_theme(window: tauri::WebviewWindow, theme: &str) {
    apply_frame_theme(&window, theme == "dark");
}

#[tauri::command]
fn take_pending_open_files(state: tauri::State<'_, PendingFiles>) -> Vec<String> {
    state
        .0
        .lock()
        .map(|mut paths| std::mem::take(&mut *paths))
        .unwrap_or_default()
}

fn paths_from_args(args: impl IntoIterator<Item = String>, cwd: &Path) -> Vec<String> {
    args.into_iter()
        .skip(1)
        .map(|arg| cwd.join(arg))
        .filter(|path| storage::is_parquet(path) && path.is_file())
        .filter_map(|path| path.into_os_string().into_string().ok())
        .collect()
}

fn queue_files(app: &tauri::AppHandle, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    if let Ok(mut pending) = app.state::<PendingFiles>().0.lock() {
        pending.extend(paths);
    }
    let _ = app.emit_to("main", OPEN_EVENT, ());
}

pub fn run() {
    let cwd = std::env::current_dir().unwrap_or_default();
    let args = paths_from_args(std::env::args(), &cwd);

    tauri::Builder::default()
        .manage(PendingFiles(Mutex::new(args)))
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
            queue_files(app, paths_from_args(args, Path::new(&cwd)));
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let store = app.store(STORAGE_FILE)?;
                if let Some(theme) = store.get(THEME_STORAGE_KEY) {
                    if let Some(theme) = theme.as_str() {
                        set_theme_mode(window.clone(), theme)?;
                        apply_frame_theme(&window, theme == "dark");
                    }
                }
                if matches!(window.current_monitor(), Ok(None)) {
                    let _ = window.center();
                }
                window.show()?;
            }
            #[cfg(target_os = "windows")]
            register_parquet_file_icon(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            create_parquet,
            open_parquet,
            read_parquet_page,
            validate_parquet_cell,
            save_parquet,
            export_parquet,
            append_parquet_row,
            delete_parquet_row,
            batch_replace_parquet,
            list_parquet_files,
            set_theme_mode,
            set_effective_theme,
            register_file_associations,
            take_pending_open_files
        ])
        .build(tauri::generate_context!())
        .expect("could not build PQ Reader")
        .run(|app, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = &event {
                let paths = urls
                    .iter()
                    .filter_map(|url| url.to_file_path().ok())
                    .filter(|path| storage::is_parquet(path))
                    .filter_map(|path| path.into_os_string().into_string().ok())
                    .collect();
                queue_files(app, paths);
            }
            let _ = (app, event);
        });
}

#[cfg(target_os = "windows")]
#[tauri::command]
fn register_file_associations(app: tauri::AppHandle) -> Result<(), String> {
    register_windows_file_associations(&app, true)
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
fn register_file_associations(_app: tauri::AppHandle) -> Result<(), String> {
    Err("File association registration is only supported on Windows".into())
}

#[cfg(target_os = "windows")]
fn reg_add(args: &[&str]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let status = Command::new("reg.exe")
        .creation_flags(0x0800_0000)
        .args(args)
        .status()
        .map_err(|err| format!("Cannot run reg.exe: {err}"))?;
    if !status.success() {
        return Err(format!("reg.exe exited with status {status}"));
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn register_parquet_file_icon(app: &tauri::AppHandle) {
    let _ = register_windows_file_associations(app, false);
}

#[cfg(target_os = "windows")]
fn register_windows_file_associations(
    app: &tauri::AppHandle,
    set_default_ext: bool,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let data_dir = app
        .path()
        .app_local_data_dir()
        .map_err(|err| err.to_string())?;
    std::fs::create_dir_all(&data_dir).map_err(|err| err.to_string())?;

    let icon_path = data_dir.join("file-parquet.ico");
    let icon_is_current = std::fs::read(&icon_path)
        .map(|existing| existing == FILE_TYPE_ICON)
        .unwrap_or(false);
    if !icon_is_current {
        std::fs::write(&icon_path, FILE_TYPE_ICON).map_err(|err| err.to_string())?;
    }

    let exe_path = std::env::current_exe().map_err(|err| err.to_string())?;
    let icon_value = format!("\"{}\",0", icon_path.display());
    let open_command = format!("\"{}\" \"%1\"", exe_path.display());
    let prog_id = "PQReader.Parquet";
    let prog_id_key = format!(r"HKCU\Software\Classes\{prog_id}");
    let canonical_prog_id_key = r"HKCU\Software\Classes\Parquet Dataset";
    let app_key = r"HKCU\Software\Classes\Applications\parquet-reader.exe";
    let prog_icon_key = format!(r"{prog_id_key}\DefaultIcon");
    let prog_command_key = format!(r"{prog_id_key}\shell\open\command");
    let canonical_icon_key = format!(r"{canonical_prog_id_key}\DefaultIcon");
    let canonical_command_key = format!(r"{canonical_prog_id_key}\shell\open\command");
    let app_icon_key = format!(r"{app_key}\DefaultIcon");
    let app_command_key = format!(r"{app_key}\shell\open\command");

    for (key, value) in [
        (prog_id_key.as_str(), "Parquet Dataset"),
        (prog_icon_key.as_str(), icon_value.as_str()),
        (prog_command_key.as_str(), open_command.as_str()),
        (canonical_prog_id_key, "Parquet Dataset"),
        (canonical_icon_key.as_str(), icon_value.as_str()),
        (canonical_command_key.as_str(), open_command.as_str()),
        (app_icon_key.as_str(), icon_value.as_str()),
        (app_command_key.as_str(), open_command.as_str()),
    ] {
        reg_add(&["add", key, "/ve", "/d", value, "/f"])?;
    }

    reg_add(&[
        "add",
        app_key,
        "/v",
        "FriendlyAppName",
        "/d",
        "PQ Reader",
        "/f",
    ])?;

    for prog in ["PQ Reader.parquet", "PQ Reader.parq"] {
        let default_icon_key = format!(r"HKCU\Software\Classes\{prog}\DefaultIcon");
        reg_add(&["add", &default_icon_key, "/ve", "/d", &icon_value, "/f"])?;
    }

    for extension in [".parquet", ".parq"] {
        let ext_key = format!(r"HKCU\Software\Classes\{extension}");
        if set_default_ext {
            reg_add(&["add", &ext_key, "/ve", "/d", prog_id, "/f"])?;
            let open_with_list = format!(r"{ext_key}\OpenWithList\parquet-reader.exe");
            reg_add(&["add", &open_with_list, "/ve", "/d", "", "/f"])?;
            let supported_key = format!(r"{app_key}\SupportedTypes");
            reg_add(&[
                "add",
                &supported_key,
                "/v",
                extension,
                "/t",
                "REG_SZ",
                "/d",
                "",
                "/f",
            ])?;
        }
        let open_with_key = format!(r"{ext_key}\OpenWithProgids");
        reg_add(&[
            "add",
            &open_with_key,
            "/v",
            prog_id,
            "/t",
            "REG_SZ",
            "/d",
            "",
            "/f",
        ])?;
    }

    let _ = Command::new("ie4uinit.exe")
        .creation_flags(0x0800_0000)
        .arg("-show")
        .status();
    Ok(())
}
