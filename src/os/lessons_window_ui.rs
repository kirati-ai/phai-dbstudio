// Made by Phai Studio from lessons_window.phf for Linux - do not change this file; change the form.
// The same LessonsWindowUi and LessonsWindowEvents as lessons_window_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "SQL Lessons",
    "&Lesson",
    "Run",
    "Display Plan",
    "Check My Answer",
    "Previous Lesson",
    "Next Lesson",
    "Reset Practice Data",
    "Close",
    "< Previous",
    "Next >",
    "The practice data made again as it starts: what you changed with Run is gone",
    "Runs the SQL in the box on the practice data (F5)",
    "Plan",
    "The plan the database chooses for the query, without running it (Ctrl+L)",
    "Example",
    "The lesson's example back in the box",
    "Runs your SQL and the answer each on a fresh copy of the practice data and compares them (F6)",
    "Show Answer",
    "Open in a Query",
    "The SQL in a Query window of its own, on the practice data",
    "Result",
    "Ready",
];

/// The window and every control in it, by the ids the form gives them.
pub struct LessonsWindowUi {
    pub hwnd: HWND,
    area: HWND,
    pub lessons: phai_ui::ctl::ListBox,
    pub previous_button: phai_ui::ctl::Button,
    pub next_button: phai_ui::ctl::Button,
    pub reset_button: phai_ui::ctl::Button,
    pub page: phai_ui::ctl::WebBrowser,
    pub sql: phai_ui::ctl::TextBox,
    pub run_button: phai_ui::ctl::Button,
    pub plan_button: phai_ui::ctl::Button,
    pub example_button: phai_ui::ctl::Button,
    pub check_button: phai_ui::ctl::Button,
    pub answer_button: phai_ui::ctl::Button,
    pub query_button: phai_ui::ctl::Button,
    pub said: phai_ui::ctl::Label,
    pub results: phai_ui::ctl::Grid,
    pub status: phai_ui::ctl::StatusBar,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait LessonsWindowEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &LessonsWindowUi) {}
    fn run(&mut self, ui: &LessonsWindowUi) {}
    fn plan(&mut self, ui: &LessonsWindowUi) {}
    fn check(&mut self, ui: &LessonsWindowUi) {}
    fn previous(&mut self, ui: &LessonsWindowUi) {}
    fn next(&mut self, ui: &LessonsWindowUi) {}
    fn reset(&mut self, ui: &LessonsWindowUi) {}
    fn close_window(&mut self, ui: &LessonsWindowUi) {}
    fn lesson_chosen(&mut self, ui: &LessonsWindowUi) {}
    fn page_message(&mut self, ui: &LessonsWindowUi) {}
    fn show_example(&mut self, ui: &LessonsWindowUi) {}
    fn show_answer(&mut self, ui: &LessonsWindowUi) {}
    fn open_query(&mut self, ui: &LessonsWindowUi) {}
}

struct Host<E> {
    ui: LessonsWindowUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: LessonsWindowEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &LessonsWindowUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: LessonsWindowEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &LessonsWindowUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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
fn chosen<E: LessonsWindowEvents + 'static>(me: &Me<E>) -> impl FnMut(&String) + 'static {
    call_with(me, |e: &mut E, ui: &LessonsWindowUi, id: &String| match id.as_str() {
        "run" => e.run(ui),
        "plan" => e.plan(ui),
        "check" => e.check(ui),
        "previous" => e.previous(ui),
        "next" => e.next(ui),
        "reset" => e.reset(ui),
        "close_window" => e.close_window(ui),
        _ => {}
    })
}

impl LessonsWindowUi {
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
    pub fn run<E: LessonsWindowEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: LessonsWindowEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: LessonsWindowEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: LessonsWindowEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: LessonsWindowEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("SQL Lessons"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("SQL Lessons"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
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
    pub fn begin_invoke<E: LessonsWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &LessonsWindowUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<LessonsWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: LessonsWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &LessonsWindowUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<LessonsWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("SQL Lessons"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.previous_button.hwnd()), t("< Previous"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.next_button.hwnd()), t("Next >"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.reset_button.hwnd()), t("Reset Practice Data"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.run_button.hwnd()), t("Run"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.plan_button.hwnd()), t("Plan"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.example_button.hwnd()), t("Example"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.check_button.hwnd()), t("Check My Answer"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.answer_button.hwnd()), t("Show Answer"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.query_button.hwnd()), t("Open in a Query"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.status.hwnd()), t("Ready"));
    }

    fn make<E: LessonsWindowEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: LessonsWindowEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("LessonsWindow", t("SQL Lessons"), (1100, 800), main);
        form::stack_when_narrow(area);
        let lessons = form::control(area, "listbox", "lessons", "", "", Place { x: 12, y: 12, w: 250, h: 640, anchor: "left top bottom", dock: "none", within: (1100, 800), phone: "read" });
        form::set_items(lessons, &[]);
        let previous_button = form::control(area, "button", "previous_button", "", t("< Previous"), Place { x: 12, y: 660, w: 122, h: 28, anchor: "left bottom", dock: "none", within: (1100, 800), phone: "read" });
        let next_button = form::control(area, "button", "next_button", "primary", t("Next >"), Place { x: 140, y: 660, w: 122, h: 28, anchor: "left bottom", dock: "none", within: (1100, 800), phone: "read" });
        let reset_button = form::control(area, "button", "reset_button", "", t("Reset Practice Data"), Place { x: 12, y: 694, w: 250, h: 28, anchor: "left bottom", dock: "none", within: (1100, 800), phone: "read" });
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(reset_button), t("The practice data made again as it starts: what you changed with Run is gone"));
        let page = form::control(area, "browser", "page", "", "", Place { x: 276, y: 12, w: 812, h: 360, anchor: "left top right", dock: "none", within: (1100, 800), phone: "read" });
        let sql = form::control(area, "textarea", "sql", "", "", Place { x: 276, y: 380, w: 812, h: 96, anchor: "left top right", dock: "none", within: (1100, 800), phone: "read" });
        phai_editor::view::attach(sql, ""); phai_editor::view::set_language(sql, phai_editor::syntax::Language::named("sql"));
        let run_button = form::control(area, "button", "run_button", "primary", t("Run"), Place { x: 276, y: 484, w: 90, h: 28, anchor: "", dock: "none", within: (1100, 800), phone: "read" });
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(run_button), t("Runs the SQL in the box on the practice data (F5)"));
        let plan_button = form::control(area, "button", "plan_button", "", t("Plan"), Place { x: 372, y: 484, w: 80, h: 28, anchor: "", dock: "none", within: (1100, 800), phone: "read" });
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(plan_button), t("The plan the database chooses for the query, without running it (Ctrl+L)"));
        let example_button = form::control(area, "button", "example_button", "", t("Example"), Place { x: 458, y: 484, w: 90, h: 28, anchor: "", dock: "none", within: (1100, 800), phone: "read" });
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(example_button), t("The lesson's example back in the box"));
        let check_button = form::control(area, "button", "check_button", "", t("Check My Answer"), Place { x: 554, y: 484, w: 150, h: 28, anchor: "", dock: "none", within: (1100, 800), phone: "read" });
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(check_button), t("Runs your SQL and the answer each on a fresh copy of the practice data and compares them (F6)"));
        let answer_button = form::control(area, "button", "answer_button", "", t("Show Answer"), Place { x: 710, y: 484, w: 120, h: 28, anchor: "", dock: "none", within: (1100, 800), phone: "read" });
        let query_button = form::control(area, "button", "query_button", "", t("Open in a Query"), Place { x: 936, y: 484, w: 152, h: 28, anchor: "top right", dock: "none", within: (1100, 800), phone: "read" });
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(query_button), t("The SQL in a Query window of its own, on the practice data"));
        let said = form::control(area, "label", "said", "", "", Place { x: 276, y: 518, w: 812, h: 34, anchor: "left top right", dock: "none", within: (1100, 800), phone: "read" });
        let results = form::control(area, "grid", "results", "", "", Place { x: 276, y: 556, w: 812, h: 166, anchor: "all", dock: "none", within: (1100, 800), phone: "read" });
        form::set_columns(results, &[(t("Result"), 200)]);
        phai_ui::ctl::TextBox(results).set_read_only(true);
        let status = form::control(area, "statusbar", "status", "", t("Ready"), Place { x: 0, y: 0, w: 0, h: 26, anchor: "", dock: "bottom", within: (1100, 800), phone: "read" });
        let me: Me<E> = Rc::new(OnceCell::new());
        let menus = vec![phai_ui::menu::Menu { label: t("&Lesson"), items: vec![phai_ui::menu::Item { id: "run", label: t("Run"), key: "F5", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "plan", label: t("Display Plan"), key: "Ctrl+L", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "check", label: t("Check My Answer"), key: "F6", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "previous", label: t("Previous Lesson"), key: "Alt+Left", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "next", label: t("Next Lesson"), key: "Alt+Right", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "reset", label: t("Reset Practice Data"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "close_window", label: t("Close"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }];
        phai_ui::menu::shortcuts(hwnd, &menus, chosen(&me));
        phai_ui::menu::menu_bar(hwnd, menus, chosen(&me));
        let ui = LessonsWindowUi {
            hwnd,
            area,
            lessons: phai_ui::ctl::ListBox(lessons),
            previous_button: phai_ui::ctl::Button(previous_button),
            next_button: phai_ui::ctl::Button(next_button),
            reset_button: phai_ui::ctl::Button(reset_button),
            page: phai_ui::ctl::WebBrowser(page),
            sql: phai_ui::ctl::TextBox(sql),
            run_button: phai_ui::ctl::Button(run_button),
            plan_button: phai_ui::ctl::Button(plan_button),
            example_button: phai_ui::ctl::Button(example_button),
            check_button: phai_ui::ctl::Button(check_button),
            answer_button: phai_ui::ctl::Button(answer_button),
            query_button: phai_ui::ctl::Button(query_button),
            said: phai_ui::ctl::Label(said),
            results: phai_ui::ctl::Grid(results),
            status: phai_ui::ctl::StatusBar(status),
        };
        form::on(ui.lessons.hwnd(), "change", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.lesson_chosen(ui)));
        form::on(ui.previous_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.previous(ui)));
        form::on(ui.next_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.next(ui)));
        form::on(ui.reset_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.reset(ui)));
        form::on(ui.run_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.run(ui)));
        form::on(ui.plan_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.plan(ui)));
        form::on(ui.example_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.show_example(ui)));
        form::on(ui.check_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.check(ui)));
        form::on(ui.answer_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.show_answer(ui)));
        form::on(ui.query_button.hwnd(), "click", call(&me, |e: &mut E, ui: &LessonsWindowUi| e.open_query(ui)));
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
