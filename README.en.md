<p align="center">
  <img src="src-tauri/icons/icon.png" alt="PQ Reader Logo" width="128" />
</p>

# PQ Reader

**English** | [简体中文](README.md)

[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS-lightgrey)]()

A lightweight, safe desktop Parquet reader and editor built with **Tauri 2 + Vue 3 + Rust (Apache Arrow)**. Shares its window shell, icon family, and refined flat toolbar language with **MD Reader**.

Browse `.parquet` / `.parq` files, create new tables, edit validated cells with undo/redo, copy/paste, append or delete rows, run full-file batch find & replace, and export to CSV or Excel (`.xlsx`).

---

## Screenshots

| Light Mode | Dark Mode |
| :---: | :---: |
| ![PQ Reader Light Mode](screenshots/light.png) | ![PQ Reader Dark Mode](screenshots/dark.png) |

## Highlights

### Family UI & Navigation

- Office/Fluent-inspired deep teal app icon and `.parquet` file icon (10-size ICO, ICNS, and PNG set)
- Clean flat toolbar (`1.6px` monochrome line icons with restrained theme accents), supporting light, dark, and system themes
- Multi-tab bar, folder tree, drag-and-drop open, file associations, and open-in-new-window
- Schema panel with click-to-locate columns, Cell Inspector with full value display and quick action buttons (`Edit`, `Copy value`, `Paste value`, `Revert value`)
- Paginated reading (100 rows/page) with jump-to-page input and 70%–150% zoom (`Ctrl+Wheel` or `Ctrl+=/-`)

### Editing & Undo

- **Validated cell editing**: double-click, press `Enter` / `F2`, or click `Edit` in the inspector; explicitly distinguishes `NULL` from empty strings with Arrow-backed validation
- **Per-tab Undo / Redo**: up to 200 history entries (`Ctrl+Z` / `Ctrl+Y` / `Ctrl+Shift+Z` and toolbar buttons); unsaved edits survive tab switches and pagination
- **Clipboard & quick actions**: `Ctrl+C` copy, `Ctrl+V` validated paste, `Delete` to set nullable cells to `NULL`, one-click revert to disk value
- **Cell context menu**: edit, copy, paste, set `NULL`, revert value, and delete row
- **Grid navigation**: arrow keys, `Tab` / `Shift+Tab` (row-wrapping), and `Home` / `End`

### Atomic Backend Operations

All writes run under a global lock and file-stamp (`size + modified`) check using temporary files with `sync_all` + atomic `persist`, preserving key-value metadata and column compression:

- **Create table** (`Ctrl+N`): define column names, types (`string`, `int32`, `int64`, `float64`, `bool`, `date`), and nullability
- **Append row**: add a new validated row to the end of the file (auto-navigates to the last page)
- **Delete row**: remove a row from the cell context menu with native confirmation
- **Batch find & replace**: across a selected column or all text columns with match-case and whole-cell options; skips disk writes on zero matches and validates all values before committing
- **Save & Export**: `Ctrl+S` save, `Ctrl+Shift+S` save as, plus **Excel (`.xlsx`)** and **CSV (`.csv`)** export

### Supported Types

- **Editable**: text (`Utf8` / `LargeUtf8`), booleans, signed/unsigned integers (`8–64` bit), floats (`16/32/64`), dates (`Date32`/`Date64`), decimals (`128`/`256`), and timezone-naive timestamps
- **Read-only**: nested types, binary columns, and timezone-aware timestamps

## Key Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+N` / `Ctrl+O` | New table / Open Parquet file |
| `Ctrl+S` / `Ctrl+Shift+S` | Save / Save as |
| `Ctrl+Z` / `Ctrl+Y` (`Ctrl+Shift+Z`) | Undo / Redo cell edit |
| `Ctrl+F` | Find on current page |
| `Ctrl+W` | Close active tab |
| `Enter` / `F2` | Edit selected cell |
| `Ctrl+C` / `Ctrl+V` | Copy / Paste cell value |
| `Delete` | Set nullable cell to `NULL` |
| `Tab` / `Shift+Tab` / `Home` / `End` | Move across grid cells |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom / Reset to 100% (`Ctrl+Wheel` supported) |
| `Esc` | Close menu / find / dialog |

## Development

Requires Node.js ≥ 18, pnpm (or `corepack pnpm`), Rust ≥ 1.77, WebView2 Runtime, and Visual Studio Build Tools (C++ desktop workload).

```powershell
pnpm install --frozen-lockfile
pnpm lint
pnpm build
pnpm tauri dev
pnpm tauri build
```

> If `pnpm` is not installed globally, use `corepack pnpm`. After updating `src-tauri/icons/icon.ico`, touch `src-tauri/build.rs` so `tauri-build` re-embeds the icon.

## Acknowledgements & License

- Interface shell derived from [MD Reader](https://github.com/Neilooo/md-reader)
- Parquet writing and scalar conversions adapted from [Fast Parquet Viewer](https://github.com/jaungiers/Fast-Parquet-Viewer)
- MIT licensed — see [LICENSE](LICENSE) for full notices
