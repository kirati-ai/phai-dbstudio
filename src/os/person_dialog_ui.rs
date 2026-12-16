// Made by Phai Studio from person_dialog.phf for Linux - do not change this file; change the form.
// The same PersonDialogUi and PersonDialogEvents as person_dialog_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "Person",
    "Name",
    "Password",
    "Password again",
    "OK",
    "Cancel",
];

/// The window and every control in it, by the ids the form gives them.
pub struct PersonDialogUi {
    pub hwnd: HWND,
    area: HWND,
    pub intro: phai_ui::ctl::Label,
    pub person_label: phai_ui::ctl::Label,
    pub person: phai_ui::ctl::TextBox,
    pub password_label: phai_ui::ctl::Label,
    pub password: phai_ui::ctl::TextBox,
    pub again_label: phai_ui::ctl::Label,
    pub again: phai_ui::ctl::TextBox,
    pub problem: phai_ui::ctl::Label,
    pub ok: phai_ui::ctl::Button,
    pub cancel: phai_ui::ctl::Button,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait PersonDialogEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &PersonDialogUi) {}
    fn ok_clicked(&mut self, ui: &PersonDialogUi) {}
}

struct Host<E> {
    ui: PersonDialogUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: PersonDialogEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &PersonDialogUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: PersonDialogEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &PersonDialogUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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

impl PersonDialogUi {
    /// Runs the window until it closes.
    pub fn run<E: PersonDialogEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: PersonDialogEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: PersonDialogEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: PersonDialogEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: PersonDialogEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("Person"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("Person"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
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
    pub fn begin_invoke<E: PersonDialogEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &PersonDialogUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<PersonDialogUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: PersonDialogEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &PersonDialogUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<PersonDialogUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("Person"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.person_label.hwnd()), t("Name"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.password_label.hwnd()), t("Password"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.again_label.hwnd()), t("Password again"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ok.hwnd()), t("OK"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.cancel.hwnd()), t("Cancel"));
    }

    fn make<E: PersonDialogEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: PersonDialogEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("PersonDialog", t("Person"), (400, 210), main);
        form::stack_when_narrow(area);
        let intro = form::control(area, "label", "intro", "", "", Place { x: 12, y: 12, w: 376, h: 23, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        let person_label = form::control(area, "label", "person_label", "", t("Name"), Place { x: 12, y: 46, w: 110, h: 23, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        let person = form::control(area, "edit", "person", "", "", Place { x: 128, y: 44, w: 260, h: 23, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        let password_label = form::control(area, "label", "password_label", "", t("Password"), Place { x: 12, y: 76, w: 110, h: 23, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        let password = form::control(area, "edit", "password", "", "", Place { x: 128, y: 74, w: 260, h: 23, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        form::set_password(password);
        let again_label = form::control(area, "label", "again_label", "", t("Password again"), Place { x: 12, y: 106, w: 110, h: 23, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        let again = form::control(area, "edit", "again", "", "", Place { x: 128, y: 104, w: 260, h: 23, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        form::set_password(again);
        let problem = form::control(area, "label", "problem", "muted", "", Place { x: 12, y: 138, w: 376, h: 23, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        let ok = form::control(area, "button", "ok", "primary", t("OK"), Place { x: 232, y: 172, w: 75, h: 25, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        let cancel = form::control(area, "button", "cancel", "", t("Cancel"), Place { x: 313, y: 172, w: 75, h: 25, anchor: "", dock: "none", within: (400, 210), phone: "read" });
        let me: Me<E> = Rc::new(OnceCell::new());
        let ui = PersonDialogUi {
            hwnd,
            area,
            intro: phai_ui::ctl::Label(intro),
            person_label: phai_ui::ctl::Label(person_label),
            person: phai_ui::ctl::TextBox(person),
            password_label: phai_ui::ctl::Label(password_label),
            password: phai_ui::ctl::TextBox(password),
            again_label: phai_ui::ctl::Label(again_label),
            again: phai_ui::ctl::TextBox(again),
            problem: phai_ui::ctl::Label(problem),
            ok: phai_ui::ctl::Button(ok),
            cancel: phai_ui::ctl::Button(cancel),
        };
        form::on(ui.ok.hwnd(), "click", call(&me, |e: &mut E, ui: &PersonDialogUi| e.ok_clicked(ui)));
        let host = Rc::new(RefCell::new(Host { ui, events }));
        let _ = me.set(Rc::downgrade(&host));
        form::set_dialog_result(host.borrow().ui.cancel.hwnd(), form::DialogResult::Cancel);
        form::set_default_buttons(hwnd, Some(host.borrow().ui.ok.hwnd()), Some(host.borrow().ui.cancel.hwnd()));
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
