//! ConnectDialog: Add Connection. The first tab is a phai-sql file (with its password when it is
//! encrypted), the second a server; Test connection says whether it answers, and OK keeps it only
//! when the fields are filled in. The window itself is in connect_dialog_ui.rs, which Phai Studio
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
        Ok(Connection {
            kind,
            host: host.trim().into(),
            port: ui.port.value().clamp(1, 65535) as u16,
            user: ui.user.text(),
            password: ui.password.text(),
            database: ui.database.text(),
            ..Default::default()
        })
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
        let answer = self.connection(ui).and_then(|s| s.test());
        match answer {
            Ok(what) => self.say(ui, &tf("Connected: {0}", &[&what])),
            Err(e) => self.say(ui, &e),
        }
    }

    fn ok_clicked(&mut self, ui: &ConnectDialogUi) {
        if Self::new_file(ui) && !ui.confirm(&tf("{0} is not there. Make a new, empty database file?", &[&ui.file.text().trim()])) {
            return;
        }
        match self.connection(ui) {
            Ok(s) => {
                self.chosen = Some(s);
                close_with(ui.hwnd, DialogResult::Ok);
            }
            Err(e) => self.say(ui, &e),
        }
    }
}
