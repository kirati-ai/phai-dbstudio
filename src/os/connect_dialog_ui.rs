// Made by Phai Studio from connect_dialog.phf for Linux - do not change this file; change the form.
// The same ConnectDialogUi and ConnectDialogEvents as connect_dialog_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "Add Connection",
    "Recent",
    "Phai SQL file",
    "Server",
    "SSH",
    "File",
    "Browse...",
    "Encrypted",
    "Password",
    "Kind",
    "MySQL",
    "MariaDB",
    "Phai SQL",
    "Percona Server",
    "TiDB",
    "PostgreSQL",
    "CockroachDB",
    "YugabyteDB",
    "TimescaleDB",
    "SQL Server",
    "Firebird",
    "Redis / Valkey / Garnet",
    "MongoDB",
    "Host",
    "Port",
    "User",
    "Database",
    "Through the web (PHP tunnel)",
    "Address",
    "https://example.com/phai-tunnel.php",
    "Key",
    "Make the file...",
    "Through an SSH server",
    "SSH server",
    "user@host or user@host:22",
    "Key file",
    "id_ed25519",
    "Server key",
    "Server tab: the host as the SSH server sees it, often 127.0.0.1",
    "Test connection",
    "OK",
    "Cancel",
];

/// The window and every control in it, by the ids the form gives them.
pub struct ConnectDialogUi {
    pub hwnd: HWND,
    area: HWND,
    pub recent_label: phai_ui::ctl::Label,
    pub recent: phai_ui::ctl::ComboBox,
    pub kind_tabs: phai_ui::ctl::TabControl,
    pub file_label: phai_ui::ctl::Label,
    pub file: phai_ui::ctl::TextBox,
    pub browse: phai_ui::ctl::Button,
    pub encrypted: phai_ui::ctl::CheckBox,
    pub key_label: phai_ui::ctl::Label,
    pub key: phai_ui::ctl::TextBox,
    pub server_kind_label: phai_ui::ctl::Label,
    pub server_kind: phai_ui::ctl::ComboBox,
    pub host_label: phai_ui::ctl::Label,
    pub host: phai_ui::ctl::TextBox,
    pub port_label: phai_ui::ctl::Label,
    pub port: phai_ui::ctl::NumericUpDown,
    pub user_label: phai_ui::ctl::Label,
    pub user: phai_ui::ctl::TextBox,
    pub password_label: phai_ui::ctl::Label,
    pub password: phai_ui::ctl::TextBox,
    pub database_label: phai_ui::ctl::Label,
    pub database: phai_ui::ctl::TextBox,
    pub via_tunnel: phai_ui::ctl::CheckBox,
    pub tunnel_label: phai_ui::ctl::Label,
    pub tunnel: phai_ui::ctl::TextBox,
    pub tunnel_key_label: phai_ui::ctl::Label,
    pub tunnel_key: phai_ui::ctl::TextBox,
    pub make_tunnel: phai_ui::ctl::Button,
    pub via_ssh: phai_ui::ctl::CheckBox,
    pub ssh_label: phai_ui::ctl::Label,
    pub ssh: phai_ui::ctl::TextBox,
    pub ssh_password_label: phai_ui::ctl::Label,
    pub ssh_password: phai_ui::ctl::TextBox,
    pub ssh_key_label: phai_ui::ctl::Label,
    pub ssh_key_file: phai_ui::ctl::TextBox,
    pub ssh_browse: phai_ui::ctl::Button,
    pub ssh_host_key_label: phai_ui::ctl::Label,
    pub ssh_host_key: phai_ui::ctl::TextBox,
    pub ssh_hint: phai_ui::ctl::Label,
    pub result: phai_ui::ctl::Label,
    pub test: phai_ui::ctl::Button,
    pub ok: phai_ui::ctl::Button,
    pub cancel: phai_ui::ctl::Button,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait ConnectDialogEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &ConnectDialogUi) {}
    fn recent_changed(&mut self, ui: &ConnectDialogUi) {}
    fn kind_changed(&mut self, ui: &ConnectDialogUi) {}
    fn fields_changed(&mut self, ui: &ConnectDialogUi) {}
    fn browse_clicked(&mut self, ui: &ConnectDialogUi) {}
    fn encrypted_clicked(&mut self, ui: &ConnectDialogUi) {}
    fn server_kind_changed(&mut self, ui: &ConnectDialogUi) {}
    fn tunnel_clicked(&mut self, ui: &ConnectDialogUi) {}
    fn make_tunnel_clicked(&mut self, ui: &ConnectDialogUi) {}
    fn ssh_clicked(&mut self, ui: &ConnectDialogUi) {}
    fn ssh_changed(&mut self, ui: &ConnectDialogUi) {}
    fn ssh_browse_clicked(&mut self, ui: &ConnectDialogUi) {}
    fn test_clicked(&mut self, ui: &ConnectDialogUi) {}
    fn ok_clicked(&mut self, ui: &ConnectDialogUi) {}
}

struct Host<E> {
    ui: ConnectDialogUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: ConnectDialogEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &ConnectDialogUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: ConnectDialogEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &ConnectDialogUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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

impl ConnectDialogUi {
    /// Runs the window until it closes.
    pub fn run<E: ConnectDialogEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: ConnectDialogEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: ConnectDialogEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: ConnectDialogEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: ConnectDialogEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("Add Connection"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("Add Connection"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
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
    pub fn begin_invoke<E: ConnectDialogEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &ConnectDialogUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<ConnectDialogUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: ConnectDialogEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &ConnectDialogUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<ConnectDialogUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("Add Connection"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.recent_label.hwnd()), t("Recent"));
        form::set_tab_names(self.kind_tabs.hwnd(), &[t("Phai SQL file"), t("Server"), t("SSH")]);
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.file_label.hwnd()), t("File"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.browse.hwnd()), t("Browse..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.encrypted.hwnd()), t("Encrypted"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.key_label.hwnd()), t("Password"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.server_kind_label.hwnd()), t("Kind"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.host_label.hwnd()), t("Host"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.port_label.hwnd()), t("Port"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.user_label.hwnd()), t("User"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.password_label.hwnd()), t("Password"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.database_label.hwnd()), t("Database"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.via_tunnel.hwnd()), t("Through the web (PHP tunnel)"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.tunnel_label.hwnd()), t("Address"));
        form::set_placeholder(self.tunnel.hwnd(), t("https://example.com/phai-tunnel.php"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.tunnel_key_label.hwnd()), t("Key"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.make_tunnel.hwnd()), t("Make the file..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.via_ssh.hwnd()), t("Through an SSH server"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ssh_label.hwnd()), t("SSH server"));
        form::set_placeholder(self.ssh.hwnd(), t("user@host or user@host:22"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ssh_password_label.hwnd()), t("Password"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ssh_key_label.hwnd()), t("Key file"));
        form::set_placeholder(self.ssh_key_file.hwnd(), t("id_ed25519"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ssh_browse.hwnd()), t("Browse..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ssh_host_key_label.hwnd()), t("Server key"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ssh_hint.hwnd()), t("Server tab: the host as the SSH server sees it, often 127.0.0.1"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.test.hwnd()), t("Test connection"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ok.hwnd()), t("OK"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.cancel.hwnd()), t("Cancel"));
    }

    /// kind_tabs and its chosen page shown - or it and every page of it hidden.
    pub fn show_tabs_kind_tabs(&self, on: bool) {
        phai_ui::ctl::Control::set_visible(self.kind_tabs, on)
    }

    fn make<E: ConnectDialogEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: ConnectDialogEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("ConnectDialog", t("Add Connection"), (420, 420), main);
        form::stack_when_narrow(area);
        let recent_label = form::control(area, "label", "recent_label", "", t("Recent"), Place { x: 12, y: 14, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        let recent = form::control(area, "combo", "recent", "", "", Place { x: 98, y: 12, w: 310, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_items(recent, &[]);
        let kind_tabs = form::control(area, "tabs", "kind_tabs", "", "", Place { x: 12, y: 46, w: 396, h: 30, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_tabs(kind_tabs, area, &[t("Phai SQL file"), t("Server"), t("SSH")]);
        let file_label = form::control(area, "label", "file_label", "", t("File"), Place { x: 24, y: 92, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(file_label, "kind_tabs", 0);
        let file = form::control(area, "edit", "file", "", "", Place { x: 110, y: 90, w: 210, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(file, "kind_tabs", 0);
        let browse = form::control(area, "button", "browse", "", t("Browse..."), Place { x: 326, y: 89, w: 70, h: 25, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(browse, "kind_tabs", 0);
        let encrypted = form::control(area, "checkbox", "encrypted", "", t("Encrypted"), Place { x: 110, y: 122, w: 200, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(encrypted, "kind_tabs", 0);
        let key_label = form::control(area, "label", "key_label", "", t("Password"), Place { x: 24, y: 154, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(key_label, "kind_tabs", 0);
        let key = form::control(area, "edit", "key", "", "", Place { x: 110, y: 152, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_password(key);
        form::set_page(key, "kind_tabs", 0);
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(key), false);
        let server_kind_label = form::control(area, "label", "server_kind_label", "", t("Kind"), Place { x: 24, y: 92, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(server_kind_label, "kind_tabs", 1);
        let server_kind = form::control(area, "combo", "server_kind", "", "", Place { x: 110, y: 90, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_items(server_kind, &[t("MySQL"), t("MariaDB"), t("Phai SQL"), t("Percona Server"), t("TiDB"), t("PostgreSQL"), t("CockroachDB"), t("YugabyteDB"), t("TimescaleDB"), t("SQL Server"), t("Firebird"), t("Redis / Valkey / Garnet"), t("MongoDB")]);
        form::set_page(server_kind, "kind_tabs", 1);
        let host_label = form::control(area, "label", "host_label", "", t("Host"), Place { x: 24, y: 124, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(host_label, "kind_tabs", 1);
        let host = form::control(area, "edit", "host", "", "127.0.0.1", Place { x: 110, y: 122, w: 160, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(host, "kind_tabs", 1);
        let port_label = form::control(area, "label", "port_label", "", t("Port"), Place { x: 278, y: 124, w: 36, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(port_label, "kind_tabs", 1);
        let port = form::control(area, "number", "port", "", "", Place { x: 316, y: 122, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_range(port, 1, 65535);
        phai_ui::ctl::NumericUpDown(port).set_value(3306);
        form::set_page(port, "kind_tabs", 1);
        let user_label = form::control(area, "label", "user_label", "", t("User"), Place { x: 24, y: 156, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(user_label, "kind_tabs", 1);
        let user = form::control(area, "edit", "user", "", "", Place { x: 110, y: 154, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(user, "kind_tabs", 1);
        let password_label = form::control(area, "label", "password_label", "", t("Password"), Place { x: 24, y: 188, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(password_label, "kind_tabs", 1);
        let password = form::control(area, "edit", "password", "", "", Place { x: 110, y: 186, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_password(password);
        form::set_page(password, "kind_tabs", 1);
        let database_label = form::control(area, "label", "database_label", "", t("Database"), Place { x: 24, y: 220, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(database_label, "kind_tabs", 1);
        let database = form::control(area, "edit", "database", "", "", Place { x: 110, y: 218, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(database, "kind_tabs", 1);
        let via_tunnel = form::control(area, "checkbox", "via_tunnel", "", t("Through the web (PHP tunnel)"), Place { x: 110, y: 250, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(via_tunnel, "kind_tabs", 1);
        let tunnel_label = form::control(area, "label", "tunnel_label", "", t("Address"), Place { x: 24, y: 282, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(tunnel_label, "kind_tabs", 1);
        let tunnel = form::control(area, "edit", "tunnel", "", "", Place { x: 110, y: 280, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(tunnel, "kind_tabs", 1);
        form::set_placeholder(tunnel, t("https://example.com/phai-tunnel.php"));
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(tunnel), false);
        let tunnel_key_label = form::control(area, "label", "tunnel_key_label", "", t("Key"), Place { x: 24, y: 314, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(tunnel_key_label, "kind_tabs", 1);
        let tunnel_key = form::control(area, "edit", "tunnel_key", "", "", Place { x: 110, y: 312, w: 152, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(tunnel_key, "kind_tabs", 1);
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(tunnel_key), false);
        let make_tunnel = form::control(area, "button", "make_tunnel", "", t("Make the file..."), Place { x: 268, y: 311, w: 128, h: 25, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(make_tunnel, "kind_tabs", 1);
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(make_tunnel), false);
        let via_ssh = form::control(area, "checkbox", "via_ssh", "", t("Through an SSH server"), Place { x: 110, y: 90, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(via_ssh, "kind_tabs", 2);
        let ssh_label = form::control(area, "label", "ssh_label", "", t("SSH server"), Place { x: 24, y: 124, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh_label, "kind_tabs", 2);
        let ssh = form::control(area, "edit", "ssh", "", "", Place { x: 110, y: 122, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh, "kind_tabs", 2);
        form::set_placeholder(ssh, t("user@host or user@host:22"));
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(ssh), false);
        let ssh_password_label = form::control(area, "label", "ssh_password_label", "", t("Password"), Place { x: 24, y: 156, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh_password_label, "kind_tabs", 2);
        let ssh_password = form::control(area, "edit", "ssh_password", "", "", Place { x: 110, y: 154, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_password(ssh_password);
        form::set_page(ssh_password, "kind_tabs", 2);
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(ssh_password), false);
        let ssh_key_label = form::control(area, "label", "ssh_key_label", "", t("Key file"), Place { x: 24, y: 188, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh_key_label, "kind_tabs", 2);
        let ssh_key_file = form::control(area, "edit", "ssh_key_file", "", "", Place { x: 110, y: 186, w: 210, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh_key_file, "kind_tabs", 2);
        form::set_placeholder(ssh_key_file, t("id_ed25519"));
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(ssh_key_file), false);
        let ssh_browse = form::control(area, "button", "ssh_browse", "", t("Browse..."), Place { x: 326, y: 185, w: 70, h: 25, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh_browse, "kind_tabs", 2);
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(ssh_browse), false);
        let ssh_host_key_label = form::control(area, "label", "ssh_host_key_label", "", t("Server key"), Place { x: 24, y: 220, w: 80, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh_host_key_label, "kind_tabs", 2);
        let ssh_host_key = form::control(area, "edit", "ssh_host_key", "", "", Place { x: 110, y: 218, w: 286, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh_host_key, "kind_tabs", 2);
        phai_ui::ctl::TextBox(ssh_host_key).set_read_only(true);
        let ssh_hint = form::control(area, "label", "ssh_hint", "muted", t("Server tab: the host as the SSH server sees it, often 127.0.0.1"), Place { x: 24, y: 256, w: 372, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        form::set_page(ssh_hint, "kind_tabs", 2);
        let result = form::control(area, "label", "result", "muted", "", Place { x: 12, y: 350, w: 396, h: 23, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        let test = form::control(area, "button", "test", "", t("Test connection"), Place { x: 12, y: 382, w: 110, h: 25, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        let ok = form::control(area, "button", "ok", "primary", t("OK"), Place { x: 252, y: 382, w: 75, h: 25, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        phai_ui::ctl::Control::set_enabled(phai_ui::ctl::Label(ok), false);
        let cancel = form::control(area, "button", "cancel", "", t("Cancel"), Place { x: 333, y: 382, w: 75, h: 25, anchor: "", dock: "none", within: (420, 420), phone: "read" });
        let me: Me<E> = Rc::new(OnceCell::new());
        let ui = ConnectDialogUi {
            hwnd,
            area,
            recent_label: phai_ui::ctl::Label(recent_label),
            recent: phai_ui::ctl::ComboBox(recent),
            kind_tabs: phai_ui::ctl::TabControl(kind_tabs),
            file_label: phai_ui::ctl::Label(file_label),
            file: phai_ui::ctl::TextBox(file),
            browse: phai_ui::ctl::Button(browse),
            encrypted: phai_ui::ctl::CheckBox(encrypted),
            key_label: phai_ui::ctl::Label(key_label),
            key: phai_ui::ctl::TextBox(key),
            server_kind_label: phai_ui::ctl::Label(server_kind_label),
            server_kind: phai_ui::ctl::ComboBox(server_kind),
            host_label: phai_ui::ctl::Label(host_label),
            host: phai_ui::ctl::TextBox(host),
            port_label: phai_ui::ctl::Label(port_label),
            port: phai_ui::ctl::NumericUpDown(port),
            user_label: phai_ui::ctl::Label(user_label),
            user: phai_ui::ctl::TextBox(user),
            password_label: phai_ui::ctl::Label(password_label),
            password: phai_ui::ctl::TextBox(password),
            database_label: phai_ui::ctl::Label(database_label),
            database: phai_ui::ctl::TextBox(database),
            via_tunnel: phai_ui::ctl::CheckBox(via_tunnel),
            tunnel_label: phai_ui::ctl::Label(tunnel_label),
            tunnel: phai_ui::ctl::TextBox(tunnel),
            tunnel_key_label: phai_ui::ctl::Label(tunnel_key_label),
            tunnel_key: phai_ui::ctl::TextBox(tunnel_key),
            make_tunnel: phai_ui::ctl::Button(make_tunnel),
            via_ssh: phai_ui::ctl::CheckBox(via_ssh),
            ssh_label: phai_ui::ctl::Label(ssh_label),
            ssh: phai_ui::ctl::TextBox(ssh),
            ssh_password_label: phai_ui::ctl::Label(ssh_password_label),
            ssh_password: phai_ui::ctl::TextBox(ssh_password),
            ssh_key_label: phai_ui::ctl::Label(ssh_key_label),
            ssh_key_file: phai_ui::ctl::TextBox(ssh_key_file),
            ssh_browse: phai_ui::ctl::Button(ssh_browse),
            ssh_host_key_label: phai_ui::ctl::Label(ssh_host_key_label),
            ssh_host_key: phai_ui::ctl::TextBox(ssh_host_key),
            ssh_hint: phai_ui::ctl::Label(ssh_hint),
            result: phai_ui::ctl::Label(result),
            test: phai_ui::ctl::Button(test),
            ok: phai_ui::ctl::Button(ok),
            cancel: phai_ui::ctl::Button(cancel),
        };
        form::on(ui.recent.hwnd(), "change", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.recent_changed(ui)));
        form::on(ui.kind_tabs.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.kind_changed(ui)));
        form::on(ui.file.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.browse.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.browse_clicked(ui)));
        form::on(ui.encrypted.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.encrypted_clicked(ui)));
        form::on(ui.key.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.server_kind.hwnd(), "change", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.server_kind_changed(ui)));
        form::on(ui.host.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.port.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.user.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.password.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.database.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.via_tunnel.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.tunnel_clicked(ui)));
        form::on(ui.tunnel.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.tunnel_key.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.make_tunnel.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.make_tunnel_clicked(ui)));
        form::on(ui.via_ssh.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.ssh_clicked(ui)));
        form::on(ui.ssh.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.ssh_changed(ui)));
        form::on(ui.ssh_password.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.ssh_changed(ui)));
        form::on(ui.ssh_key_file.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.ssh_changed(ui)));
        form::on(ui.ssh_browse.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.ssh_browse_clicked(ui)));
        form::on(ui.ssh_host_key.hwnd(), "input", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.fields_changed(ui)));
        form::on(ui.test.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.test_clicked(ui)));
        form::on(ui.ok.hwnd(), "click", call(&me, |e: &mut E, ui: &ConnectDialogUi| e.ok_clicked(ui)));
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
