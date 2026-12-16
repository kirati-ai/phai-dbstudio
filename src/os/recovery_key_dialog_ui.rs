// Made by Phai Studio from recovery_key_dialog.phf for Linux - do not change this file; change the form.
// The same RecoveryKeyDialogUi and RecoveryKeyDialogEvents as recovery_key_dialog_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "Recovery Key",
    "The file's recovery key opens it when every password is lost. It is shown only now: print it, or keep it somewhere safe and away from the computer.",
    "Copy",
    "I have kept the recovery key somewhere safe",
    "OK",
];

/// The window and every control in it, by the ids the form gives them.
pub struct RecoveryKeyDialogUi {
    pub hwnd: HWND,
    area: HWND,
    pub intro: phai_ui::ctl::Label,
    pub key_text: phai_ui::ctl::TextBox,
    pub copy: phai_ui::ctl::Button,
    pub kept: phai_ui::ctl::CheckBox,
    pub ok: phai_ui::ctl::Button,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait RecoveryKeyDialogEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &RecoveryKeyDialogUi) {}
    fn copy_clicked(&mut self, ui: &RecoveryKeyDialogUi) {}
    fn kept_clicked(&mut self, ui: &RecoveryKeyDialogUi) {}
    fn ok_clicked(&mut self, ui: &RecoveryKeyDialogUi) {}
}

struct Host<E> {
    ui: RecoveryKeyDialogUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: RecoveryKeyDialogEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &RecoveryKeyDialogUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: RecoveryKeyDialogEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &RecoveryKeyDialogUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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

impl RecoveryKeyDialogUi {
    /// Runs the window until it closes.
    pub fn run<E: RecoveryKeyDialogEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: RecoveryKeyDialogEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: RecoveryKeyDialogEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: RecoveryKeyDialogEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: RecoveryKeyDialogEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("Recovery Key"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("Recovery Key"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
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
    pub fn begin_invoke<E: RecoveryKeyDialogEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &RecoveryKeyDialogUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<RecoveryKeyDialogUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: RecoveryKeyDialogEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &RecoveryKeyDialogUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<RecoveryKeyDialogUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("Recovery Key"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.intro.hwnd()), t("The file's recovery key opens it when every password is lost. It is shown only now: print it, or keep it somewhere safe and away from the computer."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.copy.hwnd()), t("Copy"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.kept.hwnd()), t("I have kept the recovery key somewhere safe"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ok.hwnd()), t("OK"));
    }

    fn make<E: RecoveryKeyDialogEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: RecoveryKeyDialogEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("RecoveryKeyDialog", t("Recovery Key"), (560, 230), main);
        form::stack_when_narrow(area);
        let intro = form::control(area, "label", "intro", "", t("The file's recovery key opens it when every password is lost. It is shown only now: print it, or keep it somewhere safe and away from the computer."), Place { x: 12, y: 12, w: 536, h: 44, anchor: "", dock: "none", within: (560, 230), phone: "read" });
        let key_text = form::control(area, "edit", "key_text", "", "", Place { x: 12, y: 64, w: 536, h: 25, anchor: "", dock: "none", within: (560, 230), phone: "read" });
        phai_ui::ctl::TextBox(key_text).set_read_only(true);
        let copy = form::control(area, "button", "copy", "", t("Copy"), Place { x: 12, y: 98, w: 75, h: 25, anchor: "", dock: "none", within: (560, 230), phone: "read" });
        let kept = form::control(area, "checkbox", "kept", "", t("I have kept the recovery key somewhere safe"), Place { x: 12, y: 146, w: 420, h: 23, anchor: "", dock: "none", within: (560, 230), phone: "read" });
        let ok = form::control(area, "button", "ok", "primary", t("OK"), Place { x: 473, y: 192, w: 75, h: 25, anchor: "", dock: "none", within: (560, 230), phone: "read" });
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(ok), false);
        let me: Me<E> = Rc::new(OnceCell::new());
        let ui = RecoveryKeyDialogUi {
            hwnd,
            area,
            intro: phai_ui::ctl::Label(intro),
            key_text: phai_ui::ctl::TextBox(key_text),
            copy: phai_ui::ctl::Button(copy),
            kept: phai_ui::ctl::CheckBox(kept),
            ok: phai_ui::ctl::Button(ok),
        };
        form::on(ui.copy.hwnd(), "click", call(&me, |e: &mut E, ui: &RecoveryKeyDialogUi| e.copy_clicked(ui)));
        form::on(ui.kept.hwnd(), "click", call(&me, |e: &mut E, ui: &RecoveryKeyDialogUi| e.kept_clicked(ui)));
        form::on(ui.ok.hwnd(), "click", call(&me, |e: &mut E, ui: &RecoveryKeyDialogUi| e.ok_clicked(ui)));
        let host = Rc::new(RefCell::new(Host { ui, events }));
        let _ = me.set(Rc::downgrade(&host));
        form::set_default_buttons(hwnd, Some(host.borrow().ui.ok.hwnd()), None);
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
