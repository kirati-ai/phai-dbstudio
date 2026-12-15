//! ConnectDialog: Add Connection. The first tab is a phai-sql file (with its password when it is
//! encrypted), the second a server - straight, or for MySQL and MariaDB through the web (a PHP
//! tunnel: phai_data::tunnel; Make the file... writes phai-tunnel.php with a new key, to upload
//! beside a website); the SSH tab, through an SSH server (phai_data::net, phai-ssh's client) for
//! every kind of server, the server's key learnt the first time and asked about, as OpenSSH asks,
//! then remembered (a different one later is refused); Test connection says whether it answers,
//! and OK keeps it only when the fields are filled in. The window itself is in connect_dialog_ui.rs, which Phai Studio
//! writes from connect_dialog.phf.

use crate::connect_dialog_ui::{ConnectDialogEvents, ConnectDialogUi};
use phai_data::{Connection, Kind};
use phai_ui::form::{close_with, DialogResult};
use phai_ui::prelude::*;

/// The tabs, in the form's order.
const FILE: usize = 0;

/// The servers to choose from, in `server_kind`'s order (phai-data's list, shared by every
/// Phai program): the name people know, the protocol it speaks, its usual port.
pub use phai_data::PRODUCTS;

/// The product chosen in `server_kind`.
fn product(ui: &ConnectDialogUi) -> (&'static str, Kind, u16) {
    PRODUCTS[ui.server_kind.selected_index().unwrap_or(0).min(PRODUCTS.len() - 1)]
}

#[derive(Default)]
pub struct ConnectDialog {
    /// What OK kept; read after the dialog closes (`show_dialog_for`).
    pub chosen: Option<Connection>,
    /// The connections taken out of the explorer (File > Disconnect), offered in Recent to
    /// connect again without typing them.
    pub recent: Vec<Connection>,
    /// The connection Test connection last found working: OK is clickable only while the
    /// fields still say exactly it (a field changed after the test needs a test again).
    tested: Option<Connection>,
    /// The SSH server's key, once accepted (`SHA256:...`); forgotten when the SSH fields change.
    ssh_host_key: String,
}

impl ConnectDialog {
    /// The dialog, offering `recent` (the disconnected connections) to connect again.
    pub fn with_recent(recent: Vec<Connection>) -> ConnectDialog {
        ConnectDialog { recent, ..Default::default() }
    }

    /// What the fields say, or why they are not enough.
    fn connection(&self, ui: &ConnectDialogUi) -> Result<Connection, String> {
        if ui.kind_tabs.selected_index() == FILE {
            let path = ui.file.text();
            if path.trim().is_empty() {
                return Err(t("Choose a file").to_string());
            }
            let password = ui.encrypted.checked().then(|| ui.key.text());
            if password.as_deref() == Some("") {
                return Err(t("An encrypted file needs its password").to_string());
            }
            return Ok(crate::source::file(path.trim(), password.as_deref()));
        }
        let host = ui.host.text();
        if host.trim().is_empty() {
            return Err(t("Type the server's host").to_string());
        }
        let (name, kind, _) = product(ui);
        let ssh = if ui.via_ssh.checked() {
            if ui.via_tunnel.checked() {
                return Err(t("A connection goes through the PHP tunnel or through SSH, not both").to_string());
            }
            let server = ui.ssh.text().trim().to_string();
            if server.is_empty() {
                return Err(t("Type the SSH server: user@host, or user@host:port").to_string());
            }
            phai_data::net::parse_server(&server).map_err(|_| t("Type the SSH server: user@host, or user@host:port").to_string())?;
            server
        } else {
            String::new()
        };
        let (mut tunnel, mut tunnel_key) = (String::new(), String::new());
        if ui.via_tunnel.checked() {
            if kind != Kind::MySql {
                return Err(t("The PHP tunnel reaches MySQL and MariaDB only").to_string());
            }
            tunnel = ui.tunnel.text().trim().to_string();
            if tunnel.is_empty() {
                return Err(t("Type the address of phai-tunnel.php on the website").to_string());
            }
            phai_data::tunnel::parse_url(&tunnel)?;
            tunnel_key = ui.tunnel_key.text().trim().to_ascii_lowercase();
            if tunnel_key.is_empty() {
                return Err(t("Make the file first, or type the key written in it").to_string());
            }
            phai_data::tunnel::php_file(&tunnel_key)?;
        }
        Ok(Connection {
            kind,
            product: name.to_string(),
            host: host.trim().into(),
            port: ui.port.value().clamp(1, 65535) as u16,
            user: ui.user.text(),
            password: ui.password.text(),
            database: ui.database.text(),
            tunnel,
            tunnel_key,
            ssh_password: if ssh.is_empty() { String::new() } else { ui.ssh_password.text() },
            ssh_key_file: if ssh.is_empty() { String::new() } else { ui.ssh_key_file.text().trim().to_string() },
            ssh_host_key: if ssh.is_empty() { String::new() } else { self.ssh_host_key.clone() },
            ssh,
            ..Default::default()
        })
    }

    /// The first time through an SSH server: its key, asked about as OpenSSH asks, and kept when
    /// accepted (the connection then carries it; a different key later is refused).
    fn learn_ssh_key(&mut self, ui: &ConnectDialogUi, c: &mut Connection) -> Result<(), String> {
        if c.ssh.is_empty() || !c.ssh_host_key.is_empty() {
            return Ok(());
        }
        let (key, kind) = c.ssh_check()?;
        if !ui.confirm(&tf("The SSH server's key is {0} ({1}). Check it with the server's administrator (ssh-keygen -l on the server). Remember it and connect?", &[&key, &kind])) {
            return Err(t("Not connected: the SSH server's key was not accepted").to_string());
        }
        ui.ssh_host_key.set_text(&format!("{key} ({kind})"));
        self.ssh_host_key = key.clone();
        c.ssh_host_key = key;
        Ok(())
    }

    fn say(&self, ui: &ConnectDialogUi, text: &str) {
        ui.result.set_text(text);
        self.ok_only_when_tested(ui);
    }

    /// OK clickable only when the fields are the connection Test connection found working.
    fn ok_only_when_tested(&self, ui: &ConnectDialogUi) {
        let same = self.tested.is_some() && self.tested.clone() == self.connection(ui).ok().map(|mut c| {
            c.ssh_host_key = self.tested.as_ref().map(|t| t.ssh_host_key.clone()).unwrap_or_default();
            c
        });
        ui.ok.set_enabled(same);
    }

    /// The file chosen is not there yet (opening it would make it).
    fn new_file(ui: &ConnectDialogUi) -> bool {
        ui.kind_tabs.selected_index() == FILE && !ui.file.text().trim().is_empty() && !std::path::Path::new(ui.file.text().trim()).exists()
    }
}

impl ConnectDialogEvents for ConnectDialog {
    fn loaded(&mut self, ui: &ConnectDialogUi) {
        ui.server_kind.set_selected_index(Some(0));
        for c in &self.recent {
            ui.recent.items_add(&crate::source::label(c));
        }
        ui.recent.set_enabled(!self.recent.is_empty());
    }

    /// A connection from Recent: every field as it was kept, its password too.
    fn recent_changed(&mut self, ui: &ConnectDialogUi) {
        let Some(c) = ui.recent.selected_index().and_then(|i| self.recent.get(i)).cloned() else { return };
        if c.kind == Kind::Sqlite {
            ui.kind_tabs.select_tab(FILE);
            ui.file.set_text(&c.host);
            ui.encrypted.set_checked(!c.password.is_empty());
            ui.key.set_enabled(!c.password.is_empty());
            ui.key.set_text(&c.password);
            return;
        }
        ui.kind_tabs.select_tab(FILE + 1);
        let at = PRODUCTS.iter().position(|p| p.0 == c.product_name()).or_else(|| PRODUCTS.iter().position(|p| p.1 == c.kind)).unwrap_or(0);
        ui.server_kind.set_selected_index(Some(at));
        ui.host.set_text(&c.host);
        ui.port.set_value(c.port as i32);
        ui.user.set_text(&c.user);
        ui.password.set_text(&c.password);
        ui.database.set_text(&c.database);
        ui.via_tunnel.set_checked(!c.tunnel.is_empty());
        self.tunnel_clicked(ui);
        ui.tunnel.set_text(&c.tunnel);
        ui.tunnel_key.set_text(&c.tunnel_key);
        ui.via_ssh.set_checked(!c.ssh.is_empty());
        self.ssh_clicked(ui);
        ui.ssh.set_text(&c.ssh);
        ui.ssh_password.set_text(&c.ssh_password);
        ui.ssh_key_file.set_text(&c.ssh_key_file);
        self.ssh_host_key = c.ssh_host_key.clone();
        self.say(ui, "");
    }

    fn kind_changed(&mut self, ui: &ConnectDialogUi) {
        self.say(ui, "");
    }

    fn fields_changed(&mut self, ui: &ConnectDialogUi) {
        self.say(ui, "");
    }

    fn browse_clicked(&mut self, ui: &ConnectDialogUi) {
        if let Some(p) = ui.open_file("Phai SQL / SQLite files|*.phdb;*.db;*.sqlite;*.sqlite3|All files|*.*") {
            ui.file.set_text(&p.to_string_lossy());
        }
    }

    fn encrypted_clicked(&mut self, ui: &ConnectDialogUi) {
        ui.key.set_enabled(ui.encrypted.checked());
        self.say(ui, "");
    }

    /// Through the web or not: the tunnel's fields usable; a host on the website's own machine
    /// is most often `localhost` there.
    fn tunnel_clicked(&mut self, ui: &ConnectDialogUi) {
        let on = ui.via_tunnel.checked();
        self.say(ui, "");
        for c in [&ui.tunnel, &ui.tunnel_key] {
            c.set_enabled(on);
        }
        ui.make_tunnel.set_enabled(on);
        if on && ui.host.text().trim() == "127.0.0.1" {
            ui.host.set_text("localhost");
        }
        self.say(ui, "");
    }

    /// Through an SSH server or not: its fields usable.
    fn ssh_clicked(&mut self, ui: &ConnectDialogUi) {
        let on = ui.via_ssh.checked();
        self.say(ui, "");
        for c in [&ui.ssh, &ui.ssh_password, &ui.ssh_key_file] {
            c.set_enabled(on);
        }
        ui.ssh_browse.set_enabled(on);
        self.say(ui, "");
    }

    /// Another SSH server, user or key: its key is learnt again.
    fn ssh_changed(&mut self, ui: &ConnectDialogUi) {
        self.ssh_host_key.clear();
        ui.ssh_host_key.set_text("");
        self.say(ui, "");
    }

    fn ssh_browse_clicked(&mut self, ui: &ConnectDialogUi) {
        if let Some(p) = ui.open_file("OpenSSH keys|id_*;*.pem;*.key|All files|*.*") {
            ui.ssh_key_file.set_text(&p.to_string_lossy());
        }
    }

    /// phai-tunnel.php saved with a new key, which goes in the key's field.
    fn make_tunnel_clicked(&mut self, ui: &ConnectDialogUi) {
        if !ui.tunnel_key.text().trim().is_empty() && !ui.confirm(t("A new file has a new key: a file made before stops answering this program. Make a new one?")) {
            return;
        }
        let Some(p) = ui.save_file("PHP files|*.php", phai_data::tunnel::FILE_NAME) else { return };
        let key = phai_data::tunnel::new_key();
        match phai_data::tunnel::php_file(&key).and_then(|php| std::fs::write(&p, php).map_err(|e| e.to_string())) {
            Ok(()) => {
                ui.tunnel_key.set_text(&key);
                self.say(ui, &tf("Saved {0}: upload it beside the website, then type its address", &[&p.display()]));
            }
            Err(e) => self.say(ui, &e),
        }
    }

    /// A kind chosen: its usual port, nothing guessed. Phai SQL: where a server of it runs on
    /// this computer (phai_sql::server::running), or said that none does.
    fn server_kind_changed(&mut self, ui: &ConnectDialogUi) {
        let (name, _, port) = product(ui);
        ui.port.set_value(port as i32);
        if name != "Phai SQL" {
            self.say(ui, "");
            return;
        }
        let _busy = phai_ui::props::busy();
        match phai_sql::server::running().first() {
            Some(r) => {
                ui.host.set_text(&r.addr.ip().to_string());
                ui.port.set_value(r.addr.port() as i32);
                self.say(ui, &tf("Phai SQL runs on this computer at {0} ({1})", &[&r.addr.to_string(), &r.dir.display().to_string()]));
            }
            None => self.say(ui, t("No Phai SQL server runs on this computer: type where it is")),
        }
    }

    fn test_clicked(&mut self, ui: &ConnectDialogUi) {
        // Testing makes nothing: a file not there is said so, and OK makes it.
        self.tested = None;
        if Self::new_file(ui) {
            self.tested = self.connection(ui).ok();
            self.say(ui, t("No such file yet: OK makes a new, empty one"));
            return;
        }
        let _busy = phai_ui::props::busy();
        let answer = self.connection(ui).and_then(|mut s| {
            self.learn_ssh_key(ui, &mut s)?;
            let version = s.test()?;
            match s.is_what_was_chosen()? {
                Ok(()) => Ok((version, s)),
                Err(is) => Err(not_what_was_chosen(&s, &is)),
            }
        });
        match answer {
            Ok((what, s)) => {
                self.tested = Some(s);
                self.say(ui, &tf("Connected: {0}", &[&what]));
            }
            Err(e) => self.say(ui, &e),
        }
    }

    fn ok_clicked(&mut self, ui: &ConnectDialogUi) {
        // Only what Test connection found working (OK is greyed otherwise; Enter may still come).
        self.ok_only_when_tested(ui);
        if !ui.ok.enabled() {
            self.say(ui, t("Test the connection first"));
            return;
        }
        if Self::new_file(ui) && !ui.confirm(&tf("{0} is not there. Make a new, empty database file?", &[&ui.file.text().trim()])) {
            return;
        }
        match self.connection(ui).and_then(|mut s| self.learn_ssh_key(ui, &mut s).map(|_| s)) {
            Ok(s) => {
                self.chosen = Some(s);
                close_with(ui.hwnd, DialogResult::Ok);
            }
            Err(e) => self.say(ui, &e),
        }
    }
}

/// Why a server that isn't the one chosen is not connected to: `127.0.0.1:3306 is MySQL, not Phai SQL`.
pub fn not_what_was_chosen(c: &Connection, is: &str) -> String {
    tf("{0}:{1} is {2}, not {3}: choose {2} as the kind, or the address of a {3} server", &[&c.host, &c.port.to_string(), &is, &c.product_name()])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Phai SQL server is taken as Phai SQL and refused as MySQL (and the other way: a real
    /// MySQL 8.0 on port 3310, when one runs there, is refused as Phai SQL), with words that say
    /// what it is.
    #[test]
    fn only_the_server_chosen() {
        let dir = std::env::temp_dir().join(format!("phai-dbstudio-kind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        phai_sql::server::set_password(&dir, "admin", "owner-pass-1").unwrap();
        let mut cfg = phai_sql::server::Config::new(&dir);
        cfg.addr = "127.0.0.1:0".parse().unwrap();
        let server = phai_sql::server::Server::bind(cfg).unwrap();
        let port = server.local_addr().unwrap().port();
        std::thread::spawn(move || server.run());
        let phai = Connection { kind: Kind::MySql, product: "Phai SQL".into(), host: "127.0.0.1".into(), port, user: "admin".into(), password: "owner-pass-1".into(), ..Default::default() };
        assert_eq!(phai.is_what_was_chosen().unwrap(), Ok(()));
        let as_mysql = Connection { product: "MySQL".into(), ..phai.clone() };
        assert_eq!(as_mysql.is_what_was_chosen().unwrap(), Err("Phai SQL".to_string()));
        // Kept before products were (no product): the kind's own, MySQL - so refused too.
        let old = Connection { product: String::new(), ..phai.clone() };
        assert_eq!(old.is_what_was_chosen().unwrap(), Err("Phai SQL".to_string()));
        let said = not_what_was_chosen(&as_mysql, "Phai SQL");
        assert!(said.contains(&port.to_string()) && said.contains("Phai SQL") && said.contains("MySQL"), "{said}");
        let mysql = Connection { kind: Kind::MySql, product: "Phai SQL".into(), host: "127.0.0.1".into(), port: 3310, user: "root".into(), ..Default::default() };
        match mysql.is_what_was_chosen() {
            Ok(r) => assert_eq!(r, Err("MySQL".to_string())),
            Err(e) => eprintln!("no MySQL on 3310, that half not tried: {e}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
