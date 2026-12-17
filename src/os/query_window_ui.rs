// Made by Phai Studio from query_window.phf for Linux - do not change this file; change the form.
// The same QueryWindowUi and QueryWindowEvents as query_window_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "Query",
    "&Query",
    "Run",
    "Display Plan",
    "History...",
    "Results to Text",
    "Results to Grid",
    "Show Results Pane",
    "Switch Pane",
    "Open SQL File...",
    "Save SQL File...",
    "Export Results to CSV...",
    "Close",
    "&Edit",
    "Comment Selection",
    "Uncomment Selection",
    "Make Uppercase",
    "Make Lowercase",
    "Run (F5)",
    "Ready",
    "As text",
    "Result",
];

/// The window and every control in it, by the ids the form gives them.
pub struct QueryWindowUi {
    pub hwnd: HWND,
    area: HWND,
    pub toolbar: HWND,
    pub status: phai_ui::ctl::StatusBar,
    pub halves: phai_ui::ctl::SplitContainer,
    pub sql: phai_ui::ctl::TextBox,
    pub sets: phai_ui::ctl::ComboBox,
    pub as_text: phai_ui::ctl::CheckBox,
    pub results: phai_ui::ctl::Grid,
    pub text: phai_ui::ctl::TextBox,
    pub messages: phai_ui::ctl::TextBox,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait QueryWindowEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &QueryWindowUi) {}
    fn run(&mut self, ui: &QueryWindowUi) {}
    fn plan(&mut self, ui: &QueryWindowUi) {}
    fn history(&mut self, ui: &QueryWindowUi) {}
    fn results_to_text(&mut self, ui: &QueryWindowUi) {}
    fn results_to_grid(&mut self, ui: &QueryWindowUi) {}
    fn results_pane(&mut self, ui: &QueryWindowUi) {}
    fn switch_pane(&mut self, ui: &QueryWindowUi) {}
    fn open_sql(&mut self, ui: &QueryWindowUi) {}
    fn save_sql(&mut self, ui: &QueryWindowUi) {}
    fn export_csv(&mut self, ui: &QueryWindowUi) {}
    fn close_window(&mut self, ui: &QueryWindowUi) {}
    fn comment(&mut self, ui: &QueryWindowUi) {}
    fn uncomment(&mut self, ui: &QueryWindowUi) {}
    fn upper(&mut self, ui: &QueryWindowUi) {}
    fn lower(&mut self, ui: &QueryWindowUi) {}
    fn set_chosen(&mut self, ui: &QueryWindowUi) {}
    fn as_text_clicked(&mut self, ui: &QueryWindowUi) {}
}

struct Host<E> {
    ui: QueryWindowUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: QueryWindowEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &QueryWindowUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: QueryWindowEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &QueryWindowUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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

/// A menu item or toolbar button chosen: its method.
fn chosen<E: QueryWindowEvents + 'static>(me: &Me<E>) -> impl FnMut(&String) + 'static {
    call_with(me, |e: &mut E, ui: &QueryWindowUi, id: &String| match id.as_str() {
        "run" => e.run(ui),
        "plan" => e.plan(ui),
        "history" => e.history(ui),
        "results_to_text" => e.results_to_text(ui),
        "results_to_grid" => e.results_to_grid(ui),
        "results_pane" => e.results_pane(ui),
        "switch_pane" => e.switch_pane(ui),
        "open_sql" => e.open_sql(ui),
        "save_sql" => e.save_sql(ui),
        "export_csv" => e.export_csv(ui),
        "close_window" => e.close_window(ui),
        "comment" => e.comment(ui),
        "uncomment" => e.uncomment(ui),
        "upper" => e.upper(ui),
        "lower" => e.lower(ui),
        _ => {}
    })
}

impl QueryWindowUi {
    /// Whether menu item (or toolbar button) `item` is ticked - its id in the form.
    pub fn item_checked(&self, item: &str) -> bool {
        phai_ui::menu::item_checked(self.hwnd, item)
    }

    /// Ticks menu item (and toolbar button) `item`, or takes the tick away - Checked.
    pub fn set_item_checked(&self, item: &str, on: bool) {
        phai_ui::menu::set_item_checked(self.hwnd, item, on)
    }

    /// Menu item (and toolbar button) `item` usable or greyed - Enabled.
    pub fn set_item_enabled(&self, item: &str, on: bool) {
        phai_ui::menu::set_item_enabled(self.hwnd, item, on)
    }

    /// Runs the window until it closes.
    pub fn run<E: QueryWindowEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: QueryWindowEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: QueryWindowEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: QueryWindowEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: QueryWindowEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("Query"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("Query"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
    }

    /// The words in the window's title bar.
    pub fn title(&self) -> String {
        form::title(self.hwnd)
    }

    /// Changes the words in the window's title bar.
    pub fn set_title(&self, s: &str) {
        form::set_title(self.hwnd, s)
    }

    /// Changes the words of menu item (and toolbar button) `item`.
    pub fn set_item_text(&self, item: &str, text: &str) {
        phai_ui::menu::set_item_text(self.hwnd, item, text)
    }

    /// A handle other threads use to run work on this window's thread - [`Self::begin_invoke`].
    pub fn invoker(&self) -> phai_ui::invoke::Invoker {
        phai_ui::invoke::Invoker::new(self.hwnd)
    }

    /// From any thread: `f` runs on the window's thread with the program and the controls, soon; returns at once - WinForms' BeginInvoke. `false` when the window is gone.
    pub fn begin_invoke<E: QueryWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &QueryWindowUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<QueryWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: QueryWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &QueryWindowUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<QueryWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("Query"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.status.hwnd()), t("Ready"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.as_text.hwnd()), t("As text"));
    }

    fn make<E: QueryWindowEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: QueryWindowEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("QueryWindow", t("Query"), (900, 600), main);
        form::stack_when_narrow(area);
        let status = form::control(area, "statusbar", "status", "", t("Ready"), Place { x: 0, y: 0, w: 0, h: 26, anchor: "", dock: "bottom", within: (900, 600), phone: "read" });
        let halves = form::control(area, "split", "halves", "", "", Place { x: 0, y: 0, w: 900, h: 540, anchor: "", dock: "fill", within: (900, 600), phone: "read" });
        form::set_split(halves, false, 220, &["sql"], &["sets", "as_text", "results", "text", "messages"]);
        let sql = form::control(area, "textarea", "sql", "", "", Place { x: 8, y: 0, w: 884, h: 218, anchor: "all", dock: "none", within: (900, 600), phone: "read" });
        phai_editor::view::attach(sql, ""); phai_editor::view::set_language(sql, phai_editor::syntax::Language::named("sql"));
        let sets = form::control(area, "combo", "sets", "", "", Place { x: 8, y: 226, w: 216, h: 25, anchor: "left top", dock: "none", within: (900, 600), phone: "read" });
        form::set_items(sets, &[]);
        let as_text = form::control(area, "checkbox", "as_text", "", t("As text"), Place { x: 234, y: 228, w: 140, h: 22, anchor: "left top", dock: "none", within: (900, 600), phone: "read" });
        let results = form::control(area, "grid", "results", "", "", Place { x: 8, y: 256, w: 884, h: 200, anchor: "all", dock: "none", within: (900, 600), phone: "read" });
        form::set_columns(results, &[(t("Result"), 200)]);
        phai_ui::ctl::TextBox(results).set_read_only(true);
        let text = form::control(area, "textarea", "text", "", "", Place { x: 8, y: 256, w: 884, h: 200, anchor: "all", dock: "none", within: (900, 600), phone: "read" });
        phai_ui::props::word_wrap(text, false);
        phai_ui::ctl::TextBox(text).set_read_only(true);
        phai_ui::ctl::Control::set_visible(phai_ui::ctl::Label(text), false);
        let messages = form::control(area, "textarea", "messages", "", "", Place { x: 8, y: 460, w: 884, h: 80, anchor: "left bottom right", dock: "none", within: (900, 600), phone: "read" });
        phai_ui::ctl::TextBox(messages).set_read_only(true);
        let me: Me<E> = Rc::new(OnceCell::new());
        let menus = vec![phai_ui::menu::Menu { label: t("&Query"), items: vec![phai_ui::menu::Item { id: "run", label: t("Run"), key: "F5", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "plan", label: t("Display Plan"), key: "Ctrl+L", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "history", label: t("History..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "results_to_text", label: t("Results to Text"), key: "Ctrl+T", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "results_to_grid", label: t("Results to Grid"), key: "Ctrl+D", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "results_pane", label: t("Show Results Pane"), key: "Ctrl+R", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "switch_pane", label: t("Switch Pane"), key: "F6", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "open_sql", label: t("Open SQL File..."), key: "Ctrl+O", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "save_sql", label: t("Save SQL File..."), key: "Ctrl+S", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "export_csv", label: t("Export Results to CSV..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "close_window", label: t("Close"), key: "Ctrl+F4", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }, phai_ui::menu::Menu { label: t("&Edit"), items: vec![phai_ui::menu::Item { id: "comment", label: t("Comment Selection"), key: "Ctrl+K, Ctrl+C", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "uncomment", label: t("Uncomment Selection"), key: "Ctrl+K, Ctrl+U", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "upper", label: t("Make Uppercase"), key: "Ctrl+Shift+U", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "lower", label: t("Make Lowercase"), key: "Ctrl+Shift+L", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }];
        phai_ui::menu::shortcuts(hwnd, &menus, chosen(&me));
        phai_ui::menu::menu_bar(hwnd, menus, chosen(&me));
        let toolbar = phai_ui::menu::toolbar(hwnd, area, vec![phai_ui::menu::Tool { id: "run", label: t("Run (F5)"), glyph: 59240, toggle: false }, phai_ui::menu::Tool { id: "plan", label: t("Display Plan"), glyph: 59169, toggle: false }, phai_ui::menu::Tool { id: "open_sql", label: t("Open SQL File..."), glyph: 59621, toggle: false }, phai_ui::menu::Tool { id: "save_sql", label: t("Save SQL File..."), glyph: 59214, toggle: false }, phai_ui::menu::Tool { id: "export_csv", label: t("Export Results to CSV..."), glyph: 59542, toggle: false }], 34, chosen(&me));
        let ui = QueryWindowUi {
            hwnd,
            area,
            toolbar,
            status: phai_ui::ctl::StatusBar(status),
            halves: phai_ui::ctl::SplitContainer(halves),
            sql: phai_ui::ctl::TextBox(sql),
            sets: phai_ui::ctl::ComboBox(sets),
            as_text: phai_ui::ctl::CheckBox(as_text),
            results: phai_ui::ctl::Grid(results),
            text: phai_ui::ctl::TextBox(text),
            messages: phai_ui::ctl::TextBox(messages),
        };
        form::on(ui.sets.hwnd(), "change", call(&me, |e: &mut E, ui: &QueryWindowUi| e.set_chosen(ui)));
        form::on(ui.as_text.hwnd(), "click", call(&me, |e: &mut E, ui: &QueryWindowUi| e.as_text_clicked(ui)));
        let host = Rc::new(RefCell::new(Host { ui, events }));
        let _ = me.set(Rc::downgrade(&host));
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
