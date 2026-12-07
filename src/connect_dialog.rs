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

/// The servers to choose from, in `server_kind`'s order: the name people know, the protocol it
/// speaks, and the port it listens on unless set otherwise. MariaDB, PhaiSQL Server, Percona and
/// TiDB speak MySQL's protocol; CockroachDB, YugabyteDB and TimescaleDB PostgreSQL's; Valkey and
/// Garnet Redis's.
pub const PRODUCTS: [(&str, Kind, u16); 13] = [
    ("MySQL", Kind::MySql, 3306),
    ("MariaDB", Kind::MySql, 3306),
    ("PhaiSQL Server", Kind::MySql, 3306),
    ("Percona Server", Kind::MySql, 3306),
    ("TiDB", Kind::MySql, 4000),
    ("PostgreSQL", Kind::Postgres, 5432),
    ("CockroachDB", Kind::Postgres, 26257),
    ("YugabyteDB", Kind::Postgres, 5433),
    ("TimescaleDB", Kind::Postgres, 5432),
    ("SQL Server", Kind::SqlServer, 1433),
    ("Firebird", Kind::Firebird, 3050),
    ("Redis / Valkey / Garnet", Kind::Redis, 6379),
    ("MongoDB", Kind::MongoDb, 27017),
];

/// The product chosen in `server_kind`.
fn product(ui: &ConnectDialogUi) -> (&'static str, Kind, u16) {
    PRODUCTS[ui.server_kind.selected_index().unwrap_or(0).min(PRODUCTS.len() - 1)]
}

#[derive(Default)]
pub struct ConnectDialog {
    /// What OK kept; read after the dialog closes (`show_dialog_for`).
    pub chosen: Option<Connection>,
    /// The SSH server's key, once accepted (`SHA256:...`); forgotten when the SSH fields change.
    ssh_host_key: String,
}

impl ConnectDialog {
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
        let (_, kind, _) = product(ui);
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
    }

    /// The file chosen is not there yet (opening it would make it).
    fn new_file(ui: &ConnectDialogUi) -> bool {
        ui.kind_tabs.selected_index() == FILE && !ui.file.text().trim().is_empty() && !std::path::Path::new(ui.file.text().trim()).exists()
    }
}

impl ConnectDialogEvents for ConnectDialog {
    fn loaded(&mut self, ui: &ConnectDialogUi) {
        ui.server_kind.set_selected_index(Some(0));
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
    }

    /// Through the web or not: the tunnel's fields usable; a host on the website's own machine
    /// is most often `localhost` there.
    fn tunnel_clicked(&mut self, ui: &ConnectDialogUi) {
        let on = ui.via_tunnel.checked();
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

    /// Another kind of server: its usual port, unless one was typed.
    fn server_kind_changed(&mut self, ui: &ConnectDialogUi) {
        let usual: Vec<i32> = PRODUCTS.iter().map(|p| p.2 as i32).collect();
        if usual.contains(&ui.port.value()) {
            ui.port.set_value(product(ui).2 as i32);
        }
    }

    fn test_clicked(&mut self, ui: &ConnectDialogUi) {
        // Testing makes nothing: a file not there is said so, and OK makes it.
        if Self::new_file(ui) {
            self.say(ui, t("No such file yet: OK makes a new, empty one"));
            return;
        }
        let answer = self.connection(ui).and_then(|mut s| {
            self.learn_ssh_key(ui, &mut s)?;
            s.test()
        });
        match answer {
            Ok(what) => self.say(ui, &tf("Connected: {0}", &[&what])),
            Err(e) => self.say(ui, &e),
        }
    }

    fn ok_clicked(&mut self, ui: &ConnectDialogUi) {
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
