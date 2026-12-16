//! Phai Database Studio: phai-sql's database designer, made with Phai Studio. Each window is a form:
//! `<name>.phf` its design, `<name>_ui.rs` what Phai Studio writes from it (`phai-studio --gen src`),
//! `<name>.rs` what its controls do. Where the data is: source.rs.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg_attr(not(windows), allow(dead_code))]
mod accounts;
#[cfg_attr(not(windows), allow(dead_code))]
mod backup;
#[cfg_attr(not(windows), allow(dead_code))]
mod csv;
#[cfg(windows)]
mod design;
#[cfg(windows)]
mod diagram;
#[cfg_attr(not(windows), allow(dead_code))]
mod dump;
#[cfg_attr(not(windows), allow(dead_code))]
mod engine;
#[cfg(windows)]
mod main_window;
#[cfg(windows)]
mod main_window_ui;
#[cfg(windows)]
mod options;
#[cfg_attr(not(windows), allow(dead_code))]
mod saved;
#[cfg_attr(not(windows), allow(dead_code))]
mod search;
#[cfg(windows)]
mod guide;
#[cfg_attr(not(windows), allow(dead_code))]
mod history;
#[cfg_attr(not(windows), allow(dead_code))]
mod lessons;
#[cfg(windows)]
mod results;
#[cfg(windows)]
mod sql_words;
#[cfg(windows)]
mod selftest;
#[cfg_attr(not(windows), allow(dead_code))]
mod slots;
#[cfg_attr(not(windows), allow(dead_code))]
mod source;
#[cfg_attr(not(windows), allow(dead_code))]
mod text;
// ConnectDialog: show it from another window with ConnectDialogUi::show(ui.hwnd, connect_dialog::ConnectDialog::default())
// (or ConnectDialogUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod connect_dialog;
#[allow(dead_code)]
#[cfg(windows)]
mod connect_dialog_ui;
// TableDesigner: show it from another window with TableDesignerUi::show(ui.hwnd, table_designer::TableDesigner::default())
// (or TableDesignerUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod table_designer;
#[allow(dead_code)]
#[cfg(windows)]
mod table_designer_ui;
// QueryWindow: show it from another window with QueryWindowUi::show(ui.hwnd, query_window::QueryWindow::default())
// (or QueryWindowUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod query_window;
#[allow(dead_code)]
#[cfg(windows)]
mod query_window_ui;
// TableData: show it from another window with TableDataUi::show(ui.hwnd, table_data::TableData::default())
// (or TableDataUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod table_data;
#[allow(dead_code)]
#[cfg(windows)]
mod table_data_ui;
// KeySlotsWindow: show it from another window with KeySlotsWindowUi::show(ui.hwnd, key_slots_window::KeySlotsWindow::default())
// (or KeySlotsWindowUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod key_slots_window;
#[allow(dead_code)]
#[cfg(windows)]
mod key_slots_window_ui;
// PersonDialog: show it from another window with PersonDialogUi::show(ui.hwnd, person_dialog::PersonDialog::default())
// (or PersonDialogUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod person_dialog;
#[allow(dead_code)]
#[cfg(windows)]
mod person_dialog_ui;
// RecoveryKeyDialog: show it from another window with RecoveryKeyDialogUi::show(ui.hwnd, recovery_key_dialog::RecoveryKeyDialog::default())
// (or RecoveryKeyDialogUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod recovery_key_dialog;
#[allow(dead_code)]
#[cfg(windows)]
mod recovery_key_dialog_ui;
// UserDialog: show it from another window with UserDialogUi::show(ui.hwnd, user_dialog::UserDialog::default())
// (or UserDialogUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod user_dialog;
#[allow(dead_code)]
#[cfg(windows)]
mod user_dialog_ui;
// HistoryWindow: show it from another window with HistoryWindowUi::show(ui.hwnd, history_window::HistoryWindow::default())
// (or HistoryWindowUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod history_window;
#[allow(dead_code)]
#[cfg(windows)]
mod history_window_ui;
// DiagramWindow: show it from another window with DiagramWindowUi::show(ui.hwnd, diagram_window::DiagramWindow::default())
// (or DiagramWindowUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod diagram_window;
#[allow(dead_code)]
#[cfg(windows)]
mod diagram_window_ui;
// OptionsWindow: show it from another window with OptionsWindowUi::show(ui.hwnd, options_window::OptionsWindow::default())
// (or OptionsWindowUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod options_window;
#[allow(dead_code)]
#[cfg(windows)]
mod options_window_ui;
// LessonsWindow: show it from another window with LessonsWindowUi::show(ui.hwnd, lessons_window::LessonsWindow::default())
// (or LessonsWindowUi::show_dialog(...) to wait until it is closed).
#[allow(dead_code)]
#[cfg(windows)]
mod lessons_window;
#[allow(dead_code)]
#[cfg(windows)]
mod lessons_window_ui;

#[cfg(windows)]
fn main() {
    text::load();
    options::load();
    engine::install();
    selftest::start();
    main_window_ui::MainWindowUi::run(main_window::MainWindow::default());
}

/// On Linux (built from the same source, `--target x86_64-unknown-linux-musl`): the engine and the files' code
/// (engine, source, dump, csv, backup, history, lessons...) are here; the windows come when phai-ui's Linux forms
/// (phai_ui::os) have what they use - grids, trees, tabs, menus, MDI, print, the browser control - and
/// phai-editor's SQL box builds there (HANDOFF, 2026-12-16).
#[cfg(not(windows))]
fn main() {
    text::load();
    eprintln!("Phai DB Studio {}: its windows are not on Linux yet (phai-ui's Linux forms lack grids, trees, tabs, menus, MDI, print and the SQL editor). This build has the engine only.", env!("CARGO_PKG_VERSION"));
    std::process::exit(1);
}
