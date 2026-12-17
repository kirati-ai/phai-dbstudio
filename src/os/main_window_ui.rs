// Made by Phai Studio from main_window.phf for Linux - do not change this file; change the form.
// The same MainWindowUi and MainWindowEvents as main_window_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "สต\u{e39}ด\u{e34}โอฐานข\u{e49}อม\u{e39}ลไผ\u{e48} · Phai DB Studio",
    "&File",
    "Add Connection...",
    "Connect",
    "Disconnect",
    "Remove Connection",
    "Key Slots...",
    "New Query",
    "Run SQL File...",
    "Export as SQL...",
    "Back Up...",
    "Restore...",
    "Exit",
    "&Edit",
    "Comment Selection",
    "Uncomment Selection",
    "Make Uppercase",
    "Make Lowercase",
    "&Table",
    "New Table...",
    "Structure",
    "Edit Rows",
    "Select Top 1000 Rows",
    "Display Plan",
    "Delete Table...",
    "&View",
    "Object Explorer",
    "Database Diagram",
    "Refresh",
    "T&ools",
    "Options...",
    "&Help",
    "SQL Lessons",
    "Check for Updates...",
    "Licence",
    "About Phai DB Studio",
    "SQL Query",
    "New Table",
    "Diagram",
    "Ready",
    "Browse",
    "Script Table as",
    "CREATE To New Query",
    "DROP To New Query",
    "DROP And CREATE To New Query",
    "SELECT To New Query",
    "INSERT To New Query",
    "UPDATE To New Query",
    "DELETE To New Query",
    "Script as CREATE To New Query",
    "Delete...",
    "Search",
    "Insert",
    "Empty the Table...",
    "Delete the Table...",
    "Open in a Query",
    "Export This Page to CSV...",
    "Explorer",
    "Choose a table on the left",
    "SQL",
    "Export",
    "Import",
    "Operations",
    "Filter rows on this page",
    "Add Column",
    "Remove Column",
    "Move up",
    "Move down",
    "Execute",
    "Runs the SQL shown above",
    "Cancel",
    "Throws the changes away: the table as the database has it",
    "Name",
    "Data type",
    "Allow nulls",
    "Primary key",
    "Auto number",
    "Default",
    "Indexes",
    "Add",
    "Remove",
    "Columns",
    "Unique",
    "Foreign keys",
    "References table",
    "Referenced columns",
    "On delete",
    "On update",
    "The SQL it runs",
    "Run SQL query/queries on the table:",
    "Fields",
    "Double-click, or choose and <<: the field's name in at the caret",
    "<<",
    "The chosen fields in at the caret",
    "SELECT *",
    "SELECT",
    "INSERT",
    "UPDATE",
    "DELETE",
    "Clear",
    "Format",
    "Go",
    "Plan",
    "The plan the database chooses for the query, without running it (Ctrl+L)",
    "History...",
    "The queries run before: find one, use it again",
    "As text",
    "Result",
    "Messages",
    "Type a value beside a column, then Search: text finds rows containing it, a number rows equal to it. Operator offers > < BETWEEN IS NULL.",
    "Column",
    "Type",
    "Operator",
    "Value",
    "Null",
    "Then insert another row",
    "Export the table - or, with a database chosen, the whole database.",
    "SQL (makes it again: CREATE and INSERT)",
    "CSV (the rows, for Excel)",
    "A CSV whose first line names the columns goes into this table; a SQL file runs on the database.",
    "Import a CSV...",
    "Run a SQL File...",
    "Rename table to",
    "Rename",
    "Copy table to",
    "With its rows",
    "Copy",
    "Maintenance",
    "Check",
    "PRAGMA integrity_check",
    "Optimize",
    "VACUUM: the file written again, without its free pages",
    "Users",
    "Encryption",
    "Double-click a table to open it; right-click for more.",
    "Table",
    "Kind",
    "Rows",
    "The whole database as a SQL script that makes it again: its tables, rows, indexes, views and triggers.",
    "A SQL file run on the database - one Export as SQL wrote, or another.",
    "A MySQL or MariaDB script (mysqldump, phpMyAdmin): into this Phai SQL file as Phai SQL Server takes it, all of it or nothing; or written as Phai SQL's own SQL.",
    "Import a MySQL Script...",
    "Convert a MySQL Script...",
    "Add User...",
    "Edit...",
    "Remove...",
    "User",
    "Connects from",
    "Rights",
    "AES-256 as SQLCipher 4 encrypts: the file opens in SQLCipher with the same key. Without the key, nobody reads it - keep it safe.",
    "New key",
    "New key again",
    "Encrypt",
    "Remove Encryption...",
    "A key for each person, a recovery key",
    "Change",
    "Values",
    "None",
    "Allow nulls (NULL)",
    "Auto number (AUTO_INCREMENT)",
    "Save",
    "Drop Column...",
];

/// The window and every control in it, by the ids the form gives them.
pub struct MainWindowUi {
    pub hwnd: HWND,
    area: HWND,
    pub toolbar: HWND,
    pub status: phai_ui::ctl::StatusBar,
    pub explorer_menu: phai_ui::ctl::ContextMenu,
    pub db_table_menu: phai_ui::ctl::ContextMenu,
    pub browse_menu: phai_ui::ctl::ContextMenu,
    pub panes: phai_ui::ctl::SplitContainer,
    pub explorer_head: phai_ui::ctl::Panel,
    pub explorer_title: phai_ui::ctl::Label,
    pub explorer_line: phai_ui::ctl::Panel,
    pub explorer: phai_ui::ctl::TreeView,
    pub details_head: phai_ui::ctl::Panel,
    pub details_title: phai_ui::ctl::Label,
    pub details_info: phai_ui::ctl::Label,
    pub details_line: phai_ui::ctl::Panel,
    pub detail_tabs: phai_ui::ctl::TabControl,
    pub filter: phai_ui::ctl::TextBox,
    pub browse: phai_ui::ctl::Grid,
    pub s_add_column: phai_ui::ctl::Button,
    pub s_remove_column: phai_ui::ctl::Button,
    pub s_up: phai_ui::ctl::Button,
    pub s_down: phai_ui::ctl::Button,
    pub s_execute: phai_ui::ctl::Button,
    pub s_cancel: phai_ui::ctl::Button,
    pub s_status: phai_ui::ctl::Label,
    pub fields: phai_ui::ctl::Grid,
    pub indexes_label: phai_ui::ctl::Label,
    pub s_add_index: phai_ui::ctl::Button,
    pub s_remove_index: phai_ui::ctl::Button,
    pub indexes: phai_ui::ctl::Grid,
    pub fkeys_label: phai_ui::ctl::Label,
    pub s_add_fkey: phai_ui::ctl::Button,
    pub s_remove_fkey: phai_ui::ctl::Button,
    pub fkeys: phai_ui::ctl::Grid,
    pub s_sql_label: phai_ui::ctl::Label,
    pub s_sql: phai_ui::ctl::TextBox,
    pub sql_title: phai_ui::ctl::Label,
    pub sql: phai_ui::ctl::TextBox,
    pub sql_fields_label: phai_ui::ctl::Label,
    pub sql_fields: phai_ui::ctl::ListBox,
    pub sql_put_fields: phai_ui::ctl::Button,
    pub sql_select_all: phai_ui::ctl::Button,
    pub sql_select: phai_ui::ctl::Button,
    pub sql_insert: phai_ui::ctl::Button,
    pub sql_update: phai_ui::ctl::Button,
    pub sql_delete: phai_ui::ctl::Button,
    pub sql_clear: phai_ui::ctl::Button,
    pub sql_format: phai_ui::ctl::Button,
    pub run_sql: phai_ui::ctl::Button,
    pub sql_plan: phai_ui::ctl::Button,
    pub sql_history: phai_ui::ctl::Button,
    pub sql_result: phai_ui::ctl::Label,
    pub sql_sets: phai_ui::ctl::ComboBox,
    pub sql_as_text: phai_ui::ctl::CheckBox,
    pub sql_results: phai_ui::ctl::Grid,
    pub sql_text: phai_ui::ctl::TextBox,
    pub sql_messages_label: phai_ui::ctl::Label,
    pub sql_messages: phai_ui::ctl::TextBox,
    pub search_intro: phai_ui::ctl::Label,
    pub search_form: phai_ui::ctl::Grid,
    pub run_search: phai_ui::ctl::Button,
    pub clear_search: phai_ui::ctl::Button,
    pub search_result: phai_ui::ctl::Label,
    pub search_results: phai_ui::ctl::Grid,
    pub insert_form: phai_ui::ctl::Grid,
    pub insert_row: phai_ui::ctl::Button,
    pub insert_again: phai_ui::ctl::CheckBox,
    pub insert_result: phai_ui::ctl::Label,
    pub export_intro: phai_ui::ctl::Label,
    pub export_as_sql: phai_ui::ctl::RadioButton,
    pub export_as_csv: phai_ui::ctl::RadioButton,
    pub export_go: phai_ui::ctl::Button,
    pub export_result: phai_ui::ctl::Label,
    pub import_intro: phai_ui::ctl::Label,
    pub import_csv: phai_ui::ctl::Button,
    pub import_sql: phai_ui::ctl::Button,
    pub import_result: phai_ui::ctl::Label,
    pub rename_label: phai_ui::ctl::Label,
    pub rename_to: phai_ui::ctl::TextBox,
    pub rename_go: phai_ui::ctl::Button,
    pub copy_label: phai_ui::ctl::Label,
    pub copy_to: phai_ui::ctl::TextBox,
    pub copy_rows: phai_ui::ctl::CheckBox,
    pub copy_go: phai_ui::ctl::Button,
    pub maintenance_label: phai_ui::ctl::Label,
    pub check_db: phai_ui::ctl::Button,
    pub vacuum_db: phai_ui::ctl::Button,
    pub empty_table: phai_ui::ctl::Button,
    pub drop_table_button: phai_ui::ctl::Button,
    pub operations_result: phai_ui::ctl::Label,
    pub db_tabs: phai_ui::ctl::TabControl,
    pub db_new_table: phai_ui::ctl::Button,
    pub db_tables_hint: phai_ui::ctl::Label,
    pub db_tables: phai_ui::ctl::Grid,
    pub db_sql: phai_ui::ctl::TextBox,
    pub db_run_sql: phai_ui::ctl::Button,
    pub db_sql_plan: phai_ui::ctl::Button,
    pub db_sql_history: phai_ui::ctl::Button,
    pub db_sql_result: phai_ui::ctl::Label,
    pub db_sql_sets: phai_ui::ctl::ComboBox,
    pub db_sql_as_text: phai_ui::ctl::CheckBox,
    pub db_sql_results: phai_ui::ctl::Grid,
    pub db_sql_text: phai_ui::ctl::TextBox,
    pub db_sql_messages_label: phai_ui::ctl::Label,
    pub db_sql_messages: phai_ui::ctl::TextBox,
    pub db_export_intro: phai_ui::ctl::Label,
    pub db_export: phai_ui::ctl::Button,
    pub db_export_result: phai_ui::ctl::Label,
    pub db_import_intro: phai_ui::ctl::Label,
    pub db_import: phai_ui::ctl::Button,
    pub db_import_result: phai_ui::ctl::Label,
    pub db_mysql_intro: phai_ui::ctl::Label,
    pub db_import_mysql: phai_ui::ctl::Button,
    pub db_convert_mysql: phai_ui::ctl::Button,
    pub users_note: phai_ui::ctl::Label,
    pub add_user: phai_ui::ctl::Button,
    pub edit_user: phai_ui::ctl::Button,
    pub drop_user: phai_ui::ctl::Button,
    pub users: phai_ui::ctl::Grid,
    pub enc_state: phai_ui::ctl::Label,
    pub enc_note: phai_ui::ctl::Label,
    pub enc_key_label: phai_ui::ctl::Label,
    pub enc_key: phai_ui::ctl::TextBox,
    pub enc_again_label: phai_ui::ctl::Label,
    pub enc_again: phai_ui::ctl::TextBox,
    pub enc_go: phai_ui::ctl::Button,
    pub enc_remove: phai_ui::ctl::Button,
    pub enc_slots: phai_ui::ctl::Button,
    pub enc_result: phai_ui::ctl::Label,
    pub db_check: phai_ui::ctl::Button,
    pub db_vacuum: phai_ui::ctl::Button,
    pub db_keys: phai_ui::ctl::Button,
    pub db_operations_result: phai_ui::ctl::Label,
    pub field_tabs: phai_ui::ctl::TabControl,
    pub fc_name_label: phai_ui::ctl::Label,
    pub fc_name: phai_ui::ctl::TextBox,
    pub fc_type_label: phai_ui::ctl::Label,
    pub fc_type: phai_ui::ctl::ComboBox,
    pub fc_default_label: phai_ui::ctl::Label,
    pub fc_default: phai_ui::ctl::TextBox,
    pub fc_null: phai_ui::ctl::CheckBox,
    pub fc_pk: phai_ui::ctl::CheckBox,
    pub fc_auto: phai_ui::ctl::CheckBox,
    pub fc_save: phai_ui::ctl::Button,
    pub fc_drop: phai_ui::ctl::Button,
    pub fc_result: phai_ui::ctl::Label,
    pub fc_sql_label: phai_ui::ctl::Label,
    pub fc_sql: phai_ui::ctl::TextBox,
    pub fc_values: phai_ui::ctl::Grid,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait MainWindowEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &MainWindowUi) {}
    fn add_connection(&mut self, ui: &MainWindowUi) {}
    fn open_connection(&mut self, ui: &MainWindowUi) {}
    fn close_connection(&mut self, ui: &MainWindowUi) {}
    fn remove_connection(&mut self, ui: &MainWindowUi) {}
    fn key_slots(&mut self, ui: &MainWindowUi) {}
    fn new_query(&mut self, ui: &MainWindowUi) {}
    fn run_sql_file(&mut self, ui: &MainWindowUi) {}
    fn export_sql(&mut self, ui: &MainWindowUi) {}
    fn back_up(&mut self, ui: &MainWindowUi) {}
    fn restore_database(&mut self, ui: &MainWindowUi) {}
    fn exit(&mut self, ui: &MainWindowUi) {}
    fn comment(&mut self, ui: &MainWindowUi) {}
    fn uncomment(&mut self, ui: &MainWindowUi) {}
    fn upper(&mut self, ui: &MainWindowUi) {}
    fn lower(&mut self, ui: &MainWindowUi) {}
    fn new_table(&mut self, ui: &MainWindowUi) {}
    fn design_table(&mut self, ui: &MainWindowUi) {}
    fn edit_rows(&mut self, ui: &MainWindowUi) {}
    fn select_rows(&mut self, ui: &MainWindowUi) {}
    fn display_plan(&mut self, ui: &MainWindowUi) {}
    fn drop_table(&mut self, ui: &MainWindowUi) {}
    fn object_explorer(&mut self, ui: &MainWindowUi) {}
    fn database_diagram(&mut self, ui: &MainWindowUi) {}
    fn refresh(&mut self, ui: &MainWindowUi) {}
    fn options(&mut self, ui: &MainWindowUi) {}
    fn sql_lessons(&mut self, ui: &MainWindowUi) {}
    fn check_updates(&mut self, ui: &MainWindowUi) {}
    fn licence(&mut self, ui: &MainWindowUi) {}
    fn about(&mut self, ui: &MainWindowUi) {}
    fn browse_table(&mut self, ui: &MainWindowUi) {}
    fn script_create(&mut self, ui: &MainWindowUi) {}
    fn script_drop(&mut self, ui: &MainWindowUi) {}
    fn script_drop_create(&mut self, ui: &MainWindowUi) {}
    fn script_select(&mut self, ui: &MainWindowUi) {}
    fn script_insert(&mut self, ui: &MainWindowUi) {}
    fn script_update(&mut self, ui: &MainWindowUi) {}
    fn script_delete(&mut self, ui: &MainWindowUi) {}
    fn script_part(&mut self, ui: &MainWindowUi) {}
    fn drop_part(&mut self, ui: &MainWindowUi) {}
    fn db_table_browse(&mut self, ui: &MainWindowUi) {}
    fn db_table_structure(&mut self, ui: &MainWindowUi) {}
    fn db_table_search(&mut self, ui: &MainWindowUi) {}
    fn db_table_insert(&mut self, ui: &MainWindowUi) {}
    fn db_table_empty(&mut self, ui: &MainWindowUi) {}
    fn db_table_drop(&mut self, ui: &MainWindowUi) {}
    fn export_page_csv(&mut self, ui: &MainWindowUi) {}
    fn panes_moved(&mut self, ui: &MainWindowUi) {}
    fn explorer_selected(&mut self, ui: &MainWindowUi) {}
    fn detail_page_changed(&mut self, ui: &MainWindowUi) {}
    fn filter_changed(&mut self, ui: &MainWindowUi) {}
    fn structure_add_column(&mut self, ui: &MainWindowUi) {}
    fn structure_remove_column(&mut self, ui: &MainWindowUi) {}
    fn structure_up(&mut self, ui: &MainWindowUi) {}
    fn structure_down(&mut self, ui: &MainWindowUi) {}
    fn structure_execute_clicked(&mut self, ui: &MainWindowUi) {}
    fn structure_cancel_clicked(&mut self, ui: &MainWindowUi) {}
    fn structure_changed(&mut self, ui: &MainWindowUi) {}
    fn structure_add_index(&mut self, ui: &MainWindowUi) {}
    fn structure_remove_index(&mut self, ui: &MainWindowUi) {}
    fn structure_add_fkey(&mut self, ui: &MainWindowUi) {}
    fn structure_remove_fkey(&mut self, ui: &MainWindowUi) {}
    fn sql_put_fields_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_select_all_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_select_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_insert_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_update_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_delete_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_clear_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_format_clicked(&mut self, ui: &MainWindowUi) {}
    fn run_sql_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_plan_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_history_clicked(&mut self, ui: &MainWindowUi) {}
    fn sql_set_chosen(&mut self, ui: &MainWindowUi) {}
    fn sql_as_text_clicked(&mut self, ui: &MainWindowUi) {}
    fn search_form_changed(&mut self, ui: &MainWindowUi) {}
    fn run_search_clicked(&mut self, ui: &MainWindowUi) {}
    fn clear_search_clicked(&mut self, ui: &MainWindowUi) {}
    fn insert_row_clicked(&mut self, ui: &MainWindowUi) {}
    fn export_clicked(&mut self, ui: &MainWindowUi) {}
    fn import_csv_clicked(&mut self, ui: &MainWindowUi) {}
    fn rename_clicked(&mut self, ui: &MainWindowUi) {}
    fn copy_clicked(&mut self, ui: &MainWindowUi) {}
    fn check_clicked(&mut self, ui: &MainWindowUi) {}
    fn vacuum_clicked(&mut self, ui: &MainWindowUi) {}
    fn empty_clicked(&mut self, ui: &MainWindowUi) {}
    fn db_page_changed(&mut self, ui: &MainWindowUi) {}
    fn db_run_sql_clicked(&mut self, ui: &MainWindowUi) {}
    fn db_sql_plan_clicked(&mut self, ui: &MainWindowUi) {}
    fn db_sql_history_clicked(&mut self, ui: &MainWindowUi) {}
    fn db_sql_set_chosen(&mut self, ui: &MainWindowUi) {}
    fn db_sql_as_text_clicked(&mut self, ui: &MainWindowUi) {}
    fn import_mysql_clicked(&mut self, ui: &MainWindowUi) {}
    fn convert_mysql_clicked(&mut self, ui: &MainWindowUi) {}
    fn add_user_clicked(&mut self, ui: &MainWindowUi) {}
    fn edit_user_clicked(&mut self, ui: &MainWindowUi) {}
    fn drop_user_clicked(&mut self, ui: &MainWindowUi) {}
    fn encrypt_clicked(&mut self, ui: &MainWindowUi) {}
    fn decrypt_clicked(&mut self, ui: &MainWindowUi) {}
    fn field_page_changed(&mut self, ui: &MainWindowUi) {}
    fn field_form_changed(&mut self, ui: &MainWindowUi) {}
    fn field_save_clicked(&mut self, ui: &MainWindowUi) {}
    fn field_drop_clicked(&mut self, ui: &MainWindowUi) {}
    fn explorer_menu_opening(&mut self, ui: &MainWindowUi) {}
    fn explorer_before_expand(&mut self, ui: &MainWindowUi, e: &phai_ui::events::NodeEventArgs) {}
    fn browse_page_changed(&mut self, ui: &MainWindowUi) {}
    fn sql_field_chosen(&mut self, ui: &MainWindowUi) {}
    fn open_db_table_clicked(&mut self, ui: &MainWindowUi) {}
    fn values_page_changed(&mut self, ui: &MainWindowUi) {}
}

struct Host<E> {
    ui: MainWindowUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: MainWindowEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &MainWindowUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: MainWindowEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &MainWindowUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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
fn chosen<E: MainWindowEvents + 'static>(me: &Me<E>) -> impl FnMut(&String) + 'static {
    call_with(me, |e: &mut E, ui: &MainWindowUi, id: &String| match id.as_str() {
        "add_connection" => e.add_connection(ui),
        "open_connection" => e.open_connection(ui),
        "close_connection" => e.close_connection(ui),
        "remove_connection" => e.remove_connection(ui),
        "key_slots" => e.key_slots(ui),
        "new_query" => e.new_query(ui),
        "run_sql_file" => e.run_sql_file(ui),
        "export_sql" => e.export_sql(ui),
        "back_up" => e.back_up(ui),
        "restore_database" => e.restore_database(ui),
        "exit" => e.exit(ui),
        "comment" => e.comment(ui),
        "uncomment" => e.uncomment(ui),
        "upper" => e.upper(ui),
        "lower" => e.lower(ui),
        "new_table" => e.new_table(ui),
        "design_table" => e.design_table(ui),
        "edit_rows" => e.edit_rows(ui),
        "select_rows" => e.select_rows(ui),
        "display_plan" => e.display_plan(ui),
        "drop_table" => e.drop_table(ui),
        "object_explorer" => e.object_explorer(ui),
        "database_diagram" => e.database_diagram(ui),
        "refresh" => e.refresh(ui),
        "options" => e.options(ui),
        "sql_lessons" => e.sql_lessons(ui),
        "check_updates" => e.check_updates(ui),
        "licence" => e.licence(ui),
        "about" => e.about(ui),
        "browse_table" => e.browse_table(ui),
        "script_create" => e.script_create(ui),
        "script_drop" => e.script_drop(ui),
        "script_drop_create" => e.script_drop_create(ui),
        "script_select" => e.script_select(ui),
        "script_insert" => e.script_insert(ui),
        "script_update" => e.script_update(ui),
        "script_delete" => e.script_delete(ui),
        "script_part" => e.script_part(ui),
        "drop_part" => e.drop_part(ui),
        "db_table_browse" => e.db_table_browse(ui),
        "db_table_structure" => e.db_table_structure(ui),
        "db_table_search" => e.db_table_search(ui),
        "db_table_insert" => e.db_table_insert(ui),
        "db_table_empty" => e.db_table_empty(ui),
        "db_table_drop" => e.db_table_drop(ui),
        "export_page_csv" => e.export_page_csv(ui),
        _ => {}
    })
}

impl MainWindowUi {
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

    /// Context menu item `item` visible or not, the next time its menu opens.
    pub fn set_menu_item_visible(&self, item: &str, on: bool) {
        phai_ui::popup::set_visible(self.hwnd, item, on)
    }

    /// Whether context menu item `item` is visible.
    pub fn menu_item_visible(&self, item: &str) -> bool {
        phai_ui::popup::visible(self.hwnd, item, !false)
    }

    /// Context menu item `item` checked or not, the next time its menu opens.
    pub fn set_menu_item_checked(&self, item: &str, on: bool) {
        phai_ui::popup::set_checked(self.hwnd, item, on)
    }

    /// Whether context menu item `item` is checked.
    pub fn menu_item_checked(&self, item: &str) -> bool {
        phai_ui::popup::checked(self.hwnd, item, false)
    }

    /// Context menu item `item` enabled or not, the next time its menu opens.
    pub fn set_menu_item_enabled(&self, item: &str, on: bool) {
        phai_ui::popup::set_enabled(self.hwnd, item, on)
    }

    /// Whether context menu item `item` is enabled.
    pub fn menu_item_enabled(&self, item: &str) -> bool {
        phai_ui::popup::enabled(self.hwnd, item, !false)
    }

    /// Runs the window until it closes.
    pub fn run<E: MainWindowEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: MainWindowEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: MainWindowEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: MainWindowEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: MainWindowEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("สต\u{e39}ด\u{e34}โอฐานข\u{e49}อม\u{e39}ลไผ\u{e48} · Phai DB Studio"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("สต\u{e39}ด\u{e34}โอฐานข\u{e49}อม\u{e39}ลไผ\u{e48} · Phai DB Studio"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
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
    pub fn begin_invoke<E: MainWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &MainWindowUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<MainWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: MainWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &MainWindowUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<MainWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("สต\u{e39}ด\u{e34}โอฐานข\u{e49}อม\u{e39}ลไผ\u{e48} · Phai DB Studio"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.status.hwnd()), t("Ready"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.explorer_title.hwnd()), t("Explorer"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.details_title.hwnd()), t("Choose a table on the left"));
        form::set_tab_names(self.detail_tabs.hwnd(), &[t("Browse"), t("Structure"), t("SQL"), t("Search"), t("Insert"), t("Export"), t("Import"), t("Operations")]);
        form::set_placeholder(self.filter.hwnd(), t("Filter rows on this page"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_add_column.hwnd()), t("Add Column"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_remove_column.hwnd()), t("Remove Column"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_up.hwnd()), t("Move up"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_down.hwnd()), t("Move down"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_execute.hwnd()), t("Execute"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_cancel.hwnd()), t("Cancel"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.indexes_label.hwnd()), t("Indexes"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_add_index.hwnd()), t("Add"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_remove_index.hwnd()), t("Remove"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fkeys_label.hwnd()), t("Foreign keys"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_add_fkey.hwnd()), t("Add"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_remove_fkey.hwnd()), t("Remove"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.s_sql_label.hwnd()), t("The SQL it runs"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_title.hwnd()), t("Run SQL query/queries on the table:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_fields_label.hwnd()), t("Fields"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_put_fields.hwnd()), t("<<"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_select_all.hwnd()), t("SELECT *"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_select.hwnd()), t("SELECT"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_insert.hwnd()), t("INSERT"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_update.hwnd()), t("UPDATE"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_delete.hwnd()), t("DELETE"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_clear.hwnd()), t("Clear"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_format.hwnd()), t("Format"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.run_sql.hwnd()), t("Go"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_plan.hwnd()), t("Plan"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_history.hwnd()), t("History..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_as_text.hwnd()), t("As text"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sql_messages_label.hwnd()), t("Messages"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.search_intro.hwnd()), t("Type a value beside a column, then Search: text finds rows containing it, a number rows equal to it. Operator offers > < BETWEEN IS NULL."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.run_search.hwnd()), t("Search"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.clear_search.hwnd()), t("Clear"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.insert_row.hwnd()), t("Go"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.insert_again.hwnd()), t("Then insert another row"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.export_intro.hwnd()), t("Export the table - or, with a database chosen, the whole database."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.export_as_sql.hwnd()), t("SQL (makes it again: CREATE and INSERT)"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.export_as_csv.hwnd()), t("CSV (the rows, for Excel)"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.export_go.hwnd()), t("Export"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.import_intro.hwnd()), t("A CSV whose first line names the columns goes into this table; a SQL file runs on the database."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.import_csv.hwnd()), t("Import a CSV..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.import_sql.hwnd()), t("Run a SQL File..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.rename_label.hwnd()), t("Rename table to"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.rename_go.hwnd()), t("Rename"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.copy_label.hwnd()), t("Copy table to"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.copy_rows.hwnd()), t("With its rows"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.copy_go.hwnd()), t("Copy"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.maintenance_label.hwnd()), t("Maintenance"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.check_db.hwnd()), t("Check"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.vacuum_db.hwnd()), t("Optimize"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.empty_table.hwnd()), t("Empty the Table..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.drop_table_button.hwnd()), t("Delete the Table..."));
        form::set_tab_names(self.db_tabs.hwnd(), &[t("Structure"), t("SQL"), t("Export"), t("Import"), t("Users"), t("Encryption"), t("Operations")]);
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_new_table.hwnd()), t("New Table..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_tables_hint.hwnd()), t("Double-click a table to open it; right-click for more."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_run_sql.hwnd()), t("Go"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_sql_plan.hwnd()), t("Plan"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_sql_history.hwnd()), t("History..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_sql_as_text.hwnd()), t("As text"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_sql_messages_label.hwnd()), t("Messages"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_export_intro.hwnd()), t("The whole database as a SQL script that makes it again: its tables, rows, indexes, views and triggers."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_export.hwnd()), t("Export as SQL..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_import_intro.hwnd()), t("A SQL file run on the database - one Export as SQL wrote, or another."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_import.hwnd()), t("Run a SQL File..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_mysql_intro.hwnd()), t("A MySQL or MariaDB script (mysqldump, phpMyAdmin): into this Phai SQL file as Phai SQL Server takes it, all of it or nothing; or written as Phai SQL's own SQL."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_import_mysql.hwnd()), t("Import a MySQL Script..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_convert_mysql.hwnd()), t("Convert a MySQL Script..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.add_user.hwnd()), t("Add User..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.edit_user.hwnd()), t("Edit..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.drop_user.hwnd()), t("Remove..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.enc_note.hwnd()), t("AES-256 as SQLCipher 4 encrypts: the file opens in SQLCipher with the same key. Without the key, nobody reads it - keep it safe."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.enc_key_label.hwnd()), t("New key"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.enc_again_label.hwnd()), t("New key again"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.enc_go.hwnd()), t("Encrypt"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.enc_remove.hwnd()), t("Remove Encryption..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.enc_slots.hwnd()), t("Key Slots..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_check.hwnd()), t("Check"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_vacuum.hwnd()), t("Optimize"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.db_keys.hwnd()), t("Key Slots..."));
        form::set_tab_names(self.field_tabs.hwnd(), &[t("Change"), t("Values")]);
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_name_label.hwnd()), t("Name"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_type_label.hwnd()), t("Type"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_default_label.hwnd()), t("Default"));
        form::set_placeholder(self.fc_default.hwnd(), t("None"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_null.hwnd()), t("Allow nulls (NULL)"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_pk.hwnd()), t("Primary key"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_auto.hwnd()), t("Auto number (AUTO_INCREMENT)"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_save.hwnd()), t("Save"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_drop.hwnd()), t("Drop Column..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.fc_sql_label.hwnd()), t("The SQL it runs"));
    }

    /// detail_tabs and its chosen page shown - or it and every page of it hidden.
    pub fn show_tabs_detail_tabs(&self, on: bool) {
        phai_ui::ctl::Control::set_visible(self.detail_tabs, on)
    }

    /// db_tabs and its chosen page shown - or it and every page of it hidden.
    pub fn show_tabs_db_tabs(&self, on: bool) {
        phai_ui::ctl::Control::set_visible(self.db_tabs, on)
    }

    /// field_tabs and its chosen page shown - or it and every page of it hidden.
    pub fn show_tabs_field_tabs(&self, on: bool) {
        phai_ui::ctl::Control::set_visible(self.field_tabs, on)
    }

    fn make<E: MainWindowEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: MainWindowEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("MainWindow", t("สต\u{e39}ด\u{e34}โอฐานข\u{e49}อม\u{e39}ลไผ\u{e48} · Phai DB Studio"), (1000, 620), main);
        form::stack_when_narrow(area);
        let status = form::control(area, "statusbar", "status", "", t("Ready"), Place { x: 0, y: 0, w: 0, h: 26, anchor: "", dock: "bottom", within: (1000, 620), phone: "read" });
        let explorer_menu = HWND::default();
        let db_table_menu = HWND::default();
        let browse_menu = HWND::default();
        let panes = form::control(area, "split", "panes", "", "", Place { x: 0, y: 0, w: 1000, h: 560, anchor: "", dock: "fill", within: (1000, 620), phone: "read" });
        form::set_split(panes, true, 280, &["explorer_head", "explorer_title", "explorer_line", "explorer"], &["details_head", "details_title", "details_info", "details_line", "detail_tabs", "filter", "browse", "s_add_column", "s_remove_column", "s_up", "s_down", "s_execute", "s_cancel", "s_status", "fields", "indexes_label", "s_add_index", "s_remove_index", "indexes", "fkeys_label", "s_add_fkey", "s_remove_fkey", "fkeys", "s_sql_label", "s_sql", "sql_title", "sql", "sql_fields_label", "sql_fields", "sql_put_fields", "sql_select_all", "sql_select", "sql_insert", "sql_update", "sql_delete", "sql_clear", "sql_format", "run_sql", "sql_plan", "sql_history", "sql_result", "sql_sets", "sql_as_text", "sql_results", "sql_text", "sql_messages_label", "sql_messages", "search_intro", "search_form", "run_search", "clear_search", "search_result", "search_results", "insert_form", "insert_row", "insert_again", "insert_result", "export_intro", "export_as_sql", "export_as_csv", "export_go", "export_result", "import_intro", "import_csv", "import_sql", "import_result", "rename_label", "rename_to", "rename_go", "copy_label", "copy_to", "copy_rows", "copy_go", "maintenance_label", "check_db", "vacuum_db", "empty_table", "drop_table_button", "operations_result", "db_tabs", "db_new_table", "db_tables_hint", "db_tables", "db_sql", "db_run_sql", "db_sql_plan", "db_sql_history", "db_sql_result", "db_sql_sets", "db_sql_as_text", "db_sql_results", "db_sql_text", "db_sql_messages_label", "db_sql_messages", "db_export_intro", "db_export", "db_export_result", "db_import_intro", "db_import", "db_import_result", "db_mysql_intro", "db_import_mysql", "db_convert_mysql", "users_note", "add_user", "edit_user", "drop_user", "users", "enc_state", "enc_note", "enc_key_label", "enc_key", "enc_again_label", "enc_again", "enc_go", "enc_remove", "enc_slots", "enc_result", "db_check", "db_vacuum", "db_keys", "db_operations_result", "field_tabs", "fc_name_label", "fc_name", "fc_type_label", "fc_type", "fc_default_label", "fc_default", "fc_null", "fc_pk", "fc_auto", "fc_save", "fc_drop", "fc_result", "fc_sql_label", "fc_sql", "fc_values"]);
        let explorer_head = form::control(area, "panel", "explorer_head", "", "", Place { x: 0, y: 0, w: 276, h: 32, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        let explorer_title = form::control(area, "label", "explorer_title", "pane-title", t("Explorer"), Place { x: 10, y: 7, w: 256, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        let explorer_line = form::control(area, "panel", "explorer_line", "", "", Place { x: 0, y: 32, w: 276, h: 1, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        let explorer = form::control(area, "tree", "explorer", "", "", Place { x: 0, y: 33, w: 276, h: 527, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        phai_ui::tree::set_lines(explorer, &[]);
        let details_head = form::control(area, "panel", "details_head", "", "", Place { x: 284, y: 0, w: 716, h: 32, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        let details_title = form::control(area, "label", "details_title", "pane-title", t("Choose a table on the left"), Place { x: 306, y: 7, w: 400, h: 20, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        let details_info = form::control(area, "label", "details_info", "pane-info", "", Place { x: 712, y: 7, w: 266, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        phai_ui::props::text_align(details_info, "right");
        let details_line = form::control(area, "panel", "details_line", "", "", Place { x: 284, y: 32, w: 716, h: 1, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        let detail_tabs = form::control(area, "tabs", "detail_tabs", "", "", Place { x: 296, y: 36, w: 692, h: 30, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_tabs(detail_tabs, area, &[t("Browse"), t("Structure"), t("SQL"), t("Search"), t("Insert"), t("Export"), t("Import"), t("Operations")]);
        let filter = form::control(area, "edit", "filter", "", "", Place { x: 296, y: 72, w: 692, h: 23, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(filter, "detail_tabs", 0);
        form::set_placeholder(filter, t("Filter rows on this page"));
        let browse = form::control(area, "grid", "browse", "", "", Place { x: 296, y: 102, w: 692, h: 458, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(browse, &[(t(""), 100)]);
        phai_ui::ctl::Grid(browse).set_page_size(25);
        form::set_page(browse, "detail_tabs", 0);
        phai_ui::ctl::TextBox(browse).set_read_only(true);
        let s_add_column = form::control(area, "button", "s_add_column", "", t("Add Column"), Place { x: 296, y: 72, w: 110, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_add_column, "detail_tabs", 1);
        let s_remove_column = form::control(area, "button", "s_remove_column", "", t("Remove Column"), Place { x: 410, y: 72, w: 120, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_remove_column, "detail_tabs", 1);
        let s_up = form::control(area, "button", "s_up", "", t("Move up"), Place { x: 534, y: 72, w: 80, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_up, "detail_tabs", 1);
        let s_down = form::control(area, "button", "s_down", "", t("Move down"), Place { x: 618, y: 72, w: 90, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_down, "detail_tabs", 1);
        let s_execute = form::control(area, "button", "s_execute", "primary", t("Execute"), Place { x: 296, y: 533, w: 80, h: 25, anchor: "left bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_execute, "detail_tabs", 1);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(s_execute), t("Runs the SQL shown above"));
        let s_cancel = form::control(area, "button", "s_cancel", "", t("Cancel"), Place { x: 380, y: 533, w: 72, h: 25, anchor: "left bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_cancel, "detail_tabs", 1);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(s_cancel), t("Throws the changes away: the table as the database has it"));
        let s_status = form::control(area, "label", "s_status", "muted", "", Place { x: 462, y: 536, w: 526, h: 20, anchor: "left bottom right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_status, "detail_tabs", 1);
        let fields = form::control(area, "grid", "fields", "", "", Place { x: 296, y: 102, w: 692, h: 101, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(fields, &[(t("Name"), 160), (t("Data type"), 130), (t("Allow nulls"), 90), (t("Primary key"), 90), (t("Auto number"), 100), (t("Default"), 140)]);
        phai_ui::grid::set_column(fields, 0, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fields, 1, phai_ui::grid::Column { editor: phai_ui::grid::Editor::Combo(vec![]), allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fields, 2, phai_ui::grid::Column { align: phai_ui::grid::Align::Center, editor: phai_ui::grid::Editor::Check, allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fields, 3, phai_ui::grid::Column { align: phai_ui::grid::Align::Center, editor: phai_ui::grid::Editor::Check, allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fields, 4, phai_ui::grid::Column { align: phai_ui::grid::Align::Center, editor: phai_ui::grid::Editor::Check, allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fields, 5, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        form::set_page(fields, "detail_tabs", 1);
        let indexes_label = form::control(area, "label", "indexes_label", "", t("Indexes"), Place { x: 296, y: 217, w: 300, h: 20, anchor: "left bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(indexes_label, 0, true);
        form::set_page(indexes_label, "detail_tabs", 1);
        let s_add_index = form::control(area, "button", "s_add_index", "", t("Add"), Place { x: 822, y: 214, w: 80, h: 25, anchor: "right bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_add_index, "detail_tabs", 1);
        let s_remove_index = form::control(area, "button", "s_remove_index", "", t("Remove"), Place { x: 908, y: 214, w: 80, h: 25, anchor: "right bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_remove_index, "detail_tabs", 1);
        let indexes = form::control(area, "grid", "indexes", "", "", Place { x: 296, y: 245, w: 692, h: 74, anchor: "left bottom right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(indexes, &[(t("Name"), 200), (t("Columns"), 380), (t("Unique"), 80)]);
        phai_ui::grid::set_column(indexes, 0, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(indexes, 1, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(indexes, 2, phai_ui::grid::Column { align: phai_ui::grid::Align::Center, editor: phai_ui::grid::Editor::Check, allow_sort: false, ..phai_ui::grid::Column::new() });
        form::set_page(indexes, "detail_tabs", 1);
        let fkeys_label = form::control(area, "label", "fkeys_label", "", t("Foreign keys"), Place { x: 296, y: 325, w: 300, h: 20, anchor: "left bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(fkeys_label, 0, true);
        form::set_page(fkeys_label, "detail_tabs", 1);
        let s_add_fkey = form::control(area, "button", "s_add_fkey", "", t("Add"), Place { x: 822, y: 322, w: 80, h: 25, anchor: "right bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_add_fkey, "detail_tabs", 1);
        let s_remove_fkey = form::control(area, "button", "s_remove_fkey", "", t("Remove"), Place { x: 908, y: 322, w: 80, h: 25, anchor: "right bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_remove_fkey, "detail_tabs", 1);
        let fkeys = form::control(area, "grid", "fkeys", "", "", Place { x: 296, y: 353, w: 692, h: 74, anchor: "left bottom right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(fkeys, &[(t("Name"), 130), (t("Columns"), 120), (t("References table"), 140), (t("Referenced columns"), 130), (t("On delete"), 95), (t("On update"), 95)]);
        phai_ui::grid::set_column(fkeys, 0, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 1, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 2, phai_ui::grid::Column { editor: phai_ui::grid::Editor::Combo(vec![]), allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 3, phai_ui::grid::Column { allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 4, phai_ui::grid::Column { editor: phai_ui::grid::Editor::Combo(vec!["NO ACTION".to_string(), "RESTRICT".to_string(), "CASCADE".to_string(), "SET NULL".to_string(), "SET DEFAULT".to_string()]), allow_sort: false, ..phai_ui::grid::Column::new() });
        phai_ui::grid::set_column(fkeys, 5, phai_ui::grid::Column { editor: phai_ui::grid::Editor::Combo(vec!["NO ACTION".to_string(), "RESTRICT".to_string(), "CASCADE".to_string(), "SET NULL".to_string(), "SET DEFAULT".to_string()]), allow_sort: false, ..phai_ui::grid::Column::new() });
        form::set_page(fkeys, "detail_tabs", 1);
        let s_sql_label = form::control(area, "label", "s_sql_label", "", t("The SQL it runs"), Place { x: 296, y: 433, w: 300, h: 20, anchor: "left bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(s_sql_label, 0, true);
        form::set_page(s_sql_label, "detail_tabs", 1);
        let s_sql = form::control(area, "textarea", "s_sql", "", "", Place { x: 296, y: 457, w: 692, h: 70, anchor: "left bottom right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(s_sql, "detail_tabs", 1);
        phai_ui::ctl::TextBox(s_sql).set_read_only(true);
        let sql_title = form::control(area, "label", "sql_title", "", t("Run SQL query/queries on the table:"), Place { x: 296, y: 74, w: 516, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(sql_title, 0, true);
        form::set_page(sql_title, "detail_tabs", 2);
        let sql = form::control(area, "textarea", "sql", "", "", Place { x: 296, y: 98, w: 516, h: 150, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        phai_editor::view::attach(sql, ""); phai_editor::view::set_language(sql, phai_editor::syntax::Language::named("sql"));
        form::set_page(sql, "detail_tabs", 2);
        let sql_fields_label = form::control(area, "label", "sql_fields_label", "muted", t("Fields"), Place { x: 820, y: 78, w: 168, h: 18, anchor: "top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_fields_label, "detail_tabs", 2);
        let sql_fields = form::control(area, "listbox", "sql_fields", "", "", Place { x: 820, y: 98, w: 168, h: 150, anchor: "top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_items(sql_fields, &[]);
        form::set_multi(sql_fields);
        form::set_page(sql_fields, "detail_tabs", 2);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(sql_fields), t("Double-click, or choose and <<: the field's name in at the caret"));
        let sql_put_fields = form::control(area, "button", "sql_put_fields", "", t("<<"), Place { x: 820, y: 254, w: 44, h: 25, anchor: "top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_put_fields, "detail_tabs", 2);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(sql_put_fields), t("The chosen fields in at the caret"));
        let sql_select_all = form::control(area, "button", "sql_select_all", "", t("SELECT *"), Place { x: 296, y: 254, w: 76, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_select_all, "detail_tabs", 2);
        let sql_select = form::control(area, "button", "sql_select", "", t("SELECT"), Place { x: 374, y: 254, w: 68, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_select, "detail_tabs", 2);
        let sql_insert = form::control(area, "button", "sql_insert", "", t("INSERT"), Place { x: 444, y: 254, w: 68, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_insert, "detail_tabs", 2);
        let sql_update = form::control(area, "button", "sql_update", "", t("UPDATE"), Place { x: 514, y: 254, w: 72, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_update, "detail_tabs", 2);
        let sql_delete = form::control(area, "button", "sql_delete", "", t("DELETE"), Place { x: 588, y: 254, w: 68, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_delete, "detail_tabs", 2);
        let sql_clear = form::control(area, "button", "sql_clear", "", t("Clear"), Place { x: 668, y: 254, w: 64, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_clear, "detail_tabs", 2);
        let sql_format = form::control(area, "button", "sql_format", "", t("Format"), Place { x: 734, y: 254, w: 68, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_format, "detail_tabs", 2);
        let run_sql = form::control(area, "button", "run_sql", "primary", t("Go"), Place { x: 296, y: 290, w: 75, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(run_sql, "detail_tabs", 2);
        let sql_plan = form::control(area, "button", "sql_plan", "", t("Plan"), Place { x: 376, y: 290, w: 70, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_plan, "detail_tabs", 2);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(sql_plan), t("The plan the database chooses for the query, without running it (Ctrl+L)"));
        let sql_history = form::control(area, "button", "sql_history", "", t("History..."), Place { x: 452, y: 290, w: 86, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_history, "detail_tabs", 2);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(sql_history), t("The queries run before: find one, use it again"));
        let sql_result = form::control(area, "label", "sql_result", "muted", "", Place { x: 546, y: 293, w: 152, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_result, "detail_tabs", 2);
        let sql_sets = form::control(area, "combo", "sql_sets", "", "", Place { x: 708, y: 290, w: 152, h: 25, anchor: "top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_items(sql_sets, &[]);
        form::set_page(sql_sets, "detail_tabs", 2);
        let sql_as_text = form::control(area, "checkbox", "sql_as_text", "", t("As text"), Place { x: 868, y: 292, w: 120, h: 22, anchor: "top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_as_text, "detail_tabs", 2);
        let sql_results = form::control(area, "grid", "sql_results", "", "", Place { x: 296, y: 322, w: 692, h: 148, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(sql_results, &[(t("Result"), 200)]);
        form::set_page(sql_results, "detail_tabs", 2);
        phai_ui::ctl::TextBox(sql_results).set_read_only(true);
        let sql_text = form::control(area, "textarea", "sql_text", "", "", Place { x: 296, y: 322, w: 692, h: 148, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        phai_ui::props::word_wrap(sql_text, false);
        form::set_page(sql_text, "detail_tabs", 2);
        phai_ui::ctl::TextBox(sql_text).set_read_only(true);
        phai_ui::ctl::Control::set_visible(phai_ui::ctl::Label(sql_text), false);
        let sql_messages_label = form::control(area, "label", "sql_messages_label", "", t("Messages"), Place { x: 296, y: 474, w: 200, h: 20, anchor: "left bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(sql_messages_label, 0, true);
        form::set_page(sql_messages_label, "detail_tabs", 2);
        let sql_messages = form::control(area, "textarea", "sql_messages", "", "", Place { x: 296, y: 496, w: 692, h: 64, anchor: "left bottom right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(sql_messages, "detail_tabs", 2);
        phai_ui::ctl::TextBox(sql_messages).set_read_only(true);
        let search_intro = form::control(area, "label", "search_intro", "muted", t("Type a value beside a column, then Search: text finds rows containing it, a number rows equal to it. Operator offers > < BETWEEN IS NULL."), Place { x: 296, y: 74, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(search_intro, "detail_tabs", 3);
        let search_form = form::control(area, "grid", "search_form", "", "", Place { x: 296, y: 98, w: 692, h: 180, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(search_form, &[(t("Column"), 180), (t("Type"), 120), (t("Operator"), 130), (t("Value"), 260)]);
        form::set_page(search_form, "detail_tabs", 3);
        let run_search = form::control(area, "button", "run_search", "primary", t("Search"), Place { x: 296, y: 284, w: 75, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(run_search, "detail_tabs", 3);
        let clear_search = form::control(area, "button", "clear_search", "", t("Clear"), Place { x: 376, y: 284, w: 75, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(clear_search, "detail_tabs", 3);
        let search_result = form::control(area, "label", "search_result", "muted", "", Place { x: 460, y: 287, w: 528, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(search_result, "detail_tabs", 3);
        let search_results = form::control(area, "grid", "search_results", "", "", Place { x: 296, y: 316, w: 692, h: 244, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(search_results, &[(t(""), 100)]);
        form::set_page(search_results, "detail_tabs", 3);
        phai_ui::ctl::TextBox(search_results).set_read_only(true);
        let insert_form = form::control(area, "grid", "insert_form", "", "", Place { x: 296, y: 72, w: 692, h: 300, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(insert_form, &[(t("Column"), 180), (t("Type"), 120), (t("Null"), 60), (t("Value"), 330)]);
        form::set_page(insert_form, "detail_tabs", 4);
        let insert_row = form::control(area, "button", "insert_row", "primary", t("Go"), Place { x: 296, y: 378, w: 75, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(insert_row, "detail_tabs", 4);
        let insert_again = form::control(area, "checkbox", "insert_again", "", t("Then insert another row"), Place { x: 380, y: 380, w: 220, h: 23, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(insert_again, "detail_tabs", 4);
        let insert_result = form::control(area, "label", "insert_result", "muted", "", Place { x: 606, y: 381, w: 382, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(insert_result, "detail_tabs", 4);
        let export_intro = form::control(area, "label", "export_intro", "", t("Export the table - or, with a database chosen, the whole database."), Place { x: 296, y: 76, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(export_intro, "detail_tabs", 5);
        let export_as_sql = form::control(area, "radio", "export_as_sql", "", t("SQL (makes it again: CREATE and INSERT)"), Place { x: 296, y: 108, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_radio_group(export_as_sql, "MainWindow", 1);
        form::set_checked(export_as_sql, true);
        form::set_page(export_as_sql, "detail_tabs", 5);
        let export_as_csv = form::control(area, "radio", "export_as_csv", "", t("CSV (the rows, for Excel)"), Place { x: 296, y: 134, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_radio_group(export_as_csv, "MainWindow", 1);
        form::set_page(export_as_csv, "detail_tabs", 5);
        let export_go = form::control(area, "button", "export_go", "primary", t("Export"), Place { x: 296, y: 172, w: 75, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(export_go, "detail_tabs", 5);
        let export_result = form::control(area, "label", "export_result", "muted", "", Place { x: 380, y: 175, w: 608, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(export_result, "detail_tabs", 5);
        let import_intro = form::control(area, "label", "import_intro", "", t("A CSV whose first line names the columns goes into this table; a SQL file runs on the database."), Place { x: 296, y: 76, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(import_intro, "detail_tabs", 6);
        let import_csv = form::control(area, "button", "import_csv", "", t("Import a CSV..."), Place { x: 296, y: 108, w: 150, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(import_csv, "detail_tabs", 6);
        let import_sql = form::control(area, "button", "import_sql", "", t("Run a SQL File..."), Place { x: 452, y: 108, w: 150, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(import_sql, "detail_tabs", 6);
        let import_result = form::control(area, "label", "import_result", "muted", "", Place { x: 296, y: 144, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(import_result, "detail_tabs", 6);
        let rename_label = form::control(area, "label", "rename_label", "", t("Rename table to"), Place { x: 296, y: 78, w: 160, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(rename_label, "detail_tabs", 7);
        let rename_to = form::control(area, "edit", "rename_to", "", "", Place { x: 464, y: 76, w: 240, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(rename_to, "detail_tabs", 7);
        let rename_go = form::control(area, "button", "rename_go", "", t("Rename"), Place { x: 710, y: 75, w: 75, h: 25, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(rename_go, "detail_tabs", 7);
        let copy_label = form::control(area, "label", "copy_label", "", t("Copy table to"), Place { x: 296, y: 112, w: 160, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(copy_label, "detail_tabs", 7);
        let copy_to = form::control(area, "edit", "copy_to", "", "", Place { x: 464, y: 110, w: 240, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(copy_to, "detail_tabs", 7);
        let copy_rows = form::control(area, "checkbox", "copy_rows", "", t("With its rows"), Place { x: 710, y: 110, w: 140, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_checked(copy_rows, true);
        form::set_page(copy_rows, "detail_tabs", 7);
        let copy_go = form::control(area, "button", "copy_go", "", t("Copy"), Place { x: 856, y: 109, w: 75, h: 25, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(copy_go, "detail_tabs", 7);
        let maintenance_label = form::control(area, "label", "maintenance_label", "", t("Maintenance"), Place { x: 296, y: 154, w: 300, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(maintenance_label, 0, true);
        form::set_page(maintenance_label, "detail_tabs", 7);
        let check_db = form::control(area, "button", "check_db", "", t("Check"), Place { x: 296, y: 178, w: 130, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(check_db, "detail_tabs", 7);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(check_db), t("PRAGMA integrity_check"));
        let vacuum_db = form::control(area, "button", "vacuum_db", "", t("Optimize"), Place { x: 432, y: 178, w: 130, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(vacuum_db, "detail_tabs", 7);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(vacuum_db), t("VACUUM: the file written again, without its free pages"));
        let empty_table = form::control(area, "button", "empty_table", "", t("Empty the Table..."), Place { x: 568, y: 178, w: 130, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(empty_table, "detail_tabs", 7);
        let drop_table_button = form::control(area, "button", "drop_table_button", "", t("Delete the Table..."), Place { x: 704, y: 178, w: 130, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(drop_table_button, "detail_tabs", 7);
        let operations_result = form::control(area, "label", "operations_result", "muted", "", Place { x: 296, y: 214, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(operations_result, "detail_tabs", 7);
        let db_tabs = form::control(area, "tabs", "db_tabs", "", "", Place { x: 296, y: 36, w: 692, h: 30, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_tabs(db_tabs, area, &[t("Structure"), t("SQL"), t("Export"), t("Import"), t("Users"), t("Encryption"), t("Operations")]);
        phai_ui::ctl::Control::set_visible(phai_ui::ctl::Label(db_tabs), false);
        let db_new_table = form::control(area, "button", "db_new_table", "primary", t("New Table..."), Place { x: 296, y: 72, w: 110, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_new_table, "db_tabs", 0);
        let db_tables_hint = form::control(area, "label", "db_tables_hint", "muted", t("Double-click a table to open it; right-click for more."), Place { x: 416, y: 75, w: 572, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_tables_hint, "db_tabs", 0);
        let db_tables = form::control(area, "grid", "db_tables", "", "", Place { x: 296, y: 102, w: 692, h: 458, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(db_tables, &[(t("Table"), 220), (t("Kind"), 80), (t("Rows"), 100), (t("Fields"), 70), (t("Indexes"), 70)]);
        form::set_page(db_tables, "db_tabs", 0);
        phai_ui::ctl::TextBox(db_tables).set_read_only(true);
        let db_sql = form::control(area, "textarea", "db_sql", "", "", Place { x: 296, y: 72, w: 692, h: 140, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        phai_editor::view::attach(db_sql, ""); phai_editor::view::set_language(db_sql, phai_editor::syntax::Language::named("sql"));
        form::set_page(db_sql, "db_tabs", 1);
        let db_run_sql = form::control(area, "button", "db_run_sql", "primary", t("Go"), Place { x: 296, y: 218, w: 75, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_run_sql, "db_tabs", 1);
        let db_sql_plan = form::control(area, "button", "db_sql_plan", "", t("Plan"), Place { x: 376, y: 218, w: 70, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_sql_plan, "db_tabs", 1);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(db_sql_plan), t("The plan the database chooses for the query, without running it (Ctrl+L)"));
        let db_sql_history = form::control(area, "button", "db_sql_history", "", t("History..."), Place { x: 452, y: 218, w: 86, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_sql_history, "db_tabs", 1);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(db_sql_history), t("The queries run before: find one, use it again"));
        let db_sql_result = form::control(area, "label", "db_sql_result", "muted", "", Place { x: 546, y: 221, w: 152, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_sql_result, "db_tabs", 1);
        let db_sql_sets = form::control(area, "combo", "db_sql_sets", "", "", Place { x: 708, y: 218, w: 152, h: 25, anchor: "top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_items(db_sql_sets, &[]);
        form::set_page(db_sql_sets, "db_tabs", 1);
        let db_sql_as_text = form::control(area, "checkbox", "db_sql_as_text", "", t("As text"), Place { x: 868, y: 220, w: 120, h: 22, anchor: "top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_sql_as_text, "db_tabs", 1);
        let db_sql_results = form::control(area, "grid", "db_sql_results", "", "", Place { x: 296, y: 250, w: 692, h: 220, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(db_sql_results, &[(t("Result"), 200)]);
        form::set_page(db_sql_results, "db_tabs", 1);
        phai_ui::ctl::TextBox(db_sql_results).set_read_only(true);
        let db_sql_text = form::control(area, "textarea", "db_sql_text", "", "", Place { x: 296, y: 250, w: 692, h: 220, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        phai_ui::props::word_wrap(db_sql_text, false);
        form::set_page(db_sql_text, "db_tabs", 1);
        phai_ui::ctl::TextBox(db_sql_text).set_read_only(true);
        phai_ui::ctl::Control::set_visible(phai_ui::ctl::Label(db_sql_text), false);
        let db_sql_messages_label = form::control(area, "label", "db_sql_messages_label", "", t("Messages"), Place { x: 296, y: 474, w: 200, h: 20, anchor: "left bottom", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(db_sql_messages_label, 0, true);
        form::set_page(db_sql_messages_label, "db_tabs", 1);
        let db_sql_messages = form::control(area, "textarea", "db_sql_messages", "", "", Place { x: 296, y: 496, w: 692, h: 64, anchor: "left bottom right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_sql_messages, "db_tabs", 1);
        phai_ui::ctl::TextBox(db_sql_messages).set_read_only(true);
        let db_export_intro = form::control(area, "label", "db_export_intro", "", t("The whole database as a SQL script that makes it again: its tables, rows, indexes, views and triggers."), Place { x: 296, y: 76, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_export_intro, "db_tabs", 2);
        let db_export = form::control(area, "button", "db_export", "primary", t("Export as SQL..."), Place { x: 296, y: 108, w: 150, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_export, "db_tabs", 2);
        let db_export_result = form::control(area, "label", "db_export_result", "muted", "", Place { x: 296, y: 144, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_export_result, "db_tabs", 2);
        let db_import_intro = form::control(area, "label", "db_import_intro", "", t("A SQL file run on the database - one Export as SQL wrote, or another."), Place { x: 296, y: 76, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_import_intro, "db_tabs", 3);
        let db_import = form::control(area, "button", "db_import", "primary", t("Run a SQL File..."), Place { x: 296, y: 108, w: 150, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_import, "db_tabs", 3);
        let db_import_result = form::control(area, "label", "db_import_result", "muted", "", Place { x: 296, y: 144, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_import_result, "db_tabs", 3);
        let db_mysql_intro = form::control(area, "label", "db_mysql_intro", "", t("A MySQL or MariaDB script (mysqldump, phpMyAdmin): into this Phai SQL file as Phai SQL Server takes it, all of it or nothing; or written as Phai SQL's own SQL."), Place { x: 296, y: 184, w: 692, h: 36, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_mysql_intro, "db_tabs", 3);
        let db_import_mysql = form::control(area, "button", "db_import_mysql", "", t("Import a MySQL Script..."), Place { x: 296, y: 228, w: 180, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_import_mysql, "db_tabs", 3);
        let db_convert_mysql = form::control(area, "button", "db_convert_mysql", "", t("Convert a MySQL Script..."), Place { x: 484, y: 228, w: 180, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_convert_mysql, "db_tabs", 3);
        let users_note = form::control(area, "label", "users_note", "muted", "", Place { x: 296, y: 76, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(users_note, "db_tabs", 4);
        let add_user = form::control(area, "button", "add_user", "", t("Add User..."), Place { x: 296, y: 102, w: 120, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(add_user, "db_tabs", 4);
        let edit_user = form::control(area, "button", "edit_user", "", t("Edit..."), Place { x: 422, y: 102, w: 120, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(edit_user, "db_tabs", 4);
        let drop_user = form::control(area, "button", "drop_user", "", t("Remove..."), Place { x: 548, y: 102, w: 120, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(drop_user, "db_tabs", 4);
        let users = form::control(area, "grid", "users", "", "", Place { x: 296, y: 134, w: 692, h: 426, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(users, &[(t("User"), 180), (t("Connects from"), 200), (t("Rights"), 320)]);
        form::set_page(users, "db_tabs", 4);
        phai_ui::ctl::TextBox(users).set_read_only(true);
        let enc_state = form::control(area, "label", "enc_state", "", "", Place { x: 296, y: 78, w: 692, h: 22, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(enc_state, 0, true);
        form::set_page(enc_state, "db_tabs", 5);
        let enc_note = form::control(area, "label", "enc_note", "muted", t("AES-256 as SQLCipher 4 encrypts: the file opens in SQLCipher with the same key. Without the key, nobody reads it - keep it safe."), Place { x: 296, y: 104, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(enc_note, "db_tabs", 5);
        let enc_key_label = form::control(area, "label", "enc_key_label", "", t("New key"), Place { x: 296, y: 142, w: 130, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(enc_key_label, "db_tabs", 5);
        let enc_key = form::control(area, "edit", "enc_key", "", "", Place { x: 432, y: 140, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_password(enc_key);
        form::set_page(enc_key, "db_tabs", 5);
        let enc_again_label = form::control(area, "label", "enc_again_label", "", t("New key again"), Place { x: 296, y: 172, w: 130, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(enc_again_label, "db_tabs", 5);
        let enc_again = form::control(area, "edit", "enc_again", "", "", Place { x: 432, y: 170, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_password(enc_again);
        form::set_page(enc_again, "db_tabs", 5);
        let enc_go = form::control(area, "button", "enc_go", "primary", t("Encrypt"), Place { x: 432, y: 202, w: 140, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(enc_go, "db_tabs", 5);
        let enc_remove = form::control(area, "button", "enc_remove", "", t("Remove Encryption..."), Place { x: 578, y: 202, w: 154, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(enc_remove, "db_tabs", 5);
        let enc_slots = form::control(area, "button", "enc_slots", "", t("Key Slots..."), Place { x: 432, y: 236, w: 140, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(enc_slots, "db_tabs", 5);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(enc_slots), t("A key for each person, a recovery key"));
        let enc_result = form::control(area, "label", "enc_result", "muted", "", Place { x: 296, y: 272, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(enc_result, "db_tabs", 5);
        let db_check = form::control(area, "button", "db_check", "", t("Check"), Place { x: 296, y: 76, w: 130, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_check, "db_tabs", 6);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(db_check), t("PRAGMA integrity_check"));
        let db_vacuum = form::control(area, "button", "db_vacuum", "", t("Optimize"), Place { x: 432, y: 76, w: 130, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_vacuum, "db_tabs", 6);
        phai_ui::ctl::Control::set_tooltip(phai_ui::ctl::Label(db_vacuum), t("VACUUM: the file written again, without its free pages"));
        let db_keys = form::control(area, "button", "db_keys", "", t("Key Slots..."), Place { x: 568, y: 76, w: 130, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_keys, "db_tabs", 6);
        let db_operations_result = form::control(area, "label", "db_operations_result", "muted", "", Place { x: 296, y: 112, w: 692, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(db_operations_result, "db_tabs", 6);
        let field_tabs = form::control(area, "tabs", "field_tabs", "", "", Place { x: 296, y: 36, w: 692, h: 30, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_tabs(field_tabs, area, &[t("Change"), t("Values")]);
        phai_ui::ctl::Control::set_visible(phai_ui::ctl::Label(field_tabs), false);
        let fc_name_label = form::control(area, "label", "fc_name_label", "", t("Name"), Place { x: 308, y: 84, w: 130, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_name_label, "field_tabs", 0);
        let fc_name = form::control(area, "edit", "fc_name", "", "", Place { x: 446, y: 82, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_name, "field_tabs", 0);
        let fc_type_label = form::control(area, "label", "fc_type_label", "", t("Type"), Place { x: 308, y: 116, w: 130, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_type_label, "field_tabs", 0);
        let fc_type = form::control(area, "combo", "fc_type", "", "", Place { x: 446, y: 114, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_items(fc_type, &[]);
        form::set_page(fc_type, "field_tabs", 0);
        let fc_default_label = form::control(area, "label", "fc_default_label", "", t("Default"), Place { x: 308, y: 148, w: 130, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_default_label, "field_tabs", 0);
        let fc_default = form::control(area, "edit", "fc_default", "", "", Place { x: 446, y: 146, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_default, "field_tabs", 0);
        form::set_placeholder(fc_default, t("None"));
        let fc_null = form::control(area, "checkbox", "fc_null", "", t("Allow nulls (NULL)"), Place { x: 446, y: 178, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_null, "field_tabs", 0);
        let fc_pk = form::control(area, "checkbox", "fc_pk", "", t("Primary key"), Place { x: 446, y: 204, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_pk, "field_tabs", 0);
        let fc_auto = form::control(area, "checkbox", "fc_auto", "", t("Auto number (AUTO_INCREMENT)"), Place { x: 446, y: 230, w: 300, h: 23, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_auto, "field_tabs", 0);
        let fc_save = form::control(area, "button", "fc_save", "primary", t("Save"), Place { x: 446, y: 266, w: 90, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_save, "field_tabs", 0);
        let fc_drop = form::control(area, "button", "fc_drop", "", t("Drop Column..."), Place { x: 542, y: 266, w: 120, h: 25, anchor: "left top", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_drop, "field_tabs", 0);
        let fc_result = form::control(area, "label", "fc_result", "muted", "", Place { x: 670, y: 269, w: 318, h: 20, anchor: "left top right", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_result, "field_tabs", 0);
        let fc_sql_label = form::control(area, "label", "fc_sql_label", "", t("The SQL it runs"), Place { x: 308, y: 306, w: 300, h: 20, anchor: "", dock: "none", within: (1000, 620), phone: "read" });
        form::set_font(fc_sql_label, 0, true);
        form::set_page(fc_sql_label, "field_tabs", 0);
        let fc_sql = form::control(area, "textarea", "fc_sql", "", "", Place { x: 296, y: 330, w: 692, h: 230, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_page(fc_sql, "field_tabs", 0);
        phai_ui::ctl::TextBox(fc_sql).set_read_only(true);
        let fc_values = form::control(area, "grid", "fc_values", "", "", Place { x: 296, y: 72, w: 692, h: 488, anchor: "all", dock: "none", within: (1000, 620), phone: "read" });
        form::set_columns(fc_values, &[(t("Value"), 360), (t("Rows"), 100)]);
        phai_ui::ctl::Grid(fc_values).set_page_size(25);
        form::set_page(fc_values, "field_tabs", 1);
        phai_ui::ctl::TextBox(fc_values).set_read_only(true);
        let me: Me<E> = Rc::new(OnceCell::new());
        let menus = vec![phai_ui::menu::Menu { label: t("&File"), items: vec![phai_ui::menu::Item { id: "add_connection", label: t("Add Connection..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "open_connection", label: t("Connect"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "close_connection", label: t("Disconnect"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "remove_connection", label: t("Remove Connection"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "key_slots", label: t("Key Slots..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "new_query", label: t("New Query"), key: "Ctrl+N", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "run_sql_file", label: t("Run SQL File..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "export_sql", label: t("Export as SQL..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "back_up", label: t("Back Up..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "restore_database", label: t("Restore..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "exit", label: t("Exit"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }, phai_ui::menu::Menu { label: t("&Edit"), items: vec![phai_ui::menu::Item { id: "comment", label: t("Comment Selection"), key: "Ctrl+K, Ctrl+C", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "uncomment", label: t("Uncomment Selection"), key: "Ctrl+K, Ctrl+U", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "upper", label: t("Make Uppercase"), key: "Ctrl+Shift+U", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "lower", label: t("Make Lowercase"), key: "Ctrl+Shift+L", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }, phai_ui::menu::Menu { label: t("&Table"), items: vec![phai_ui::menu::Item { id: "new_table", label: t("New Table..."), key: "Ctrl+T", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "design_table", label: t("Structure"), key: "Ctrl+D", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "edit_rows", label: t("Edit Rows"), key: "Ctrl+E", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "select_rows", label: t("Select Top 1000 Rows"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "display_plan", label: t("Display Plan"), key: "Ctrl+L", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "drop_table", label: t("Delete Table..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }, phai_ui::menu::Menu { label: t("&View"), items: vec![phai_ui::menu::Item { id: "object_explorer", label: t("Object Explorer"), key: "F8", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "database_diagram", label: t("Database Diagram"), key: "Ctrl+G", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "refresh", label: t("Refresh"), key: "F5", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }, phai_ui::menu::Menu { label: t("T&ools"), items: vec![phai_ui::menu::Item { id: "options", label: t("Options..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }, phai_ui::menu::Menu { label: t("&Help"), items: vec![phai_ui::menu::Item { id: "sql_lessons", label: t("SQL Lessons"), key: "F1", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "check_updates", label: t("Check for Updates..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "licence", label: t("Licence"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "about", label: t("About Phai DB Studio"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }];
        phai_ui::menu::shortcuts(hwnd, &menus, chosen(&me));
        phai_ui::menu::menu_bar(hwnd, menus, chosen(&me));
        let toolbar = phai_ui::menu::toolbar(hwnd, area, vec![phai_ui::menu::Tool { id: "add_connection", label: t("Connect"), glyph: 59163, toggle: false }, phai_ui::menu::Tool { id: "new_query", label: t("SQL Query"), glyph: 59715, toggle: false }, phai_ui::menu::Tool { id: "new_table", label: t("New Table"), glyph: 59152, toggle: false }, phai_ui::menu::Tool { id: "edit_rows", label: t("Edit Rows"), glyph: 59564, toggle: false }, phai_ui::menu::Tool { id: "database_diagram", label: t("Diagram"), glyph: 59575, toggle: false }, phai_ui::menu::Tool { id: "refresh", label: t("Refresh"), glyph: 59180, toggle: false }], 34, chosen(&me));
        let ui = MainWindowUi {
            hwnd,
            area,
            toolbar,
            status: phai_ui::ctl::StatusBar(status),
            explorer_menu: phai_ui::ctl::ContextMenu(explorer_menu),
            db_table_menu: phai_ui::ctl::ContextMenu(db_table_menu),
            browse_menu: phai_ui::ctl::ContextMenu(browse_menu),
            panes: phai_ui::ctl::SplitContainer(panes),
            explorer_head: phai_ui::ctl::Panel(explorer_head),
            explorer_title: phai_ui::ctl::Label(explorer_title),
            explorer_line: phai_ui::ctl::Panel(explorer_line),
            explorer: phai_ui::ctl::TreeView(explorer),
            details_head: phai_ui::ctl::Panel(details_head),
            details_title: phai_ui::ctl::Label(details_title),
            details_info: phai_ui::ctl::Label(details_info),
            details_line: phai_ui::ctl::Panel(details_line),
            detail_tabs: phai_ui::ctl::TabControl(detail_tabs),
            filter: phai_ui::ctl::TextBox(filter),
            browse: phai_ui::ctl::Grid(browse),
            s_add_column: phai_ui::ctl::Button(s_add_column),
            s_remove_column: phai_ui::ctl::Button(s_remove_column),
            s_up: phai_ui::ctl::Button(s_up),
            s_down: phai_ui::ctl::Button(s_down),
            s_execute: phai_ui::ctl::Button(s_execute),
            s_cancel: phai_ui::ctl::Button(s_cancel),
            s_status: phai_ui::ctl::Label(s_status),
            fields: phai_ui::ctl::Grid(fields),
            indexes_label: phai_ui::ctl::Label(indexes_label),
            s_add_index: phai_ui::ctl::Button(s_add_index),
            s_remove_index: phai_ui::ctl::Button(s_remove_index),
            indexes: phai_ui::ctl::Grid(indexes),
            fkeys_label: phai_ui::ctl::Label(fkeys_label),
            s_add_fkey: phai_ui::ctl::Button(s_add_fkey),
            s_remove_fkey: phai_ui::ctl::Button(s_remove_fkey),
            fkeys: phai_ui::ctl::Grid(fkeys),
            s_sql_label: phai_ui::ctl::Label(s_sql_label),
            s_sql: phai_ui::ctl::TextBox(s_sql),
            sql_title: phai_ui::ctl::Label(sql_title),
            sql: phai_ui::ctl::TextBox(sql),
            sql_fields_label: phai_ui::ctl::Label(sql_fields_label),
            sql_fields: phai_ui::ctl::ListBox(sql_fields),
            sql_put_fields: phai_ui::ctl::Button(sql_put_fields),
            sql_select_all: phai_ui::ctl::Button(sql_select_all),
            sql_select: phai_ui::ctl::Button(sql_select),
            sql_insert: phai_ui::ctl::Button(sql_insert),
            sql_update: phai_ui::ctl::Button(sql_update),
            sql_delete: phai_ui::ctl::Button(sql_delete),
            sql_clear: phai_ui::ctl::Button(sql_clear),
            sql_format: phai_ui::ctl::Button(sql_format),
            run_sql: phai_ui::ctl::Button(run_sql),
            sql_plan: phai_ui::ctl::Button(sql_plan),
            sql_history: phai_ui::ctl::Button(sql_history),
            sql_result: phai_ui::ctl::Label(sql_result),
            sql_sets: phai_ui::ctl::ComboBox(sql_sets),
            sql_as_text: phai_ui::ctl::CheckBox(sql_as_text),
            sql_results: phai_ui::ctl::Grid(sql_results),
            sql_text: phai_ui::ctl::TextBox(sql_text),
            sql_messages_label: phai_ui::ctl::Label(sql_messages_label),
            sql_messages: phai_ui::ctl::TextBox(sql_messages),
            search_intro: phai_ui::ctl::Label(search_intro),
            search_form: phai_ui::ctl::Grid(search_form),
            run_search: phai_ui::ctl::Button(run_search),
            clear_search: phai_ui::ctl::Button(clear_search),
            search_result: phai_ui::ctl::Label(search_result),
            search_results: phai_ui::ctl::Grid(search_results),
            insert_form: phai_ui::ctl::Grid(insert_form),
            insert_row: phai_ui::ctl::Button(insert_row),
            insert_again: phai_ui::ctl::CheckBox(insert_again),
            insert_result: phai_ui::ctl::Label(insert_result),
            export_intro: phai_ui::ctl::Label(export_intro),
            export_as_sql: phai_ui::ctl::RadioButton(export_as_sql),
            export_as_csv: phai_ui::ctl::RadioButton(export_as_csv),
            export_go: phai_ui::ctl::Button(export_go),
            export_result: phai_ui::ctl::Label(export_result),
            import_intro: phai_ui::ctl::Label(import_intro),
            import_csv: phai_ui::ctl::Button(import_csv),
            import_sql: phai_ui::ctl::Button(import_sql),
            import_result: phai_ui::ctl::Label(import_result),
            rename_label: phai_ui::ctl::Label(rename_label),
            rename_to: phai_ui::ctl::TextBox(rename_to),
            rename_go: phai_ui::ctl::Button(rename_go),
            copy_label: phai_ui::ctl::Label(copy_label),
            copy_to: phai_ui::ctl::TextBox(copy_to),
            copy_rows: phai_ui::ctl::CheckBox(copy_rows),
            copy_go: phai_ui::ctl::Button(copy_go),
            maintenance_label: phai_ui::ctl::Label(maintenance_label),
            check_db: phai_ui::ctl::Button(check_db),
            vacuum_db: phai_ui::ctl::Button(vacuum_db),
            empty_table: phai_ui::ctl::Button(empty_table),
            drop_table_button: phai_ui::ctl::Button(drop_table_button),
            operations_result: phai_ui::ctl::Label(operations_result),
            db_tabs: phai_ui::ctl::TabControl(db_tabs),
            db_new_table: phai_ui::ctl::Button(db_new_table),
            db_tables_hint: phai_ui::ctl::Label(db_tables_hint),
            db_tables: phai_ui::ctl::Grid(db_tables),
            db_sql: phai_ui::ctl::TextBox(db_sql),
            db_run_sql: phai_ui::ctl::Button(db_run_sql),
            db_sql_plan: phai_ui::ctl::Button(db_sql_plan),
            db_sql_history: phai_ui::ctl::Button(db_sql_history),
            db_sql_result: phai_ui::ctl::Label(db_sql_result),
            db_sql_sets: phai_ui::ctl::ComboBox(db_sql_sets),
            db_sql_as_text: phai_ui::ctl::CheckBox(db_sql_as_text),
            db_sql_results: phai_ui::ctl::Grid(db_sql_results),
            db_sql_text: phai_ui::ctl::TextBox(db_sql_text),
            db_sql_messages_label: phai_ui::ctl::Label(db_sql_messages_label),
            db_sql_messages: phai_ui::ctl::TextBox(db_sql_messages),
            db_export_intro: phai_ui::ctl::Label(db_export_intro),
            db_export: phai_ui::ctl::Button(db_export),
            db_export_result: phai_ui::ctl::Label(db_export_result),
            db_import_intro: phai_ui::ctl::Label(db_import_intro),
            db_import: phai_ui::ctl::Button(db_import),
            db_import_result: phai_ui::ctl::Label(db_import_result),
            db_mysql_intro: phai_ui::ctl::Label(db_mysql_intro),
            db_import_mysql: phai_ui::ctl::Button(db_import_mysql),
            db_convert_mysql: phai_ui::ctl::Button(db_convert_mysql),
            users_note: phai_ui::ctl::Label(users_note),
            add_user: phai_ui::ctl::Button(add_user),
            edit_user: phai_ui::ctl::Button(edit_user),
            drop_user: phai_ui::ctl::Button(drop_user),
            users: phai_ui::ctl::Grid(users),
            enc_state: phai_ui::ctl::Label(enc_state),
            enc_note: phai_ui::ctl::Label(enc_note),
            enc_key_label: phai_ui::ctl::Label(enc_key_label),
            enc_key: phai_ui::ctl::TextBox(enc_key),
            enc_again_label: phai_ui::ctl::Label(enc_again_label),
            enc_again: phai_ui::ctl::TextBox(enc_again),
            enc_go: phai_ui::ctl::Button(enc_go),
            enc_remove: phai_ui::ctl::Button(enc_remove),
            enc_slots: phai_ui::ctl::Button(enc_slots),
            enc_result: phai_ui::ctl::Label(enc_result),
            db_check: phai_ui::ctl::Button(db_check),
            db_vacuum: phai_ui::ctl::Button(db_vacuum),
            db_keys: phai_ui::ctl::Button(db_keys),
            db_operations_result: phai_ui::ctl::Label(db_operations_result),
            field_tabs: phai_ui::ctl::TabControl(field_tabs),
            fc_name_label: phai_ui::ctl::Label(fc_name_label),
            fc_name: phai_ui::ctl::TextBox(fc_name),
            fc_type_label: phai_ui::ctl::Label(fc_type_label),
            fc_type: phai_ui::ctl::ComboBox(fc_type),
            fc_default_label: phai_ui::ctl::Label(fc_default_label),
            fc_default: phai_ui::ctl::TextBox(fc_default),
            fc_null: phai_ui::ctl::CheckBox(fc_null),
            fc_pk: phai_ui::ctl::CheckBox(fc_pk),
            fc_auto: phai_ui::ctl::CheckBox(fc_auto),
            fc_save: phai_ui::ctl::Button(fc_save),
            fc_drop: phai_ui::ctl::Button(fc_drop),
            fc_result: phai_ui::ctl::Label(fc_result),
            fc_sql_label: phai_ui::ctl::Label(fc_sql_label),
            fc_sql: phai_ui::ctl::TextBox(fc_sql),
            fc_values: phai_ui::ctl::Grid(fc_values),
        };
        form::on(ui.panes.hwnd(), "change", call(&me, |e: &mut E, ui: &MainWindowUi| e.panes_moved(ui)));
        form::on(ui.explorer.hwnd(), "change", call(&me, |e: &mut E, ui: &MainWindowUi| e.explorer_selected(ui)));
        form::on(ui.detail_tabs.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.detail_page_changed(ui)));
        form::on(ui.filter.hwnd(), "input", call(&me, |e: &mut E, ui: &MainWindowUi| e.filter_changed(ui)));
        form::on(ui.browse.hwnd(), "page", call(&me, |e: &mut E, ui: &MainWindowUi| e.browse_page_changed(ui)));
        form::on(ui.s_add_column.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_add_column(ui)));
        form::on(ui.s_remove_column.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_remove_column(ui)));
        form::on(ui.s_up.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_up(ui)));
        form::on(ui.s_down.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_down(ui)));
        form::on(ui.s_execute.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_execute_clicked(ui)));
        form::on(ui.s_cancel.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_cancel_clicked(ui)));
        form::on(ui.fields.hwnd(), "input", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_changed(ui)));
        form::on(ui.s_add_index.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_add_index(ui)));
        form::on(ui.s_remove_index.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_remove_index(ui)));
        form::on(ui.indexes.hwnd(), "input", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_changed(ui)));
        form::on(ui.s_add_fkey.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_add_fkey(ui)));
        form::on(ui.s_remove_fkey.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_remove_fkey(ui)));
        form::on(ui.fkeys.hwnd(), "input", call(&me, |e: &mut E, ui: &MainWindowUi| e.structure_changed(ui)));
        form::on(ui.sql_fields.hwnd(), "dblclick", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_field_chosen(ui)));
        form::on(ui.sql_put_fields.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_put_fields_clicked(ui)));
        form::on(ui.sql_select_all.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_select_all_clicked(ui)));
        form::on(ui.sql_select.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_select_clicked(ui)));
        form::on(ui.sql_insert.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_insert_clicked(ui)));
        form::on(ui.sql_update.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_update_clicked(ui)));
        form::on(ui.sql_delete.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_delete_clicked(ui)));
        form::on(ui.sql_clear.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_clear_clicked(ui)));
        form::on(ui.sql_format.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_format_clicked(ui)));
        form::on(ui.run_sql.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.run_sql_clicked(ui)));
        form::on(ui.sql_plan.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_plan_clicked(ui)));
        form::on(ui.sql_history.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_history_clicked(ui)));
        form::on(ui.sql_sets.hwnd(), "change", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_set_chosen(ui)));
        form::on(ui.sql_as_text.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.sql_as_text_clicked(ui)));
        form::on(ui.search_form.hwnd(), "input", call(&me, |e: &mut E, ui: &MainWindowUi| e.search_form_changed(ui)));
        form::on(ui.run_search.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.run_search_clicked(ui)));
        form::on(ui.clear_search.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.clear_search_clicked(ui)));
        form::on(ui.insert_row.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.insert_row_clicked(ui)));
        form::on(ui.export_go.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.export_clicked(ui)));
        form::on(ui.import_csv.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.import_csv_clicked(ui)));
        form::on(ui.import_sql.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.run_sql_file(ui)));
        form::on(ui.rename_go.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.rename_clicked(ui)));
        form::on(ui.copy_go.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.copy_clicked(ui)));
        form::on(ui.check_db.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.check_clicked(ui)));
        form::on(ui.vacuum_db.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.vacuum_clicked(ui)));
        form::on(ui.empty_table.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.empty_clicked(ui)));
        form::on(ui.drop_table_button.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.drop_table(ui)));
        form::on(ui.db_tabs.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.db_page_changed(ui)));
        form::on(ui.db_new_table.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.new_table(ui)));
        form::on(ui.db_tables.hwnd(), "dblclick", call(&me, |e: &mut E, ui: &MainWindowUi| e.open_db_table_clicked(ui)));
        form::on(ui.db_run_sql.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.db_run_sql_clicked(ui)));
        form::on(ui.db_sql_plan.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.db_sql_plan_clicked(ui)));
        form::on(ui.db_sql_history.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.db_sql_history_clicked(ui)));
        form::on(ui.db_sql_sets.hwnd(), "change", call(&me, |e: &mut E, ui: &MainWindowUi| e.db_sql_set_chosen(ui)));
        form::on(ui.db_sql_as_text.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.db_sql_as_text_clicked(ui)));
        form::on(ui.db_export.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.export_sql(ui)));
        form::on(ui.db_import.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.run_sql_file(ui)));
        form::on(ui.db_import_mysql.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.import_mysql_clicked(ui)));
        form::on(ui.db_convert_mysql.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.convert_mysql_clicked(ui)));
        form::on(ui.add_user.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.add_user_clicked(ui)));
        form::on(ui.edit_user.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.edit_user_clicked(ui)));
        form::on(ui.drop_user.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.drop_user_clicked(ui)));
        form::on(ui.enc_go.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.encrypt_clicked(ui)));
        form::on(ui.enc_remove.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.decrypt_clicked(ui)));
        form::on(ui.enc_slots.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.key_slots(ui)));
        form::on(ui.db_check.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.check_clicked(ui)));
        form::on(ui.db_vacuum.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.vacuum_clicked(ui)));
        form::on(ui.db_keys.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.key_slots(ui)));
        form::on(ui.field_tabs.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_page_changed(ui)));
        form::on(ui.fc_name.hwnd(), "input", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_form_changed(ui)));
        form::on(ui.fc_type.hwnd(), "change", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_form_changed(ui)));
        form::on(ui.fc_default.hwnd(), "input", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_form_changed(ui)));
        form::on(ui.fc_null.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_form_changed(ui)));
        form::on(ui.fc_pk.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_form_changed(ui)));
        form::on(ui.fc_auto.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_form_changed(ui)));
        form::on(ui.fc_save.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_save_clicked(ui)));
        form::on(ui.fc_drop.hwnd(), "click", call(&me, |e: &mut E, ui: &MainWindowUi| e.field_drop_clicked(ui)));
        form::on(ui.fc_values.hwnd(), "page", call(&me, |e: &mut E, ui: &MainWindowUi| e.values_page_changed(ui)));
        phai_ui::menu::context_menu(hwnd, ui.explorer.hwnd(), vec![phai_ui::menu::Item { id: "browse_table", label: t("Browse"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "edit_rows", label: t("Edit Rows"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "new_query", label: t("New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "design_table", label: t("Structure"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "new_table", label: t("New Table..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "drop_table", label: t("Delete Table..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "script_table", label: t("Script Table as"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![phai_ui::menu::Item { id: "script_create", label: t("CREATE To New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "script_drop", label: t("DROP To New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "script_drop_create", label: t("DROP And CREATE To New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "script_select", label: t("SELECT To New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "script_insert", label: t("INSERT To New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "script_update", label: t("UPDATE To New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "script_delete", label: t("DELETE To New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }] }, phai_ui::menu::Item { id: "script_part", label: t("Script as CREATE To New Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "drop_part", label: t("Delete..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "database_diagram", label: t("Database Diagram"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "run_sql_file", label: t("Run SQL File..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "export_sql", label: t("Export as SQL..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "back_up", label: t("Back Up..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "restore_database", label: t("Restore..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "key_slots", label: t("Key Slots..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "refresh", label: t("Refresh"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "open_connection", label: t("Connect"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "close_connection", label: t("Disconnect"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "remove_connection", label: t("Remove Connection"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }], call(&me, |e: &mut E, ui: &MainWindowUi| e.explorer_menu_opening(ui)), chosen(&me));
        phai_ui::menu::context_menu(hwnd, ui.browse.hwnd(), vec![phai_ui::menu::Item { id: "edit_rows", label: t("Edit Rows"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "select_rows", label: t("Open in a Query"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "export_page_csv", label: t("Export This Page to CSV..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "refresh", label: t("Refresh"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }], || {}, chosen(&me));
        phai_ui::menu::context_menu(hwnd, ui.db_tables.hwnd(), vec![phai_ui::menu::Item { id: "db_table_browse", label: t("Browse"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "db_table_structure", label: t("Structure"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "db_table_search", label: t("Search"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "db_table_insert", label: t("Insert"), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { separator: true, ..Default::default() }, phai_ui::menu::Item { id: "db_table_empty", label: t("Empty the Table..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }, phai_ui::menu::Item { id: "db_table_drop", label: t("Delete the Table..."), key: "", glyph: 0, checked: false, check_on_click: false, disabled: false, hidden: false, separator: false, items: vec![] }], || {}, chosen(&me));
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
