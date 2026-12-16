// Made by Phai Studio from table_designer.phf for Linux - do not change this file; change the form.
// The same TableDesignerUi and TableDesignerEvents as table_designer_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "Table Designer",
    "Ready",
    "Table name",
    "Columns",
    "Indexes",
    "Foreign keys",
    "SQL",
    "Name",
    "Data type",
    "Allow nulls",
    "Primary key",
    "Auto number",
    "Default",
    "Add",
    "Remove",
    "Move up",
    "Move down",
    "Unique",
    "References table",
    "Referenced columns",
    "On delete",
    "On update",
    "Save",
    "Close",
];

/// The window and every control in it, by the ids the form gives them.
pub struct TableDesignerUi {
    pub hwnd: HWND,
    area: HWND,
    pub status: phai_ui::ctl::StatusBar,
    pub name_label: phai_ui::ctl::Label,
    pub table_name: phai_ui::ctl::TextBox,
    pub where_label: phai_ui::ctl::Label,
    pub pages: phai_ui::ctl::TabControl,
    pub columns: phai_ui::ctl::Grid,
    pub add_column: phai_ui::ctl::Button,
    pub remove_column: phai_ui::ctl::Button,
    pub column_up: phai_ui::ctl::Button,
    pub column_down: phai_ui::ctl::Button,
    pub indexes: phai_ui::ctl::Grid,
    pub add_index: phai_ui::ctl::Button,
    pub remove_index: phai_ui::ctl::Button,
    pub fkeys: phai_ui::ctl::Grid,
    pub add_fkey: phai_ui::ctl::Button,
    pub remove_fkey: phai_ui::ctl::Button,
    pub script: phai_ui::ctl::TextBox,
    pub hint: phai_ui::ctl::Label,
    pub save: phai_ui::ctl::Button,
    pub close: phai_ui::ctl::Button,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait TableDesignerEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &TableDesignerUi) {}
    fn design_changed(&mut self, ui: &TableDesignerUi) {}
    fn page_changed(&mut self, ui: &TableDesignerUi) {}
    fn add_column_clicked(&mut self, ui: &TableDesignerUi) {}
    fn remove_column_clicked(&mut self, ui: &TableDesignerUi) {}
    fn column_up_clicked(&mut self, ui: &TableDesignerUi) {}
    fn column_down_clicked(&mut self, ui: &TableDesignerUi) {}
    fn add_index_clicked(&mut self, ui: &TableDesignerUi) {}
    fn remove_index_clicked(&mut self, ui: &TableDesignerUi) {}
    fn add_fkey_clicked(&mut self, ui: &TableDesignerUi) {}
    fn remove_fkey_clicked(&mut self, ui: &TableDesignerUi) {}
    fn save_clicked(&mut self, ui: &TableDesignerUi) {}
    fn close_clicked(&mut self, ui: &TableDesignerUi) {}
}

struct Host<E> {
    ui: TableDesignerUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: TableDesignerEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &TableDesignerUi) + 'static) -> impl FnMut() + 'static {
    let me = me.clone();
    move || {
        if let Some(h) = me.get().and_then(|w| w.upgrade()) {
            if let Ok(mut h) = h.try_borrow_mut() {
                let Host { ui, events } = &mut *h;
                f(events, ui);
            }
        }
    }
}

/// The same, given what happened.
fn call_with<E: TableDesignerEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &TableDesignerUi, &A) + 'static) -> impl FnMut(&A) + 'static {
    let me = me.clone();
    move |a: &A| {
        if let Some(h) = me.get().and_then(|w| w.upgrade()) {
            if let Ok(mut h) = h.try_borrow_mut() {
                let Host { ui, events } = &mut *h;
                f(events, ui, a);
            }
        }
    }
}

impl TableDesignerUi {
    /// Runs the window until it closes.
    pub fn run<E: TableDesignerEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: TableDesignerEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: TableDesignerEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: TableDesignerEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: TableDesignerEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
        let (hwnd, host) = Self::make_host(false, events);
        let answer = form::show_dialog(owner, hwnd);
        (answer, Rc::try_unwrap(host).ok().map(|h| h.into_inner().events))
    }

    /// Closes the window.
    pub fn close(&self) {
        form::close(self.hwnd);
    }

    pub fn message_box(&self, text: &str, caption: &str, buttons: form::MessageBoxButtons, icon: form::MessageBoxIcon) -> form::DialogResult {
        form::message_box(self.hwnd, text, caption, buttons, icon)
    }

    pub fn prompt(&self, prompt: &str, default: &str) -> Option<String> {
        form::input_box(prompt, default)
    }

    pub fn open_file(&self, filter: &str) -> Option<std::path::PathBuf> {
        phai_ui::components::OpenFileDialog::new(self.hwnd, "", filter, "", "", false).show_dialog()
    }

    pub fn save_file(&self, filter: &str, name: &str) -> Option<std::path::PathBuf> {
        phai_ui::components::SaveFileDialog::new(self.hwnd, "", filter, "", "").show_dialog_named(name)
    }

    pub fn choose_folder(&self) -> Option<std::path::PathBuf> {
        phai_ui::components::FolderBrowserDialog::new(self.hwnd, "", "").show_dialog()
    }

    pub fn alert(&self, text: &str) {
        form::message_box(self.hwnd, text, &t("Table Designer"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("Table Designer"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
    }

    /// The words in the window's title bar.
    pub fn title(&self) -> String {
        form::title(self.hwnd)
    }

    /// Changes the words in the window's title bar.
    pub fn set_title(&self, s: &str) {
        form::set_title(self.hwnd, s)
    }

    /// A handle other threads use to run work on this window's thread - [`Self::begin_invoke`].
    pub fn invoker(&self) -> phai_ui::invoke::Invoker {
        phai_ui::invoke::Invoker::new(self.hwnd)
    }

    /// From any thread: `f` runs on the window's thread with the program and the controls, soon; returns at once - WinForms' BeginInvoke. `false` when the window is gone.
    pub fn begin_invoke<E: TableDesignerEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &TableDesignerUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<TableDesignerUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: TableDesignerEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &TableDesignerUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<TableDesignerUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("Table Designer"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.status.hwnd()), t("Ready"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.name_label.hwnd()), t("Table name"));
        form::set_tab_names(self.pages.hwnd(), &[t("Columns"), t("Indexes"), t("Foreign keys"), t("SQL")]);
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.add_column.hwnd()), t("Add"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.remove_column.hwnd()), t("Remove"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.column_up.hwnd()), t("Move up"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.column_down.hwnd()), t("Move down"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.add_index.hwnd()), t("Add"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.remove_index.hwnd()), t("Remove"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.add_fkey.hwnd()), t("Add"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.remove_fkey.hwnd()), t("Remove"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.save.hwnd()), t("Save"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.close.hwnd()), t("Close"));
    }

    /// pages and its chosen page shown - or it and every page of it hidden.
    pub fn show_tabs_pages(&self, on: bool) {
        phai_ui::ctl::Control::set_visible(self.pages, on)
    }

    fn make<E: TableDesignerEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: TableDesignerEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("TableDesigner", t("Table Designer"), (860, 560), main);
        form::stack_when_narrow(area);
        let status = form::control(area, "statusbar", "status", "", t("Ready"), Place { x: 0, y: 0, w: 0, h: 26, anchor: "", dock: "bottom", within: (860, 560), phone: "read" });
        let name_label = form::control(area, "label", "name_label", "", t("Table name"), Place { x: 12, y: 14, w: 80, h: 23, anchor: "", dock: "none", within: (860, 560), phone: "read" });
        let table_name = form::control(area, "edit", "table_name", "", "", Place { x: 96, y: 12, w: 260, h: 23, anchor: "", dock: "none", within: (860, 560), phone: "read" });
        let where_label = form::control(area, "label", "where_label", "muted", "", Place { x: 372, y: 14, w: 476, h: 23, anchor: "left top right", dock: "none", within: (860, 560), phone: "read" });
        let pages = form::control(area, "tabs", "pages", "", "", Place { x: 12, y: 46, w: 836, h: 30, anchor: "left top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_tabs(pages, area, &[t("Columns"), t("Indexes"), t("Foreign keys"), t("SQL")]);
        let columns = form::control(area, "grid", "columns", "", "", Place { x: 12, y: 80, w: 728, h: 400, anchor: "all", dock: "none", within: (860, 560), phone: "read" });
        form::set_columns(columns, &[(t("Name"), 170), (t("Data type"), 150), (t("Allow nulls"), 80), (t("Primary key"), 80), (t("Auto number"), 90), (t("Default"), 150)]);
        phai_ui::grid::set_column(columns, 0, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(columns, 1, phai_ui::grid::Column { editor: phai_ui::grid::Editor::Combo(vec![]), allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(columns, 2, phai_ui::grid::Column { align: phai_ui::grid::Align::Center, editor: phai_ui::grid::Editor::Check, allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(columns, 3, phai_ui::grid::Column { align: phai_ui::grid::Align::Center, editor: phai_ui::grid::Editor::Check, allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(columns, 4, phai_ui::grid::Column { align: phai_ui::grid::Align::Center, editor: phai_ui::grid::Editor::Check, allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(columns, 5, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        form::set_page(columns, "pages", 0);
        let add_column = form::control(area, "button", "add_column", "", t("Add"), Place { x: 752, y: 80, w: 96, h: 25, anchor: "top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(add_column, "pages", 0);
        let remove_column = form::control(area, "button", "remove_column", "", t("Remove"), Place { x: 752, y: 110, w: 96, h: 25, anchor: "top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(remove_column, "pages", 0);
        let column_up = form::control(area, "button", "column_up", "", t("Move up"), Place { x: 752, y: 150, w: 96, h: 25, anchor: "top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(column_up, "pages", 0);
        let column_down = form::control(area, "button", "column_down", "", t("Move down"), Place { x: 752, y: 180, w: 96, h: 25, anchor: "top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(column_down, "pages", 0);
        let indexes = form::control(area, "grid", "indexes", "", "", Place { x: 12, y: 80, w: 728, h: 400, anchor: "all", dock: "none", within: (860, 560), phone: "read" });
        form::set_columns(indexes, &[(t("Name"), 200), (t("Columns"), 380), (t("Unique"), 80)]);
        phai_ui::grid::set_column(indexes, 0, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(indexes, 1, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(indexes, 2, phai_ui::grid::Column { align: phai_ui::grid::Align::Center, editor: phai_ui::grid::Editor::Check, allow_sort: false, ..phai_ui::grid::Column::new() });
        form::set_page(indexes, "pages", 1);
        let add_index = form::control(area, "button", "add_index", "", t("Add"), Place { x: 752, y: 80, w: 96, h: 25, anchor: "top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(add_index, "pages", 1);
        let remove_index = form::control(area, "button", "remove_index", "", t("Remove"), Place { x: 752, y: 110, w: 96, h: 25, anchor: "top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(remove_index, "pages", 1);
        let fkeys = form::control(area, "grid", "fkeys", "", "", Place { x: 12, y: 80, w: 728, h: 400, anchor: "all", dock: "none", within: (860, 560), phone: "read" });
        form::set_columns(fkeys, &[(t("Name"), 130), (t("Columns"), 120), (t("References table"), 140), (t("Referenced columns"), 130), (t("On delete"), 95), (t("On update"), 95)]);
        phai_ui::grid::set_column(fkeys, 0, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 1, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 2, phai_ui::grid::Column { editor: phai_ui::grid::Editor::Combo(vec![]), allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 3, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 4, phai_ui::grid::Column { editor: phai_ui::grid::Editor::Combo(vec!["NO ACTION".to_string(), "RESTRICT".to_string(), "CASCADE".to_string(), "SET NULL".to_string(), "SET DEFAULT".to_string()]), allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 5, phai_ui::grid::Column { editor: phai_ui::grid::Editor::Combo(vec!["NO ACTION".to_string(), "RESTRICT".to_string(), "CASCADE".to_string(), "SET NULL".to_string(), "SET DEFAULT".to_string()]), allow_sort: false, ..phai_ui::grid::Column::new() });
        form::set_page(fkeys, "pages", 2);
        let add_fkey = form::control(area, "button", "add_fkey", "", t("Add"), Place { x: 752, y: 80, w: 96, h: 25, anchor: "top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(add_fkey, "pages", 2);
        let remove_fkey = form::control(area, "button", "remove_fkey", "", t("Remove"), Place { x: 752, y: 110, w: 96, h: 25, anchor: "top right", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(remove_fkey, "pages", 2);
        let script = form::control(area, "textarea", "script", "", "", Place { x: 12, y: 80, w: 836, h: 400, anchor: "all", dock: "none", within: (860, 560), phone: "read" });
        form::set_page(script, "pages", 3);
        phai_ui::ctl::TextBox(script).set_read_only(true);
        let hint = form::control(area, "label", "hint", "muted", "", Place { x: 12, y: 496, w: 640, h: 23, anchor: "left right bottom", dock: "none", within: (860, 560), phone: "read" });
        let save = form::control(area, "button", "save", "primary", t("Save"), Place { x: 672, y: 492, w: 85, h: 25, anchor: "right bottom", dock: "none", within: (860, 560), phone: "read" });
        let close = form::control(area, "button", "close", "", t("Close"), Place { x: 763, y: 492, w: 85, h: 25, anchor: "right bottom", dock: "none", within: (860, 560), phone: "read" });
        let me: Me<E> = Rc::new(OnceCell::new());
        let ui = TableDesignerUi {
            hwnd,
            area,
            status: phai_ui::ctl::StatusBar(status),
            name_label: phai_ui::ctl::Label(name_label),
            table_name: phai_ui::ctl::TextBox(table_name),
            where_label: phai_ui::ctl::Label(where_label),
            pages: phai_ui::ctl::TabControl(pages),
            columns: phai_ui::ctl::Grid(columns),
            add_column: phai_ui::ctl::Button(add_column),
            remove_column: phai_ui::ctl::Button(remove_column),
            column_up: phai_ui::ctl::Button(column_up),
            column_down: phai_ui::ctl::Button(column_down),
            indexes: phai_ui::ctl::Grid(indexes),
            add_index: phai_ui::ctl::Button(add_index),
            remove_index: phai_ui::ctl::Button(remove_index),
            fkeys: phai_ui::ctl::Grid(fkeys),
            add_fkey: phai_ui::ctl::Button(add_fkey),
            remove_fkey: phai_ui::ctl::Button(remove_fkey),
            script: phai_ui::ctl::TextBox(script),
            hint: phai_ui::ctl::Label(hint),
            save: phai_ui::ctl::Button(save),
            close: phai_ui::ctl::Button(close),
        };
        form::on(ui.table_name.hwnd(), "input", call(&me, |e: &mut E, ui: &TableDesignerUi| e.design_changed(ui)));
        form::on(ui.pages.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.page_changed(ui)));
        form::on(ui.columns.hwnd(), "input", call(&me, |e: &mut E, ui: &TableDesignerUi| e.design_changed(ui)));
        form::on(ui.add_column.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.add_column_clicked(ui)));
        form::on(ui.remove_column.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.remove_column_clicked(ui)));
        form::on(ui.column_up.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.column_up_clicked(ui)));
        form::on(ui.column_down.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.column_down_clicked(ui)));
        form::on(ui.indexes.hwnd(), "input", call(&me, |e: &mut E, ui: &TableDesignerUi| e.design_changed(ui)));
        form::on(ui.add_index.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.add_index_clicked(ui)));
        form::on(ui.remove_index.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.remove_index_clicked(ui)));
        form::on(ui.fkeys.hwnd(), "input", call(&me, |e: &mut E, ui: &TableDesignerUi| e.design_changed(ui)));
        form::on(ui.add_fkey.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.add_fkey_clicked(ui)));
        form::on(ui.remove_fkey.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.remove_fkey_clicked(ui)));
        form::on(ui.save.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.save_clicked(ui)));
        form::on(ui.close.hwnd(), "click", call(&me, |e: &mut E, ui: &TableDesignerUi| e.close_clicked(ui)));
        let host = Rc::new(RefCell::new(Host { ui, events }));
        let _ = me.set(Rc::downgrade(&host));
        form::set_default_buttons(hwnd, None, Some(host.borrow().ui.close.hwnd()));
        {
            let me = me.clone();
            phai_ui::invoke::serve(hwnd, move |work: phai_ui::invoke::Work| {
                let Some(h) = me.get().and_then(|w| w.upgrade()) else { return None };
                let Ok(mut h) = h.try_borrow_mut() else { return Some(work) };
                let Host { ui, events } = &mut *h;
                work(events, ui);
                None
            });
        }
        {
            let mut h = host.borrow_mut();
            let Host { ui, events } = &mut *h;
            events.loaded(ui);
        }
        (hwnd, host)
    }
}
