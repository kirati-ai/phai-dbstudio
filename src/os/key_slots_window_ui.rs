// Made by Phai Studio from key_slots_window.phf for Linux - do not change this file; change the form.
// The same KeySlotsWindowUi and KeySlotsWindowEvents as key_slots_window_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "Key Slots",
    "Name",
    "Kind",
    "Added",
    "Set Up Key Slots...",
    "Add Person...",
    "Add Me (Windows)",
    "Remove",
    "Re-key...",
    "After removing someone, re-key the file: a key they may have kept then opens nothing.",
    "Close",
];

/// The window and every control in it, by the ids the form gives them.
pub struct KeySlotsWindowUi {
    pub hwnd: HWND,
    area: HWND,
    pub file_label: phai_ui::ctl::Label,
    pub state: phai_ui::ctl::Label,
    pub slots: phai_ui::ctl::ListView,
    pub set_up: phai_ui::ctl::Button,
    pub add_person: phai_ui::ctl::Button,
    pub add_windows: phai_ui::ctl::Button,
    pub remove: phai_ui::ctl::Button,
    pub rekey: phai_ui::ctl::Button,
    pub note: phai_ui::ctl::Label,
    pub close: phai_ui::ctl::Button,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait KeySlotsWindowEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &KeySlotsWindowUi) {}
    fn slot_selected(&mut self, ui: &KeySlotsWindowUi) {}
    fn set_up_clicked(&mut self, ui: &KeySlotsWindowUi) {}
    fn add_person_clicked(&mut self, ui: &KeySlotsWindowUi) {}
    fn add_windows_clicked(&mut self, ui: &KeySlotsWindowUi) {}
    fn remove_clicked(&mut self, ui: &KeySlotsWindowUi) {}
    fn rekey_clicked(&mut self, ui: &KeySlotsWindowUi) {}
    fn close_clicked(&mut self, ui: &KeySlotsWindowUi) {}
}

struct Host<E> {
    ui: KeySlotsWindowUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: KeySlotsWindowEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &KeySlotsWindowUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: KeySlotsWindowEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &KeySlotsWindowUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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

impl KeySlotsWindowUi {
    /// Runs the window until it closes.
    pub fn run<E: KeySlotsWindowEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: KeySlotsWindowEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: KeySlotsWindowEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: KeySlotsWindowEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: KeySlotsWindowEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("Key Slots"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("Key Slots"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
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
    pub fn begin_invoke<E: KeySlotsWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &KeySlotsWindowUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<KeySlotsWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: KeySlotsWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &KeySlotsWindowUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<KeySlotsWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("Key Slots"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.set_up.hwnd()), t("Set Up Key Slots..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.add_person.hwnd()), t("Add Person..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.add_windows.hwnd()), t("Add Me (Windows)"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.remove.hwnd()), t("Remove"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.rekey.hwnd()), t("Re-key..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.note.hwnd()), t("After removing someone, re-key the file: a key they may have kept then opens nothing."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.close.hwnd()), t("Close"));
    }

    fn make<E: KeySlotsWindowEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: KeySlotsWindowEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("KeySlotsWindow", t("Key Slots"), (640, 420), main);
        form::stack_when_narrow(area);
        let file_label = form::control(area, "label", "file_label", "", "", Place { x: 12, y: 12, w: 616, h: 23, anchor: "left top right", dock: "none", within: (640, 420), phone: "read" });
        form::set_font(file_label, 0, true);
        let state = form::control(area, "label", "state", "muted", "", Place { x: 12, y: 36, w: 616, h: 23, anchor: "left top right", dock: "none", within: (640, 420), phone: "read" });
        let slots = form::control(area, "list", "slots", "", "", Place { x: 12, y: 66, w: 470, h: 300, anchor: "all", dock: "none", within: (640, 420), phone: "read" });
        form::set_columns(slots, &[(t("Name"), 190), (t("Kind"), 140), (t("Added"), 120)]);
        let set_up = form::control(area, "button", "set_up", "", t("Set Up Key Slots..."), Place { x: 494, y: 66, w: 134, h: 25, anchor: "top right", dock: "none", within: (640, 420), phone: "read" });
        let add_person = form::control(area, "button", "add_person", "", t("Add Person..."), Place { x: 494, y: 104, w: 134, h: 25, anchor: "top right", dock: "none", within: (640, 420), phone: "read" });
        let add_windows = form::control(area, "button", "add_windows", "", t("Add Me (Windows)"), Place { x: 494, y: 134, w: 134, h: 25, anchor: "top right", dock: "none", within: (640, 420), phone: "read" });
        let remove = form::control(area, "button", "remove", "", t("Remove"), Place { x: 494, y: 172, w: 134, h: 25, anchor: "top right", dock: "none", within: (640, 420), phone: "read" });
        let rekey = form::control(area, "button", "rekey", "", t("Re-key..."), Place { x: 494, y: 210, w: 134, h: 25, anchor: "top right", dock: "none", within: (640, 420), phone: "read" });
        let note = form::control(area, "label", "note", "muted", t("After removing someone, re-key the file: a key they may have kept then opens nothing."), Place { x: 12, y: 380, w: 500, h: 23, anchor: "left right bottom", dock: "none", within: (640, 420), phone: "read" });
        let close = form::control(area, "button", "close", "", t("Close"), Place { x: 553, y: 378, w: 75, h: 25, anchor: "right bottom", dock: "none", within: (640, 420), phone: "read" });
        let me: Me<E> = Rc::new(OnceCell::new());
        let ui = KeySlotsWindowUi {
            hwnd,
            area,
            file_label: phai_ui::ctl::Label(file_label),
            state: phai_ui::ctl::Label(state),
            slots: phai_ui::ctl::ListView(slots),
            set_up: phai_ui::ctl::Button(set_up),
            add_person: phai_ui::ctl::Button(add_person),
            add_windows: phai_ui::ctl::Button(add_windows),
            remove: phai_ui::ctl::Button(remove),
            rekey: phai_ui::ctl::Button(rekey),
            note: phai_ui::ctl::Label(note),
            close: phai_ui::ctl::Button(close),
        };
        form::on(ui.slots.hwnd(), "click", call(&me, |e: &mut E, ui: &KeySlotsWindowUi| e.slot_selected(ui)));
        form::on(ui.set_up.hwnd(), "click", call(&me, |e: &mut E, ui: &KeySlotsWindowUi| e.set_up_clicked(ui)));
        form::on(ui.add_person.hwnd(), "click", call(&me, |e: &mut E, ui: &KeySlotsWindowUi| e.add_person_clicked(ui)));
        form::on(ui.add_windows.hwnd(), "click", call(&me, |e: &mut E, ui: &KeySlotsWindowUi| e.add_windows_clicked(ui)));
        form::on(ui.remove.hwnd(), "click", call(&me, |e: &mut E, ui: &KeySlotsWindowUi| e.remove_clicked(ui)));
        form::on(ui.rekey.hwnd(), "click", call(&me, |e: &mut E, ui: &KeySlotsWindowUi| e.rekey_clicked(ui)));
        form::on(ui.close.hwnd(), "click", call(&me, |e: &mut E, ui: &KeySlotsWindowUi| e.close_clicked(ui)));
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
