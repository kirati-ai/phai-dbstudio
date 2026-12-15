// Made by Phai Studio from connect_dialog.phf - do not change this file; change the form.
// Everything here is written again on every save.

#![allow(dead_code, unused_imports, unused_variables, clippy::all)]

use phai_ui::controls;
use phai_ui::layout::{scale, unscale, Anchor, Dock, Item, Layout, Rect};
use phai_ui::text::t;
use phai_ui::theme;
use phai_ui::win::{self, wide};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{self, HFONT};
use windows::Win32::UI::WindowsAndMessaging as wm;

/// Every English sentence this window shows - for the project's Thai table and its test.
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

const ID_RECENT_CHANGED: i32 = 1000;
const ID_KIND_CHANGED: i32 = 1001;
const ID_FIELDS_CHANGED: i32 = 1002;
const ID_BROWSE_CLICKED: i32 = 1003;
const ID_ENCRYPTED_CLICKED: i32 = 1004;
const ID_SERVER_KIND_CHANGED: i32 = 1005;
const ID_TUNNEL_CLICKED: i32 = 1006;
const ID_MAKE_TUNNEL_CLICKED: i32 = 1007;
const ID_SSH_CLICKED: i32 = 1008;
const ID_SSH_CHANGED: i32 = 1009;
const ID_SSH_BROWSE_CLICKED: i32 = 1010;
const ID_TEST_CLICKED: i32 = 1011;
const ID_OK_CLICKED: i32 = 1012;
const ID_TOOLBAR: i32 = 1999;
const CONTROL_RECENT_LABEL: i32 = 2000;
const CONTROL_RECENT: i32 = 2001;
const CONTROL_KIND_TABS: i32 = 2002;
const CONTROL_FILE_LABEL: i32 = 2003;
const CONTROL_FILE: i32 = 2004;
const CONTROL_BROWSE: i32 = 2005;
const CONTROL_ENCRYPTED: i32 = 2006;
const CONTROL_KEY_LABEL: i32 = 2007;
const CONTROL_KEY: i32 = 2008;
const CONTROL_SERVER_KIND_LABEL: i32 = 2009;
const CONTROL_SERVER_KIND: i32 = 2010;
const CONTROL_HOST_LABEL: i32 = 2011;
const CONTROL_HOST: i32 = 2012;
const CONTROL_PORT_LABEL: i32 = 2013;
const CONTROL_PORT: i32 = 2014;
const CONTROL_USER_LABEL: i32 = 2015;
const CONTROL_USER: i32 = 2016;
const CONTROL_PASSWORD_LABEL: i32 = 2017;
const CONTROL_PASSWORD: i32 = 2018;
const CONTROL_DATABASE_LABEL: i32 = 2019;
const CONTROL_DATABASE: i32 = 2020;
const CONTROL_VIA_TUNNEL: i32 = 2021;
const CONTROL_TUNNEL_LABEL: i32 = 2022;
const CONTROL_TUNNEL: i32 = 2023;
const CONTROL_TUNNEL_KEY_LABEL: i32 = 2024;
const CONTROL_TUNNEL_KEY: i32 = 2025;
const CONTROL_MAKE_TUNNEL: i32 = 2026;
const CONTROL_VIA_SSH: i32 = 2027;
const CONTROL_SSH_LABEL: i32 = 2028;
const CONTROL_SSH: i32 = 2029;
const CONTROL_SSH_PASSWORD_LABEL: i32 = 2030;
const CONTROL_SSH_PASSWORD: i32 = 2031;
const CONTROL_SSH_KEY_LABEL: i32 = 2032;
const CONTROL_SSH_KEY_FILE: i32 = 2033;
const CONTROL_SSH_BROWSE: i32 = 2034;
const CONTROL_SSH_HOST_KEY_LABEL: i32 = 2035;
const CONTROL_SSH_HOST_KEY: i32 = 2036;
const CONTROL_SSH_HINT: i32 = 2037;
const CONTROL_RESULT: i32 = 2038;
const CONTROL_TEST: i32 = 2039;
const CONTROL_OK: i32 = 2040;
const CONTROL_CANCEL: i32 = 2041;

/// The window and every control in it, by the ids the form gives them.
pub struct ConnectDialogUi {
    pub hwnd: HWND,
    pub font: HFONT,
    /// The Label `recent_label` on this window: `ui.recent_label.` lists what it can do.
    /// ไทย: Label ชื่อ recent_label บนหน้าต่างนี้ - พิมพ์ ui.recent_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub recent_label: phai_ui::ctl::Label,
    /// The ComboBox `recent` on this window: `ui.recent.` lists what it can do.
    /// ไทย: ComboBox ชื่อ recent บนหน้าต่างนี้ - พิมพ์ ui.recent. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub recent: phai_ui::ctl::ComboBox,
    /// The TabControl `kind_tabs` on this window: `ui.kind_tabs.` lists what it can do.
    /// ไทย: TabControl ชื่อ kind_tabs บนหน้าต่างนี้ - พิมพ์ ui.kind_tabs. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub kind_tabs: phai_ui::ctl::TabControl,
    /// The Label `file_label` on this window: `ui.file_label.` lists what it can do.
    /// ไทย: Label ชื่อ file_label บนหน้าต่างนี้ - พิมพ์ ui.file_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub file_label: phai_ui::ctl::Label,
    /// The TextBox `file` on this window: `ui.file.` lists what it can do.
    /// ไทย: TextBox ชื่อ file บนหน้าต่างนี้ - พิมพ์ ui.file. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub file: phai_ui::ctl::TextBox,
    /// The Button `browse` on this window: `ui.browse.` lists what it can do.
    /// ไทย: Button ชื่อ browse บนหน้าต่างนี้ - พิมพ์ ui.browse. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub browse: phai_ui::ctl::Button,
    /// The CheckBox `encrypted` on this window: `ui.encrypted.` lists what it can do.
    /// ไทย: CheckBox ชื่อ encrypted บนหน้าต่างนี้ - พิมพ์ ui.encrypted. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub encrypted: phai_ui::ctl::CheckBox,
    /// The Label `key_label` on this window: `ui.key_label.` lists what it can do.
    /// ไทย: Label ชื่อ key_label บนหน้าต่างนี้ - พิมพ์ ui.key_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub key_label: phai_ui::ctl::Label,
    /// The TextBox `key` on this window: `ui.key.` lists what it can do.
    /// ไทย: TextBox ชื่อ key บนหน้าต่างนี้ - พิมพ์ ui.key. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub key: phai_ui::ctl::TextBox,
    /// The Label `server_kind_label` on this window: `ui.server_kind_label.` lists what it can do.
    /// ไทย: Label ชื่อ server_kind_label บนหน้าต่างนี้ - พิมพ์ ui.server_kind_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub server_kind_label: phai_ui::ctl::Label,
    /// The ComboBox `server_kind` on this window: `ui.server_kind.` lists what it can do.
    /// ไทย: ComboBox ชื่อ server_kind บนหน้าต่างนี้ - พิมพ์ ui.server_kind. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub server_kind: phai_ui::ctl::ComboBox,
    /// The Label `host_label` on this window: `ui.host_label.` lists what it can do.
    /// ไทย: Label ชื่อ host_label บนหน้าต่างนี้ - พิมพ์ ui.host_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub host_label: phai_ui::ctl::Label,
    /// The TextBox `host` on this window: `ui.host.` lists what it can do.
    /// ไทย: TextBox ชื่อ host บนหน้าต่างนี้ - พิมพ์ ui.host. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub host: phai_ui::ctl::TextBox,
    /// The Label `port_label` on this window: `ui.port_label.` lists what it can do.
    /// ไทย: Label ชื่อ port_label บนหน้าต่างนี้ - พิมพ์ ui.port_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub port_label: phai_ui::ctl::Label,
    /// The NumericUpDown `port` on this window: `ui.port.` lists what it can do.
    /// ไทย: NumericUpDown ชื่อ port บนหน้าต่างนี้ - พิมพ์ ui.port. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub port: phai_ui::ctl::NumericUpDown,
    /// The Label `user_label` on this window: `ui.user_label.` lists what it can do.
    /// ไทย: Label ชื่อ user_label บนหน้าต่างนี้ - พิมพ์ ui.user_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub user_label: phai_ui::ctl::Label,
    /// The TextBox `user` on this window: `ui.user.` lists what it can do.
    /// ไทย: TextBox ชื่อ user บนหน้าต่างนี้ - พิมพ์ ui.user. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub user: phai_ui::ctl::TextBox,
    /// The Label `password_label` on this window: `ui.password_label.` lists what it can do.
    /// ไทย: Label ชื่อ password_label บนหน้าต่างนี้ - พิมพ์ ui.password_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub password_label: phai_ui::ctl::Label,
    /// The TextBox `password` on this window: `ui.password.` lists what it can do.
    /// ไทย: TextBox ชื่อ password บนหน้าต่างนี้ - พิมพ์ ui.password. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub password: phai_ui::ctl::TextBox,
    /// The Label `database_label` on this window: `ui.database_label.` lists what it can do.
    /// ไทย: Label ชื่อ database_label บนหน้าต่างนี้ - พิมพ์ ui.database_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub database_label: phai_ui::ctl::Label,
    /// The TextBox `database` on this window: `ui.database.` lists what it can do.
    /// ไทย: TextBox ชื่อ database บนหน้าต่างนี้ - พิมพ์ ui.database. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub database: phai_ui::ctl::TextBox,
    /// The CheckBox `via_tunnel` on this window: `ui.via_tunnel.` lists what it can do.
    /// ไทย: CheckBox ชื่อ via_tunnel บนหน้าต่างนี้ - พิมพ์ ui.via_tunnel. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub via_tunnel: phai_ui::ctl::CheckBox,
    /// The Label `tunnel_label` on this window: `ui.tunnel_label.` lists what it can do.
    /// ไทย: Label ชื่อ tunnel_label บนหน้าต่างนี้ - พิมพ์ ui.tunnel_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub tunnel_label: phai_ui::ctl::Label,
    /// The TextBox `tunnel` on this window: `ui.tunnel.` lists what it can do.
    /// ไทย: TextBox ชื่อ tunnel บนหน้าต่างนี้ - พิมพ์ ui.tunnel. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub tunnel: phai_ui::ctl::TextBox,
    /// The Label `tunnel_key_label` on this window: `ui.tunnel_key_label.` lists what it can do.
    /// ไทย: Label ชื่อ tunnel_key_label บนหน้าต่างนี้ - พิมพ์ ui.tunnel_key_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub tunnel_key_label: phai_ui::ctl::Label,
    /// The TextBox `tunnel_key` on this window: `ui.tunnel_key.` lists what it can do.
    /// ไทย: TextBox ชื่อ tunnel_key บนหน้าต่างนี้ - พิมพ์ ui.tunnel_key. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub tunnel_key: phai_ui::ctl::TextBox,
    /// The Button `make_tunnel` on this window: `ui.make_tunnel.` lists what it can do.
    /// ไทย: Button ชื่อ make_tunnel บนหน้าต่างนี้ - พิมพ์ ui.make_tunnel. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub make_tunnel: phai_ui::ctl::Button,
    /// The CheckBox `via_ssh` on this window: `ui.via_ssh.` lists what it can do.
    /// ไทย: CheckBox ชื่อ via_ssh บนหน้าต่างนี้ - พิมพ์ ui.via_ssh. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub via_ssh: phai_ui::ctl::CheckBox,
    /// The Label `ssh_label` on this window: `ui.ssh_label.` lists what it can do.
    /// ไทย: Label ชื่อ ssh_label บนหน้าต่างนี้ - พิมพ์ ui.ssh_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_label: phai_ui::ctl::Label,
    /// The TextBox `ssh` on this window: `ui.ssh.` lists what it can do.
    /// ไทย: TextBox ชื่อ ssh บนหน้าต่างนี้ - พิมพ์ ui.ssh. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh: phai_ui::ctl::TextBox,
    /// The Label `ssh_password_label` on this window: `ui.ssh_password_label.` lists what it can do.
    /// ไทย: Label ชื่อ ssh_password_label บนหน้าต่างนี้ - พิมพ์ ui.ssh_password_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_password_label: phai_ui::ctl::Label,
    /// The TextBox `ssh_password` on this window: `ui.ssh_password.` lists what it can do.
    /// ไทย: TextBox ชื่อ ssh_password บนหน้าต่างนี้ - พิมพ์ ui.ssh_password. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_password: phai_ui::ctl::TextBox,
    /// The Label `ssh_key_label` on this window: `ui.ssh_key_label.` lists what it can do.
    /// ไทย: Label ชื่อ ssh_key_label บนหน้าต่างนี้ - พิมพ์ ui.ssh_key_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_key_label: phai_ui::ctl::Label,
    /// The TextBox `ssh_key_file` on this window: `ui.ssh_key_file.` lists what it can do.
    /// ไทย: TextBox ชื่อ ssh_key_file บนหน้าต่างนี้ - พิมพ์ ui.ssh_key_file. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_key_file: phai_ui::ctl::TextBox,
    /// The Button `ssh_browse` on this window: `ui.ssh_browse.` lists what it can do.
    /// ไทย: Button ชื่อ ssh_browse บนหน้าต่างนี้ - พิมพ์ ui.ssh_browse. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_browse: phai_ui::ctl::Button,
    /// The Label `ssh_host_key_label` on this window: `ui.ssh_host_key_label.` lists what it can do.
    /// ไทย: Label ชื่อ ssh_host_key_label บนหน้าต่างนี้ - พิมพ์ ui.ssh_host_key_label. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_host_key_label: phai_ui::ctl::Label,
    /// The TextBox `ssh_host_key` on this window: `ui.ssh_host_key.` lists what it can do.
    /// ไทย: TextBox ชื่อ ssh_host_key บนหน้าต่างนี้ - พิมพ์ ui.ssh_host_key. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_host_key: phai_ui::ctl::TextBox,
    /// The Label `ssh_hint` on this window: `ui.ssh_hint.` lists what it can do.
    /// ไทย: Label ชื่อ ssh_hint บนหน้าต่างนี้ - พิมพ์ ui.ssh_hint. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ssh_hint: phai_ui::ctl::Label,
    /// The Label `result` on this window: `ui.result.` lists what it can do.
    /// ไทย: Label ชื่อ result บนหน้าต่างนี้ - พิมพ์ ui.result. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub result: phai_ui::ctl::Label,
    /// The Button `test` on this window: `ui.test.` lists what it can do.
    /// ไทย: Button ชื่อ test บนหน้าต่างนี้ - พิมพ์ ui.test. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub test: phai_ui::ctl::Button,
    /// The Button `ok` on this window: `ui.ok.` lists what it can do.
    /// ไทย: Button ชื่อ ok บนหน้าต่างนี้ - พิมพ์ ui.ok. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub ok: phai_ui::ctl::Button,
    /// The Button `cancel` on this window: `ui.cancel.` lists what it can do.
    /// ไทย: Button ชื่อ cancel บนหน้าต่างนี้ - พิมพ์ ui.cancel. แล้วเลือกได้ว่ามันทำอะไรได้บ้าง
    pub cancel: phai_ui::ctl::Button,
    layout: Layout,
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
    /// The program's main window: the program ends with it.
    main: bool,
}

impl ConnectDialogUi {
    /// Makes the window and runs it until it is closed.
    pub fn run<E: ConnectDialogEvents + 'static>(events: E) {
        let hwnd = Self::create(events);
        win::run_loop(Some(hwnd));
    }

    /// Makes the window and shows it; the caller runs the message loop.
    pub fn create<E: ConnectDialogEvents + 'static>(events: E) -> HWND {
        Self::make(None, events)
    }

    /// Opens this window inside `parent`, an MDI container (`is_mdi_container`), as WinForms'
    /// `MdiParent` and `Show()`; it closes with it.
    pub fn show_mdi_child<E: ConnectDialogEvents + 'static>(parent: HWND, events: E) -> HWND {
        phai_ui::mdi::set_next_parent(parent);
        Self::make(Some(parent), events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once,
    /// as `Show()` in WinForms. Closing it leaves the program running.
    pub fn show<E: ConnectDialogEvents + 'static>(owner: HWND, events: E) -> HWND {
        Self::make(Some(owner), events)
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input
    /// meanwhile - as `ShowDialog()` in WinForms. What it answers: the DialogResult of the
    /// button that closed it, or `Cancel`.
    pub fn show_dialog<E: ConnectDialogEvents + 'static>(owner: HWND, events: E) -> phai_ui::form::DialogResult {
        let hwnd = Self::make(Some(owner), events);
        win::modal_loop(hwnd, owner);
        phai_ui::form::take_result(hwnd)
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what
    /// was typed in it, as a WinForms form's fields after `ShowDialog()`:
    /// `if let (DialogResult::Ok, Some(f)) = Ui::show_dialog_for(owner, f) { f.answer }`.
    pub fn show_dialog_for<E: ConnectDialogEvents + 'static>(owner: HWND, events: E) -> (phai_ui::form::DialogResult, Option<E>) {
        let hwnd = Self::make(Some(owner), events);
        phai_ui::form::want_back(hwnd);
        win::modal_loop(hwnd, owner);
        (phai_ui::form::take_result(hwnd), phai_ui::form::take_kept::<E>(hwnd))
    }

    fn make<E: ConnectDialogEvents + 'static>(owner: Option<HWND>, events: E) -> HWND {
        win::init();
        if let Ok(sheet) = theme::Theme::parse(include_str!("../theme.css")) {
            theme::set_from_form(sheet);
        }
        let class = win::register("Phai.ConnectDialog", Some(proc_::<E>), None);
        let title = wide(t("Add Connection"));
        let (style, ex) = phai_ui::form::frame("fixed_dialog", false, false, true, false);
        let main = owner.is_none();
        let over = owner;
        unsafe {
            // Inside an MDI container when show_mdi_child asked; a window of its own otherwise.
            let mdi_frame = phai_ui::mdi::take_next();
            let hwnd = match mdi_frame {
                Some(frame) => phai_ui::mdi::create_child(frame, &class, &title, style),
                None => wm::CreateWindowExW(ex, PCWSTR(class.as_ptr()), PCWSTR(title.as_ptr()), style, wm::CW_USEDEFAULT, wm::CW_USEDEFAULT, 100, 100, owner, None, Some(win::instance()), None).unwrap_or_default(),
            };
            let ui = Self::build(hwnd);
            let mut host = Box::new(Host { ui, events, main });
            host.events.loaded(&host.ui);
            let shown = win::visible_flag(host.ui.kind_tabs.hwnd());
            host.ui.show_page(if shown { host.ui.kind_tabs.selected_index() } else { usize::MAX });
            win::set_state(hwnd, host);
            win::theme_frame(hwnd);
            phai_ui::form::set_icon(hwnd, include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/phai-dbstudio.ico")));
            let style = wm::GetWindowLongW(hwnd, wm::GWL_STYLE) as u32;
            let ex = wm::GetWindowLongW(hwnd, wm::GWL_EXSTYLE) as u32;
            let mut r = RECT { left: 0, top: 0, right: win::px(hwnd, 420), bottom: win::px(hwnd, 420) };
            let _ = windows::Win32::UI::HiDpi::AdjustWindowRectExForDpi(&mut r, wm::WINDOW_STYLE(style), false, wm::WINDOW_EX_STYLE(ex), win::dpi(hwnd) as u32);
            let _ = wm::SetWindowPos(hwnd, None, 0, 0, r.right - r.left, r.bottom - r.top, wm::SWP_NOMOVE | wm::SWP_NOZORDER | wm::SWP_NOACTIVATE);
            if mdi_frame.is_some() {
                // Windows places a child form inside its container.
            } else if let Some(o) = over {
                win::center_on(hwnd, o);
            } else {
                win::center_on_screen(hwnd);
            }
            if mdi_frame.is_some() {
                win::show(hwnd, true);
            } else {
                win::show_top(hwnd);
            }
            // A debug build follows the theme file as it is saved.
            #[cfg(debug_assertions)]
            win::watch_theme(hwnd, std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/theme.css")));
            // F12 in a debug build: the Live Inspector, which saves into the form.
            #[cfg(debug_assertions)]
            phai_ui::inspect::attach(hwnd, std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/connect_dialog.phf")));
            hwnd
        }
    }

    fn build(hwnd: HWND) -> ConnectDialogUi {
        let font = win::font(hwnd, 0, false);
        let dpi = win::dpi(hwnd);
        #[allow(unused_mut)]
        let mut layout = Layout::new((420, 420));
        let recent_label = win::label(hwnd, t("Recent"), CONTROL_RECENT_LABEL, font);
        win::set_css(recent_label, "", "recent_label");
        layout.add(recent_label, Item { bounds: Rect::new(12, 14, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let recent = win::combo_with(hwnd, CONTROL_RECENT, font, &[], false);
        win::set_css(recent, "", "recent");
        layout.add(recent, Item { bounds: Rect::new(98, 12, 310, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let kind_tabs = controls::tabs(hwnd, CONTROL_KIND_TABS, font, &[t("Phai SQL file"), t("Server"), t("SSH")]);
        win::set_css(kind_tabs, "", "kind_tabs");
        layout.add(kind_tabs, Item { bounds: Rect::new(12, 46, 396, 30), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let file_label = win::label(hwnd, t("File"), CONTROL_FILE_LABEL, font);
        win::set_css(file_label, "", "file_label");
        layout.add(file_label, Item { bounds: Rect::new(24, 92, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let file = win::edit(hwnd, "", CONTROL_FILE, font, false);
        win::set_css(file, "", "file");
        layout.add(file, Item { bounds: Rect::new(110, 90, 210, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let browse = win::button(hwnd, t("Browse..."), CONTROL_BROWSE, font, false);
        win::set_css(browse, "", "browse");
        layout.add(browse, Item { bounds: Rect::new(326, 89, 70, 25), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let encrypted = win::checkbox(hwnd, t("Encrypted"), CONTROL_ENCRYPTED, font, false);
        win::set_css(encrypted, "", "encrypted");
        layout.add(encrypted, Item { bounds: Rect::new(110, 122, 200, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let key_label = win::label(hwnd, t("Password"), CONTROL_KEY_LABEL, font);
        win::set_css(key_label, "", "key_label");
        layout.add(key_label, Item { bounds: Rect::new(24, 154, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let key = win::edit(hwnd, "", CONTROL_KEY, font, true);
        win::set_css(key, "", "key");
        win::enable(key, false);
        layout.add(key, Item { bounds: Rect::new(110, 152, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let server_kind_label = win::label(hwnd, t("Kind"), CONTROL_SERVER_KIND_LABEL, font);
        win::set_css(server_kind_label, "", "server_kind_label");
        win::show_on_page(server_kind_label, false);
        layout.add(server_kind_label, Item { bounds: Rect::new(24, 92, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let server_kind = win::combo_with(hwnd, CONTROL_SERVER_KIND, font, &[t("MySQL"), t("MariaDB"), t("Phai SQL"), t("Percona Server"), t("TiDB"), t("PostgreSQL"), t("CockroachDB"), t("YugabyteDB"), t("TimescaleDB"), t("SQL Server"), t("Firebird"), t("Redis / Valkey / Garnet"), t("MongoDB")], false);
        win::set_css(server_kind, "", "server_kind");
        win::show_on_page(server_kind, false);
        layout.add(server_kind, Item { bounds: Rect::new(110, 90, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let host_label = win::label(hwnd, t("Host"), CONTROL_HOST_LABEL, font);
        win::set_css(host_label, "", "host_label");
        win::show_on_page(host_label, false);
        layout.add(host_label, Item { bounds: Rect::new(24, 124, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let host = win::edit(hwnd, "127.0.0.1", CONTROL_HOST, font, false);
        win::set_css(host, "", "host");
        win::show_on_page(host, false);
        layout.add(host, Item { bounds: Rect::new(110, 122, 160, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let port_label = win::label(hwnd, t("Port"), CONTROL_PORT_LABEL, font);
        win::set_css(port_label, "", "port_label");
        win::show_on_page(port_label, false);
        layout.add(port_label, Item { bounds: Rect::new(278, 124, 36, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let port = win::number(hwnd, CONTROL_PORT, font, 1, 65535, 3306);
        win::set_css(port, "", "port");
        win::show_on_page(port, false);
        layout.add(port, Item { bounds: Rect::new(316, 122, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let user_label = win::label(hwnd, t("User"), CONTROL_USER_LABEL, font);
        win::set_css(user_label, "", "user_label");
        win::show_on_page(user_label, false);
        layout.add(user_label, Item { bounds: Rect::new(24, 156, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let user = win::edit(hwnd, "", CONTROL_USER, font, false);
        win::set_css(user, "", "user");
        win::show_on_page(user, false);
        layout.add(user, Item { bounds: Rect::new(110, 154, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let password_label = win::label(hwnd, t("Password"), CONTROL_PASSWORD_LABEL, font);
        win::set_css(password_label, "", "password_label");
        win::show_on_page(password_label, false);
        layout.add(password_label, Item { bounds: Rect::new(24, 188, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let password = win::edit(hwnd, "", CONTROL_PASSWORD, font, true);
        win::set_css(password, "", "password");
        win::show_on_page(password, false);
        layout.add(password, Item { bounds: Rect::new(110, 186, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let database_label = win::label(hwnd, t("Database"), CONTROL_DATABASE_LABEL, font);
        win::set_css(database_label, "", "database_label");
        win::show_on_page(database_label, false);
        layout.add(database_label, Item { bounds: Rect::new(24, 220, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let database = win::edit(hwnd, "", CONTROL_DATABASE, font, false);
        win::set_css(database, "", "database");
        win::show_on_page(database, false);
        layout.add(database, Item { bounds: Rect::new(110, 218, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let via_tunnel = win::checkbox(hwnd, t("Through the web (PHP tunnel)"), CONTROL_VIA_TUNNEL, font, false);
        win::set_css(via_tunnel, "", "via_tunnel");
        win::show_on_page(via_tunnel, false);
        layout.add(via_tunnel, Item { bounds: Rect::new(110, 250, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let tunnel_label = win::label(hwnd, t("Address"), CONTROL_TUNNEL_LABEL, font);
        win::set_css(tunnel_label, "", "tunnel_label");
        win::show_on_page(tunnel_label, false);
        layout.add(tunnel_label, Item { bounds: Rect::new(24, 282, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let tunnel = win::edit(hwnd, "", CONTROL_TUNNEL, font, false);
        win::set_css(tunnel, "", "tunnel");
        phai_ui::props::placeholder(tunnel, t("https://example.com/phai-tunnel.php"));
        win::enable(tunnel, false);
        win::show_on_page(tunnel, false);
        layout.add(tunnel, Item { bounds: Rect::new(110, 280, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let tunnel_key_label = win::label(hwnd, t("Key"), CONTROL_TUNNEL_KEY_LABEL, font);
        win::set_css(tunnel_key_label, "", "tunnel_key_label");
        win::show_on_page(tunnel_key_label, false);
        layout.add(tunnel_key_label, Item { bounds: Rect::new(24, 314, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let tunnel_key = win::edit(hwnd, "", CONTROL_TUNNEL_KEY, font, false);
        win::set_css(tunnel_key, "", "tunnel_key");
        win::enable(tunnel_key, false);
        win::show_on_page(tunnel_key, false);
        layout.add(tunnel_key, Item { bounds: Rect::new(110, 312, 152, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let make_tunnel = win::button(hwnd, t("Make the file..."), CONTROL_MAKE_TUNNEL, font, false);
        win::set_css(make_tunnel, "", "make_tunnel");
        win::enable(make_tunnel, false);
        win::show_on_page(make_tunnel, false);
        layout.add(make_tunnel, Item { bounds: Rect::new(268, 311, 128, 25), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let via_ssh = win::checkbox(hwnd, t("Through an SSH server"), CONTROL_VIA_SSH, font, false);
        win::set_css(via_ssh, "", "via_ssh");
        win::show_on_page(via_ssh, false);
        layout.add(via_ssh, Item { bounds: Rect::new(110, 90, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_label = win::label(hwnd, t("SSH server"), CONTROL_SSH_LABEL, font);
        win::set_css(ssh_label, "", "ssh_label");
        win::show_on_page(ssh_label, false);
        layout.add(ssh_label, Item { bounds: Rect::new(24, 124, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh = win::edit(hwnd, "", CONTROL_SSH, font, false);
        win::set_css(ssh, "", "ssh");
        phai_ui::props::placeholder(ssh, t("user@host or user@host:22"));
        win::enable(ssh, false);
        win::show_on_page(ssh, false);
        layout.add(ssh, Item { bounds: Rect::new(110, 122, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_password_label = win::label(hwnd, t("Password"), CONTROL_SSH_PASSWORD_LABEL, font);
        win::set_css(ssh_password_label, "", "ssh_password_label");
        win::show_on_page(ssh_password_label, false);
        layout.add(ssh_password_label, Item { bounds: Rect::new(24, 156, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_password = win::edit(hwnd, "", CONTROL_SSH_PASSWORD, font, true);
        win::set_css(ssh_password, "", "ssh_password");
        win::enable(ssh_password, false);
        win::show_on_page(ssh_password, false);
        layout.add(ssh_password, Item { bounds: Rect::new(110, 154, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_key_label = win::label(hwnd, t("Key file"), CONTROL_SSH_KEY_LABEL, font);
        win::set_css(ssh_key_label, "", "ssh_key_label");
        win::show_on_page(ssh_key_label, false);
        layout.add(ssh_key_label, Item { bounds: Rect::new(24, 188, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_key_file = win::edit(hwnd, "", CONTROL_SSH_KEY_FILE, font, false);
        win::set_css(ssh_key_file, "", "ssh_key_file");
        phai_ui::props::placeholder(ssh_key_file, t("id_ed25519"));
        win::enable(ssh_key_file, false);
        win::show_on_page(ssh_key_file, false);
        layout.add(ssh_key_file, Item { bounds: Rect::new(110, 186, 210, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_browse = win::button(hwnd, t("Browse..."), CONTROL_SSH_BROWSE, font, false);
        win::set_css(ssh_browse, "", "ssh_browse");
        win::enable(ssh_browse, false);
        win::show_on_page(ssh_browse, false);
        layout.add(ssh_browse, Item { bounds: Rect::new(326, 185, 70, 25), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_host_key_label = win::label(hwnd, t("Server key"), CONTROL_SSH_HOST_KEY_LABEL, font);
        win::set_css(ssh_host_key_label, "", "ssh_host_key_label");
        win::show_on_page(ssh_host_key_label, false);
        layout.add(ssh_host_key_label, Item { bounds: Rect::new(24, 220, 80, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_host_key = win::edit(hwnd, "", CONTROL_SSH_HOST_KEY, font, false);
        win::set_css(ssh_host_key, "", "ssh_host_key");
        phai_ui::props::read_only(ssh_host_key, true);
        win::show_on_page(ssh_host_key, false);
        layout.add(ssh_host_key, Item { bounds: Rect::new(110, 218, 286, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ssh_hint = win::label(hwnd, t("Server tab: the host as the SSH server sees it, often 127.0.0.1"), CONTROL_SSH_HINT, font);
        win::set_css(ssh_hint, "muted", "ssh_hint");
        win::show_on_page(ssh_hint, false);
        layout.add(ssh_hint, Item { bounds: Rect::new(24, 256, 372, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let result = win::label(hwnd, t(""), CONTROL_RESULT, font);
        win::set_css(result, "muted", "result");
        layout.add(result, Item { bounds: Rect::new(12, 350, 396, 23), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let test = win::button(hwnd, t("Test connection"), CONTROL_TEST, font, false);
        win::set_css(test, "", "test");
        layout.add(test, Item { bounds: Rect::new(12, 382, 110, 25), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let ok = win::button(hwnd, t("OK"), CONTROL_OK, font, false);
        win::set_css(ok, "primary", "ok");
        win::enable(ok, false);
        layout.add(ok, Item { bounds: Rect::new(252, 382, 75, 25), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        let cancel = win::button(hwnd, t("Cancel"), CONTROL_CANCEL, font, false);
        win::set_css(cancel, "", "cancel");
        layout.add(cancel, Item { bounds: Rect::new(333, 382, 75, 25), dock: Dock::None, anchor: Anchor { left: true, top: true, right: false, bottom: false } });
        ConnectDialogUi {
            hwnd,
            font,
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
            layout,
        }
    }

    /// Closes the window, as its close box would - its FormClosing comes first.
    ///
    /// ไทย: ปิดหน้าต่าง เหมือนกดปุ่มปิด - FormClosing ทำงานก่อน
    /// Example: `ui.close();`
    pub fn close(&self) {
        unsafe {
            let _ = wm::PostMessageW(Some(self.hwnd), wm::WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }

    /// Hides the window; the program keeps running and `ui.show_window()` brings it back.
    ///
    /// ไทย: ซ่อนหน้าต่าง โปรแกรมยังทำงานอยู่ ui.show_window() เรียกกลับมาได้
    /// Example: `ui.hide();`
    pub fn hide(&self) {
        win::show(self.hwnd, false);
    }

    /// Shows the window again after `ui.hide()`.
    ///
    /// ไทย: แสดงหน้าต่างอีกครั้งหลัง ui.hide()
    /// Example: `ui.show_window();`
    pub fn show_window(&self) {
        win::show(self.hwnd, true);
    }

    /// Brings the window to the front, the keyboard on it.
    ///
    /// ไทย: ยกหน้าต่างขึ้นมาข้างหน้า ให้แป้นพิมพ์อยู่ที่มัน
    /// Example: `ui.activate();`
    pub fn activate(&self) {
        unsafe {
            let _ = wm::SetForegroundWindow(self.hwnd);
        }
    }

    /// A message box with the buttons and the icon you choose, its title `caption`; the button
    /// pressed comes back - DialogResult::Yes, No, Ok, Cancel... For a plain notice `ui.alert` is
    /// shorter, for Yes or No `ui.confirm`.
    ///
    /// ไทย: กล่องข้อความที่เลือกปุ่มและไอคอนเองได้ หัวเรื่องคือ caption ได้ปุ่มที่ถูกกดกลับมา (DialogResult::Yes, No, Ok, Cancel...) - แค่แจ้งเฉย ๆ ใช้ ui.alert สั้นกว่า ถามใช่/ไม่ใช่ใช้ ui.confirm
    /// Example: `if ui.message_box("Delete it?", "Files", MessageBoxButtons::YesNo, MessageBoxIcon::Question) == DialogResult::Yes { ... }`
    pub fn message_box(&self, text: &str, caption: &str, buttons: phai_ui::form::MessageBoxButtons, icon: phai_ui::form::MessageBoxIcon) -> phai_ui::form::DialogResult {
        phai_ui::form::message_box(self.hwnd, text, caption, buttons, icon)
    }

    /// Shows a message with an OK button and waits until it is pressed; the title is the
    /// window's - as JavaScript's alert.
    ///
    /// ไทย: แสดงข้อความพร้อมปุ่ม OK แล้วรอจนกด หัวเรื่องเป็นชื่อหน้าต่าง - เหมือน alert ของ JavaScript
    /// Example: `ui.alert("Saved");`
    pub fn alert(&self, text: &str) {
        phai_ui::form::message_box(self.hwnd, text, &self.title(), phai_ui::form::MessageBoxButtons::Ok, phai_ui::form::MessageBoxIcon::Information);
    }

    /// Asks a question with Yes and No buttons: `true` when Yes is pressed - as JavaScript's
    /// confirm.
    ///
    /// ไทย: ถามคำถามที่มีปุ่ม Yes กับ No ได้ true เมื่อกด Yes - เหมือน confirm ของ JavaScript
    /// Example: `if ui.confirm("Delete it?") { ... }`
    pub fn confirm(&self, text: &str) -> bool {
        phai_ui::form::message_box(self.hwnd, text, &self.title(), phai_ui::form::MessageBoxButtons::YesNo, phai_ui::form::MessageBoxIcon::Question) == phai_ui::form::DialogResult::Yes
    }

    /// Asks for words in a small window with a box to type in: what was typed, or `None` when
    /// Cancel is pressed; `default` is in the box at first - as JavaScript's prompt.
    ///
    /// ไทย: ถามให้พิมพ์ในหน้าต่างเล็ก ได้สิ่งที่พิมพ์ หรือ None เมื่อกด Cancel - default คือคำที่ใส่ไว้ให้ก่อน เหมือน prompt ของ JavaScript
    /// Example: `if let Some(name) = ui.prompt("Your name?", "") { ui.alert(&name); }`
    pub fn prompt(&self, prompt: &str, default: &str) -> Option<String> {
        phai_ui::dialogs::ask_fields(Some(self.hwnd), &self.title(), &[phai_ui::dialogs::Field::Text(prompt, default)]).and_then(|a| a.into_iter().next())
    }

    /// Lets the user choose a file to open: its path, or `None` when Cancel is pressed. The
    /// filter is name|pattern - empty for every file.
    ///
    /// ไทย: ให้ผู้ใช้เลือกไฟล์ที่จะเปิด ได้ที่อยู่ไฟล์ หรือ None เมื่อกด Cancel - filter เขียนแบบ ชื่อ|รูปแบบ ว่างไว้คือทุกไฟล์
    /// Example: `if let Some(path) = ui.open_file("Text files|*.txt") { ... }`
    pub fn open_file(&self, filter: &str) -> Option<std::path::PathBuf> {
        phai_ui::components::OpenFileDialog::new(self.hwnd, "", filter, "", "", false).show_dialog()
    }

    /// Lets the user choose where to save a file: its path, or `None` when Cancel is pressed;
    /// `name` is the file name offered at first.
    ///
    /// ไทย: ให้ผู้ใช้เลือกว่าจะบันทึกไฟล์ที่ไหน ได้ที่อยู่ไฟล์ หรือ None เมื่อกด Cancel - name คือชื่อไฟล์ที่เสนอให้ก่อน
    /// Example: `if let Some(path) = ui.save_file("Text files|*.txt", "notes.txt") { ... }`
    pub fn save_file(&self, filter: &str, name: &str) -> Option<std::path::PathBuf> {
        phai_ui::components::SaveFileDialog::new(self.hwnd, "", filter, "", "").show_dialog_named(name)
    }

    /// Lets the user choose a folder: its path, or `None` when Cancel is pressed.
    ///
    /// ไทย: ให้ผู้ใช้เลือกโฟลเดอร์ ได้ที่อยู่โฟลเดอร์ หรือ None เมื่อกด Cancel
    /// Example: `if let Some(folder) = ui.choose_folder() { ... }`
    pub fn choose_folder(&self) -> Option<std::path::PathBuf> {
        phai_ui::components::FolderBrowserDialog::new(self.hwnd, "", "").show_dialog()
    }

    /// Moves the window to the middle of the screen.
    ///
    /// ไทย: ย้ายหน้าต่างไปกลางจอ
    /// Example: `ui.center_to_screen();`
    pub fn center_to_screen(&self) {
        win::center_on_screen(self.hwnd);
    }

    /// The words in the window's title bar.
    ///
    /// ไทย: ข้อความบนแถบชื่อหน้าต่าง
    /// Example: `let t = ui.title();`
    pub fn title(&self) -> String {
        win::text_of(self.hwnd)
    }

    /// Changes the words in the window's title bar.
    ///
    /// ไทย: เปลี่ยนข้อความบนแถบชื่อหน้าต่าง
    /// Example: `ui.set_title("Score book - 2026");`
    pub fn set_title(&self, s: &str) {
        win::set_text(self.hwnd, s);
    }

    /// A handle other threads use to run work on this window's thread - [`Self::begin_invoke`].
    pub fn invoker(&self) -> phai_ui::invoke::Invoker {
        phai_ui::invoke::Invoker::new(self.hwnd)
    }

    /// From any thread: `f` runs on the window's thread with the program's ConnectDialog and the
    /// controls, soon; returns at once - WinForms' BeginInvoke. `false` when the window is gone.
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

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`.
    pub fn relabel(&self) {
        win::set_text(self.hwnd, t("Add Connection"));
        win::set_text(self.recent_label, t("Recent"));
        controls::tabs_relabel(self.kind_tabs.hwnd(), &[t("Phai SQL file"), t("Server"), t("SSH")]);
        win::set_text(self.file_label, t("File"));
        win::set_text(self.browse, t("Browse..."));
        win::set_text(self.encrypted, t("Encrypted"));
        win::set_text(self.key_label, t("Password"));
        win::set_text(self.server_kind_label, t("Kind"));
        win::set_text(self.host_label, t("Host"));
        win::set_text(self.port_label, t("Port"));
        win::set_text(self.user_label, t("User"));
        win::set_text(self.password_label, t("Password"));
        win::set_text(self.database_label, t("Database"));
        win::set_text(self.via_tunnel, t("Through the web (PHP tunnel)"));
        win::set_text(self.tunnel_label, t("Address"));
        phai_ui::props::placeholder(self.tunnel.hwnd(), t("https://example.com/phai-tunnel.php"));
        win::set_text(self.tunnel_key_label, t("Key"));
        win::set_text(self.make_tunnel, t("Make the file..."));
        win::set_text(self.via_ssh, t("Through an SSH server"));
        win::set_text(self.ssh_label, t("SSH server"));
        phai_ui::props::placeholder(self.ssh.hwnd(), t("user@host or user@host:22"));
        win::set_text(self.ssh_password_label, t("Password"));
        win::set_text(self.ssh_key_label, t("Key file"));
        phai_ui::props::placeholder(self.ssh_key_file.hwnd(), t("id_ed25519"));
        win::set_text(self.ssh_browse, t("Browse..."));
        win::set_text(self.ssh_host_key_label, t("Server key"));
        win::set_text(self.ssh_hint, t("Server tab: the host as the SSH server sees it, often 127.0.0.1"));
        win::set_text(self.result, t(""));
        win::set_text(self.test, t("Test connection"));
        win::set_text(self.ok, t("OK"));
        win::set_text(self.cancel, t("Cancel"));
    }

    /// Shows the controls of kind_tabs's chosen page and hides its others.
    /// Drawn once when all have changed, so the page does not flicker.
    fn show_page(&self, page: usize) {
        win::without_flicker(self.hwnd, || {
            win::show_on_page(self.file_label, page == 0);
            win::show_on_page(self.file, page == 0);
            win::show_on_page(self.browse, page == 0);
            win::show_on_page(self.encrypted, page == 0);
            win::show_on_page(self.key_label, page == 0);
            win::show_on_page(self.key, page == 0);
            win::show_on_page(self.server_kind_label, page == 1);
            win::show_on_page(self.server_kind, page == 1);
            win::show_on_page(self.host_label, page == 1);
            win::show_on_page(self.host, page == 1);
            win::show_on_page(self.port_label, page == 1);
            win::show_on_page(self.port, page == 1);
            win::show_on_page(self.user_label, page == 1);
            win::show_on_page(self.user, page == 1);
            win::show_on_page(self.password_label, page == 1);
            win::show_on_page(self.password, page == 1);
            win::show_on_page(self.database_label, page == 1);
            win::show_on_page(self.database, page == 1);
            win::show_on_page(self.via_tunnel, page == 1);
            win::show_on_page(self.tunnel_label, page == 1);
            win::show_on_page(self.tunnel, page == 1);
            win::show_on_page(self.tunnel_key_label, page == 1);
            win::show_on_page(self.tunnel_key, page == 1);
            win::show_on_page(self.make_tunnel, page == 1);
            win::show_on_page(self.via_ssh, page == 2);
            win::show_on_page(self.ssh_label, page == 2);
            win::show_on_page(self.ssh, page == 2);
            win::show_on_page(self.ssh_password_label, page == 2);
            win::show_on_page(self.ssh_password, page == 2);
            win::show_on_page(self.ssh_key_label, page == 2);
            win::show_on_page(self.ssh_key_file, page == 2);
            win::show_on_page(self.ssh_browse, page == 2);
            win::show_on_page(self.ssh_host_key_label, page == 2);
            win::show_on_page(self.ssh_host_key, page == 2);
            win::show_on_page(self.ssh_hint, page == 2);
        });
    }
}

extern "system" fn proc_<E: ConnectDialogEvents + 'static>(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let Some(host) = (unsafe { win::state::<Host<E>>(hwnd) }) else { return win::def(hwnd, msg, w, l) };
    match msg {
        wm::WM_SIZE => {
            host.ui.layout.apply(hwnd);
            LRESULT(0)
        }
        wm::WM_COMMAND => {
            let (id, code) = (win::loword(w.0) as i32, win::hiword(w.0));
            let Host { ui, events, .. } = host;
            match id {
                1 => phai_ui::form::click(ui.ok.hwnd()), // Enter: AcceptButton
                2 => phai_ui::form::click(ui.cancel.hwnd()), // Escape: CancelButton
                CONTROL_RECENT if code == 1 => events.recent_changed(ui), // CBN_SELCHANGE
                CONTROL_KIND_TABS => { ui.show_page(code as usize); events.kind_changed(ui); }
                CONTROL_FILE if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_BROWSE if code == 0 => events.browse_clicked(ui),
                CONTROL_ENCRYPTED if code == 0 => events.encrypted_clicked(ui),
                CONTROL_KEY if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_SERVER_KIND if code == 1 => events.server_kind_changed(ui), // CBN_SELCHANGE
                CONTROL_HOST if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_PORT if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_USER if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_PASSWORD if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_DATABASE if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_VIA_TUNNEL if code == 0 => events.tunnel_clicked(ui),
                CONTROL_TUNNEL if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_TUNNEL_KEY if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_MAKE_TUNNEL if code == 0 => events.make_tunnel_clicked(ui),
                CONTROL_VIA_SSH if code == 0 => events.ssh_clicked(ui),
                CONTROL_SSH if code == 0x0300 => events.ssh_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_SSH_PASSWORD if code == 0x0300 => events.ssh_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_SSH_KEY_FILE if code == 0x0300 => events.ssh_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_SSH_BROWSE if code == 0 => events.ssh_browse_clicked(ui),
                CONTROL_SSH_HOST_KEY if code == 0x0300 => events.fields_changed(ui), // EN_CHANGE, win::VALUE_CHANGED
                CONTROL_TEST if code == 0 => events.test_clicked(ui),
                CONTROL_OK if code == 0 => events.ok_clicked(ui),
                CONTROL_CANCEL if code == 0 => { phai_ui::form::close_with(hwnd, phai_ui::form::DialogResult::Cancel); }
                _ => {}
            }
            LRESULT(0)
        }
        phai_ui::invoke::WM_INVOKE => {
            // Work handed over from another thread (begin_invoke, invoke).
            LRESULT(unsafe { phai_ui::invoke::run(l, &mut host.events, &host.ui) })
        }
        0x02E0 => {
            // WM_DPICHANGED: the window, its font and its icons at the new scale.
            let r = unsafe { &*(l.0 as *const RECT) };
            unsafe {
                let _ = wm::SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, wm::SWP_NOZORDER | wm::SWP_NOACTIVATE);
                let _ = Gdi::DeleteObject(host.ui.font.into());
            }
            host.ui.font = win::font(hwnd, 0, false);
            win::set_font_all(hwnd, host.ui.font);
            win::retheme(hwnd);
            host.ui.layout.apply(hwnd);
            LRESULT(0)
        }
        wm::WM_DESTROY => {
            // The program ends with its main window; a window shown over another only closes.
            if host.main {
                unsafe { wm::PostQuitMessage(0) };
            }
            LRESULT(0)
        }
        wm::WM_NCDESTROY => {
            if let Some(host) = unsafe { win::take_state::<Host<E>>(hwnd) } {
                unsafe {
                    let _ = Gdi::DeleteObject(host.ui.font.into());
                }
                // Given back to show_dialog_for, when it asked.
                phai_ui::form::keep(hwnd, Box::new(host.events));
            }
            win::def(hwnd, msg, w, l)
        }
        _ => win::def(hwnd, msg, w, l),
    }
}
