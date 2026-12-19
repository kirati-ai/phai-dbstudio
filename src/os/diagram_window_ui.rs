// Made by Phai Studio from diagram_window.phf for Linux - do not change this file; change the form.
// The same DiagramWindowUi and DiagramWindowEvents as diagram_window_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "Database Diagram",
    "&Diagram",
    "Arrange Tables",
    "Save as Picture...",
    "Save as PDF...",
    "Print Preview...",
    "Print...",
    "Close",
    "Ready",
];

/// The window and every control in it, by the ids the form gives them.
pub struct DiagramWindowUi {
    pub hwnd: HWND,
    area: HWND,
    pub toolbar: HWND,
    pub status: phai_ui::ctl::StatusBar,
    pub canvas: phai_ui::ctl::Panel,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait DiagramWindowEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &DiagramWindowUi) {}
    fn arrange(&mut self, ui: &DiagramWindowUi) {}
    fn save_picture(&mut self, ui: &DiagramWindowUi) {}
    fn save_pdf(&mut self, ui: &DiagramWindowUi) {}
    fn print_preview(&mut self, ui: &DiagramWindowUi) {}
    fn print(&mut self, ui: &DiagramWindowUi) {}
    fn close_window(&mut self, ui: &DiagramWindowUi) {}
    fn canvas_mouse_down(&mut self, ui: &DiagramWindowUi, e: &phai_ui::events::MouseEventArgs) {}
    fn canvas_mouse_move(&mut self, ui: &DiagramWindowUi, e: &phai_ui::events::MouseEventArgs) {}
    fn canvas_mouse_up(&mut self, ui: &DiagramWindowUi, e: &phai_ui::events::MouseEventArgs) {}
    fn canvas_mouse_wheel(&mut self, ui: &DiagramWindowUi, e: &phai_ui::events::MouseEventArgs) {}
    fn canvas_paint(&mut self, ui: &DiagramWindowUi, e: &phai_ui::paint::PaintEventArgs) {}
}

struct Host<E> {
    ui: DiagramWindowUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: DiagramWindowEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &DiagramWindowUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: DiagramWindowEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &DiagramWindowUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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
fn chosen<E: DiagramWindowEvents + 'static>(me: &Me<E>) -> impl FnMut(&String) + 'static {
    call_with(me, |e: &mut E, ui: &DiagramWindowUi, id: &String| match id.as_str() {
        "arrange" => e.arrange(ui),
        "save_picture" => e.save_picture(ui),
        "save_pdf" => e.save_pdf(ui),
        "print_preview" => e.print_preview(ui),
        "print" => e.print(ui),
        "close_window" => e.close_window(ui),
        _ => {}
    })
}

impl DiagramWindowUi {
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
    pub fn run<E: DiagramWindowEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: DiagramWindowEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: DiagramWindowEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: DiagramWindowEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: DiagramWindowEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("Database Diagram"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("Database Diagram"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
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
    pub fn begin_invoke<E: DiagramWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &DiagramWindowUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<DiagramWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: DiagramWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &DiagramWindowUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<DiagramWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("Database Diagram"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.status.hwnd()), t("Ready"));
    }

    fn make<E: DiagramWindowEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: DiagramWindowEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("DiagramWindow", t("Database Diagram"), (1000, 680), main);
        form::stack_when_narrow(area);
        let status = form::control(area, "statusbar", "status", "", t("Ready"), Place { x: 0, y: 0, w: 0, h: 26, anchor: "", dock: "bottom", within: (1000, 680), phone: "read" });
        let canvas = form::control(area, "panel", "canvas", "", "", Place { x: 0, y: 34, w: 1000, h: 620, anchor: "", dock: "fill", within: (1000, 680), phone: "read" });
        let me: Me<E> = Rc::new(OnceCell::new());
        let menus = vec![phai_ui::menu::Menu { label: t("&Diagram"), items: vec![phai_ui::menu::Item { id: "arrange", label: t("Arrange Tables"), key: "Ctrl+R", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "save_picture", label: t("Save as Picture..."), key: "Ctrl+S", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "save_pdf", label: t("Save as PDF..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "print_preview", label: t("Print Preview..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "print", label: t("Print..."), key: "Ctrl+P", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "close_window", label: t("Close"), key: "Ctrl+W", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }];
        phai_ui::menu::shortcuts(hwnd, &menus, chosen(&me));
        phai_ui::menu::menu_bar(hwnd, menus, chosen(&me));
        let toolbar = phai_ui::menu::toolbar(hwnd, area, vec![phai_ui::menu::Tool { id: "arrange", label: t("Arrange Tables"), glyph: 384, toggle: false }, phai_ui::menu::Tool { id: "save_picture", label: t("Save as Picture..."), glyph: 59214, toggle: false }], 34, chosen(&me));
        let ui = DiagramWindowUi {
            hwnd,
            area,
            toolbar,
            status: phai_ui::ctl::StatusBar(status),
            canvas: phai_ui::ctl::Panel(canvas),
        };
        form::on_mouse(ui.canvas.hwnd(), "mousedown", call_with(&me, |e: &mut E, ui: &DiagramWindowUi, a: &phai_ui::events::MouseEventArgs| e.canvas_mouse_down(ui, a)));
        form::on_mouse(ui.canvas.hwnd(), "mousemove", call_with(&me, |e: &mut E, ui: &DiagramWindowUi, a: &phai_ui::events::MouseEventArgs| e.canvas_mouse_move(ui, a)));
        form::on_mouse(ui.canvas.hwnd(), "mouseup", call_with(&me, |e: &mut E, ui: &DiagramWindowUi, a: &phai_ui::events::MouseEventArgs| e.canvas_mouse_up(ui, a)));
        form::on_wheel(ui.canvas.hwnd(), call_with(&me, |e: &mut E, ui: &DiagramWindowUi, a: &phai_ui::events::MouseEventArgs| e.canvas_mouse_wheel(ui, a)));
        phai_ui::paint::on_paint(ui.canvas.hwnd(), call_with(&me, |e: &mut E, ui: &DiagramWindowUi, a: &phai_ui::paint::PaintEventArgs| e.canvas_paint(ui, a)));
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
