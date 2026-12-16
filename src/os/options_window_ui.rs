// Made by Phai Studio from options_window.phf for Linux - do not change this file; change the form.
// The same OptionsWindowUi and OptionsWindowEvents as options_window_ui.rs, drawn by Phai (phai_ui::os).

#![allow(dead_code, unused_imports, unused_variables, unused_mut, clippy::all)]

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};
use phai_ui::form::{self, Place};
use phai_ui::text::t;
use phai_ui::win::HWND;

/// Every English sentence this window shows.
pub const TEXTS: &[&str] = &[
    "Options",
    "General",
    "Fonts and Colors",
    "SQL Editor",
    "Query Execution",
    "Query Results",
    "Results to Grid",
    "Results to Text",
    "Commands",
    "Language",
    "English",
    "Thai",
    "Menus and windows change at once; words the program writes as it works change as they are written next.",
    "Color theme:",
    "Use the Windows setting",
    "Light",
    "Dark",
    "Show settings for:",
    "Text Editor",
    "Grid Results",
    "Text Results",
    "Font:",
    "Size:",
    "Sample",
    "AaBbCcXxYyZz 0123 ภาษาไทย",
    "Display items:",
    "Keyword",
    "Type",
    "String",
    "Number",
    "Comment",
    "Accent",
    "Item color:",
    "Choose...",
    "Default",
    "Line numbers",
    "Highlight the matching bracket",
    "Tab size:",
    "Insert spaces",
    "Keep tabs",
    "Rows a result keeps at most (SET ROWCOUNT):",
    "Execution time-out, seconds (0 = none):",
    "The time-out stops a statement on a Phai SQL file. A server's own limits are set on the server.",
    "Default destination for results:",
    "Results to grid",
    "Results to text",
    "Play a sound when a query is done",
    "Include column headers when copying",
    "Output format:",
    "Column aligned",
    "Comma delimited",
    "Tab delimited",
    "Space delimited",
    "Include column headers in the result set",
    "Most characters shown in each column:",
    "Value for Select Top <n> Rows command:",
    "Value for Edit Top <n> Rows command:",
    "Rows on a page of Browse:",
    "Reset All",
    "OK",
    "Cancel",
];

/// The window and every control in it, by the ids the form gives them.
pub struct OptionsWindowUi {
    pub hwnd: HWND,
    area: HWND,
    pub pages: phai_ui::ctl::TreeView,
    pub page_tabs: phai_ui::ctl::TabControl,
    pub heading: phai_ui::ctl::Label,
    pub language_label: phai_ui::ctl::Label,
    pub english: phai_ui::ctl::RadioButton,
    pub thai: phai_ui::ctl::RadioButton,
    pub language_note: phai_ui::ctl::Label,
    pub theme_label: phai_ui::ctl::Label,
    pub theme: phai_ui::ctl::ComboBox,
    pub font_for_label: phai_ui::ctl::Label,
    pub font_for: phai_ui::ctl::ComboBox,
    pub font_name_label: phai_ui::ctl::Label,
    pub font_name: phai_ui::ctl::ComboBox,
    pub font_size_label: phai_ui::ctl::Label,
    pub font_size: phai_ui::ctl::NumericUpDown,
    pub sample_label: phai_ui::ctl::Label,
    pub sample: phai_ui::ctl::Label,
    pub color_items_label: phai_ui::ctl::Label,
    pub color_items: phai_ui::ctl::ListBox,
    pub item_color_label: phai_ui::ctl::Label,
    pub color_swatch: phai_ui::ctl::Label,
    pub color_value: phai_ui::ctl::Label,
    pub choose_color: phai_ui::ctl::Button,
    pub default_color: phai_ui::ctl::Button,
    pub line_numbers: phai_ui::ctl::CheckBox,
    pub braces: phai_ui::ctl::CheckBox,
    pub tab_size_label: phai_ui::ctl::Label,
    pub tab_size: phai_ui::ctl::NumericUpDown,
    pub spaces: phai_ui::ctl::RadioButton,
    pub keep_tabs: phai_ui::ctl::RadioButton,
    pub result_rows_label: phai_ui::ctl::Label,
    pub result_rows: phai_ui::ctl::NumericUpDown,
    pub timeout_label: phai_ui::ctl::Label,
    pub timeout: phai_ui::ctl::NumericUpDown,
    pub timeout_note: phai_ui::ctl::Label,
    pub destination_label: phai_ui::ctl::Label,
    pub destination: phai_ui::ctl::ComboBox,
    pub beep: phai_ui::ctl::CheckBox,
    pub copy_headers: phai_ui::ctl::CheckBox,
    pub text_format_label: phai_ui::ctl::Label,
    pub text_format: phai_ui::ctl::ComboBox,
    pub text_headers: phai_ui::ctl::CheckBox,
    pub text_width_label: phai_ui::ctl::Label,
    pub text_width: phai_ui::ctl::NumericUpDown,
    pub select_top_label: phai_ui::ctl::Label,
    pub select_top: phai_ui::ctl::NumericUpDown,
    pub edit_top_label: phai_ui::ctl::Label,
    pub edit_top: phai_ui::ctl::NumericUpDown,
    pub browse_page_label: phai_ui::ctl::Label,
    pub browse_page: phai_ui::ctl::NumericUpDown,
    pub reset: phai_ui::ctl::Button,
    pub ok: phai_ui::ctl::Button,
    pub cancel: phai_ui::ctl::Button,
}

/// What the window tells the program. Every method does nothing until the program says otherwise.
pub trait OptionsWindowEvents {
    /// The window is made and about to show.
    fn loaded(&mut self, ui: &OptionsWindowUi) {}
    fn page_chosen(&mut self, ui: &OptionsWindowUi) {}
    fn theme_changed(&mut self, ui: &OptionsWindowUi) {}
    fn font_for_changed(&mut self, ui: &OptionsWindowUi) {}
    fn font_changed(&mut self, ui: &OptionsWindowUi) {}
    fn color_item_chosen(&mut self, ui: &OptionsWindowUi) {}
    fn choose_color_clicked(&mut self, ui: &OptionsWindowUi) {}
    fn default_color_clicked(&mut self, ui: &OptionsWindowUi) {}
    fn reset_clicked(&mut self, ui: &OptionsWindowUi) {}
    fn ok_clicked(&mut self, ui: &OptionsWindowUi) {}
    fn cancel_clicked(&mut self, ui: &OptionsWindowUi) {}
}

struct Host<E> {
    ui: OptionsWindowUi,
    events: E,
}

type Me<E> = Rc<OnceCell<Weak<RefCell<Host<E>>>>>;

/// A method of the program's, run when the page says - unless one is running already.
fn call<E: OptionsWindowEvents + 'static>(me: &Me<E>, f: impl Fn(&mut E, &OptionsWindowUi) + 'static) -> impl FnMut() + 'static {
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
fn call_with<E: OptionsWindowEvents + 'static, A>(me: &Me<E>, f: impl Fn(&mut E, &OptionsWindowUi, &A) + 'static) -> impl FnMut(&A) + 'static {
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

impl OptionsWindowUi {
    /// Runs the window until it closes.
    pub fn run<E: OptionsWindowEvents + 'static>(events: E) {
        Self::make(true, events);
        form::run();
    }

    pub fn create<E: OptionsWindowEvents + 'static>(events: E) -> HWND {
        Self::make(true, events)
    }

    /// Shows this window beside `owner` (another window of the program) and returns at once, as `Show()`
    /// in WinForms. Closing it leaves the program running.
    pub fn show<E: OptionsWindowEvents + 'static>(owner: HWND, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(false, events);
        form::show(owner, hwnd, Box::new(host));
        hwnd
    }

    /// Shows this window over `owner` and waits until it is closed, `owner` taking no input meanwhile -
    /// as `ShowDialog()` in WinForms. What it answers: the DialogResult of the button that closed it, or
    /// `Cancel`.
    pub fn show_dialog<E: OptionsWindowEvents + 'static>(owner: HWND, events: E) -> form::DialogResult {
        Self::show_dialog_for(owner, events).0
    }

    /// As [`Self::show_dialog`], `events` given back when the window has closed - to read what was typed
    /// in it, as a WinForms form's fields after `ShowDialog()`.
    pub fn show_dialog_for<E: OptionsWindowEvents + 'static>(owner: HWND, events: E) -> (form::DialogResult, Option<E>) {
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
        form::message_box(self.hwnd, text, &t("Options"), form::MessageBoxButtons::Ok, form::MessageBoxIcon::Information);
    }

    pub fn confirm(&self, text: &str) -> bool {
        form::message_box(self.hwnd, text, &t("Options"), form::MessageBoxButtons::YesNo, form::MessageBoxIcon::Question) == form::DialogResult::Yes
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
    pub fn begin_invoke<E: OptionsWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &OptionsWindowUi) + Send + 'static) -> bool {
        inv.post(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<OptionsWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// As [`Self::begin_invoke`], waiting until `f` has run - WinForms' Invoke.
    pub fn invoke<E: OptionsWindowEvents + 'static>(inv: phai_ui::invoke::Invoker, f: impl FnOnce(&mut E, &OptionsWindowUi) + Send + 'static) {
        inv.send(Box::new(move |e, ui| {
            if let (Some(e), Some(ui)) = (e.downcast_mut::<E>(), ui.downcast_ref::<OptionsWindowUi>()) {
                f(e, ui);
            }
        }))
    }

    /// Every word again in the language now chosen - after `phai_ui::text::set_thai`: the title, the
    /// controls' words, the tabs and the hints (the menus keep theirs until the window opens again).
    pub fn relabel(&self) {
        form::set_title(self.hwnd, t("Options"));
        form::set_tab_names(self.page_tabs.hwnd(), &[t("General"), t("Fonts and Colors"), t("SQL Editor"), t("Query Execution"), t("Query Results"), t("Results to Grid"), t("Results to Text"), t("Commands")]);
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.language_label.hwnd()), t("Language"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.english.hwnd()), t("English"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.thai.hwnd()), t("Thai"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.language_note.hwnd()), t("Menus and windows change at once; words the program writes as it works change as they are written next."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.theme_label.hwnd()), t("Color theme:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.font_for_label.hwnd()), t("Show settings for:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.font_name_label.hwnd()), t("Font:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.font_size_label.hwnd()), t("Size:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sample_label.hwnd()), t("Sample"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.sample.hwnd()), t("AaBbCcXxYyZz 0123 ภาษาไทย"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.color_items_label.hwnd()), t("Display items:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.item_color_label.hwnd()), t("Item color:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.choose_color.hwnd()), t("Choose..."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.default_color.hwnd()), t("Default"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.line_numbers.hwnd()), t("Line numbers"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.braces.hwnd()), t("Highlight the matching bracket"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.tab_size_label.hwnd()), t("Tab size:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.spaces.hwnd()), t("Insert spaces"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.keep_tabs.hwnd()), t("Keep tabs"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.result_rows_label.hwnd()), t("Rows a result keeps at most (SET ROWCOUNT):"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.timeout_label.hwnd()), t("Execution time-out, seconds (0 = none):"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.timeout_note.hwnd()), t("The time-out stops a statement on a Phai SQL file. A server's own limits are set on the server."));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.destination_label.hwnd()), t("Default destination for results:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.beep.hwnd()), t("Play a sound when a query is done"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.copy_headers.hwnd()), t("Include column headers when copying"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.text_format_label.hwnd()), t("Output format:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.text_headers.hwnd()), t("Include column headers in the result set"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.text_width_label.hwnd()), t("Most characters shown in each column:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.select_top_label.hwnd()), t("Value for Select Top <n> Rows command:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.edit_top_label.hwnd()), t("Value for Edit Top <n> Rows command:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.browse_page_label.hwnd()), t("Rows on a page of Browse:"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.reset.hwnd()), t("Reset All"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.ok.hwnd()), t("OK"));
        phai_ui::ctl::Control::set_text(phai_ui::ctl::Label(self.cancel.hwnd()), t("Cancel"));
    }

    /// page_tabs and its chosen page shown - or it and every page of it hidden.
    pub fn show_tabs_page_tabs(&self, on: bool) {
        phai_ui::ctl::Control::set_visible(self.page_tabs, on)
    }

    fn make<E: OptionsWindowEvents + 'static>(main: bool, events: E) -> HWND {
        let (hwnd, host) = Self::make_host(main, events);
        // The window's program lives as long as the program does.
        std::mem::forget(host);
        hwnd
    }

    fn make_host<E: OptionsWindowEvents + 'static>(main: bool, events: E) -> (HWND, Rc<RefCell<Host<E>>>) {
        form::start();
        let (hwnd, area) = form::window("OptionsWindow", t("Options"), (720, 500), main);
        form::stack_when_narrow(area);
        let pages = form::control(area, "tree", "pages", "", "", Place { x: 12, y: 12, w: 200, h: 446, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        phai_ui::tree::set_lines(pages, &[]);
        let page_tabs = form::control(area, "tabs", "page_tabs", "", "", Place { x: 12, y: 466, w: 696, h: 26, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_tabs(page_tabs, area, &[t("General"), t("Fonts and Colors"), t("SQL Editor"), t("Query Execution"), t("Query Results"), t("Results to Grid"), t("Results to Text"), t("Commands")]);
        phai_ui::props::tab_strip(page_tabs, false);
        let heading = form::control(area, "label", "heading", "", "", Place { x: 224, y: 12, w: 484, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_font(heading, 0, true);
        let language_label = form::control(area, "label", "language_label", "", t("Language"), Place { x: 224, y: 48, w: 300, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(language_label, "page_tabs", 0);
        let english = form::control(area, "radio", "english", "", t("English"), Place { x: 240, y: 74, w: 300, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_radio_group(english, "OptionsWindow", 1);
        form::set_page(english, "page_tabs", 0);
        let thai = form::control(area, "radio", "thai", "", t("Thai"), Place { x: 240, y: 100, w: 300, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_radio_group(thai, "OptionsWindow", 1);
        form::set_page(thai, "page_tabs", 0);
        let language_note = form::control(area, "label", "language_note", "muted", t("Menus and windows change at once; words the program writes as it works change as they are written next."), Place { x: 224, y: 134, w: 484, h: 40, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(language_note, "page_tabs", 0);
        let theme_label = form::control(area, "label", "theme_label", "", t("Color theme:"), Place { x: 224, y: 190, w: 140, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(theme_label, "page_tabs", 0);
        let theme = form::control(area, "combo", "theme", "", "", Place { x: 370, y: 188, w: 240, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_items(theme, &[t("Use the Windows setting"), t("Light"), t("Dark")]);
        form::set_page(theme, "page_tabs", 0);
        let font_for_label = form::control(area, "label", "font_for_label", "", t("Show settings for:"), Place { x: 224, y: 48, w: 140, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(font_for_label, "page_tabs", 1);
        let font_for = form::control(area, "combo", "font_for", "", "", Place { x: 370, y: 46, w: 240, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_items(font_for, &[t("Text Editor"), t("Grid Results"), t("Text Results")]);
        form::set_page(font_for, "page_tabs", 1);
        let font_name_label = form::control(area, "label", "font_name_label", "", t("Font:"), Place { x: 224, y: 84, w: 140, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(font_name_label, "page_tabs", 1);
        let font_name = form::control(area, "combo", "font_name", "", "", Place { x: 370, y: 82, w: 240, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_items(font_name, &[]);
        form::set_page(font_name, "page_tabs", 1);
        let font_size_label = form::control(area, "label", "font_size_label", "", t("Size:"), Place { x: 224, y: 118, w: 140, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(font_size_label, "page_tabs", 1);
        let font_size = form::control(area, "number", "font_size", "", "", Place { x: 370, y: 116, w: 60, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_range(font_size, 6, 40);
        phai_ui::ctl::NumericUpDown(font_size).set_value(10);
        form::set_page(font_size, "page_tabs", 1);
        let sample_label = form::control(area, "label", "sample_label", "", t("Sample"), Place { x: 224, y: 156, w: 140, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(sample_label, "page_tabs", 1);
        let sample = form::control(area, "label", "sample", "", t("AaBbCcXxYyZz 0123 ภาษาไทย"), Place { x: 224, y: 180, w: 484, h: 70, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(sample, "page_tabs", 1);
        let color_items_label = form::control(area, "label", "color_items_label", "", t("Display items:"), Place { x: 224, y: 266, w: 200, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(color_items_label, "page_tabs", 1);
        let color_items = form::control(area, "listbox", "color_items", "", "", Place { x: 224, y: 290, w: 200, h: 130, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_items(color_items, &[t("Keyword"), t("Type"), t("String"), t("Number"), t("Comment"), t("Accent")]);
        form::set_page(color_items, "page_tabs", 1);
        let item_color_label = form::control(area, "label", "item_color_label", "", t("Item color:"), Place { x: 440, y: 290, w: 120, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(item_color_label, "page_tabs", 1);
        let color_swatch = form::control(area, "label", "color_swatch", "", "", Place { x: 440, y: 316, w: 60, h: 25, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(color_swatch, "page_tabs", 1);
        let color_value = form::control(area, "label", "color_value", "muted", "", Place { x: 508, y: 318, w: 100, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(color_value, "page_tabs", 1);
        let choose_color = form::control(area, "button", "choose_color", "", t("Choose..."), Place { x: 440, y: 352, w: 100, h: 28, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(choose_color, "page_tabs", 1);
        let default_color = form::control(area, "button", "default_color", "", t("Default"), Place { x: 548, y: 352, w: 100, h: 28, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(default_color, "page_tabs", 1);
        let line_numbers = form::control(area, "checkbox", "line_numbers", "", t("Line numbers"), Place { x: 224, y: 48, w: 400, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(line_numbers, "page_tabs", 2);
        let braces = form::control(area, "checkbox", "braces", "", t("Highlight the matching bracket"), Place { x: 224, y: 76, w: 400, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(braces, "page_tabs", 2);
        let tab_size_label = form::control(area, "label", "tab_size_label", "", t("Tab size:"), Place { x: 224, y: 112, w: 120, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(tab_size_label, "page_tabs", 2);
        let tab_size = form::control(area, "number", "tab_size", "", "", Place { x: 350, y: 110, w: 60, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_range(tab_size, 1, 16);
        phai_ui::ctl::NumericUpDown(tab_size).set_value(4);
        form::set_page(tab_size, "page_tabs", 2);
        let spaces = form::control(area, "radio", "spaces", "", t("Insert spaces"), Place { x: 240, y: 142, w: 300, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_radio_group(spaces, "OptionsWindow", 2);
        form::set_page(spaces, "page_tabs", 2);
        let keep_tabs = form::control(area, "radio", "keep_tabs", "", t("Keep tabs"), Place { x: 240, y: 168, w: 300, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_radio_group(keep_tabs, "OptionsWindow", 2);
        form::set_page(keep_tabs, "page_tabs", 2);
        let result_rows_label = form::control(area, "label", "result_rows_label", "", t("Rows a result keeps at most (SET ROWCOUNT):"), Place { x: 224, y: 48, w: 330, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(result_rows_label, "page_tabs", 3);
        let result_rows = form::control(area, "number", "result_rows", "", "", Place { x: 560, y: 46, w: 100, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_range(result_rows, 1, 1000000);
        phai_ui::ctl::NumericUpDown(result_rows).set_value(1000);
        form::set_page(result_rows, "page_tabs", 3);
        let timeout_label = form::control(area, "label", "timeout_label", "", t("Execution time-out, seconds (0 = none):"), Place { x: 224, y: 82, w: 330, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(timeout_label, "page_tabs", 3);
        let timeout = form::control(area, "number", "timeout", "", "", Place { x: 560, y: 80, w: 100, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_range(timeout, 0, 86400);
        phai_ui::ctl::NumericUpDown(timeout).set_value(0);
        form::set_page(timeout, "page_tabs", 3);
        let timeout_note = form::control(area, "label", "timeout_note", "muted", t("The time-out stops a statement on a Phai SQL file. A server's own limits are set on the server."), Place { x: 224, y: 114, w: 484, h: 40, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(timeout_note, "page_tabs", 3);
        let destination_label = form::control(area, "label", "destination_label", "", t("Default destination for results:"), Place { x: 224, y: 48, w: 220, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(destination_label, "page_tabs", 4);
        let destination = form::control(area, "combo", "destination", "", "", Place { x: 450, y: 46, w: 200, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_items(destination, &[t("Results to grid"), t("Results to text")]);
        form::set_page(destination, "page_tabs", 4);
        let beep = form::control(area, "checkbox", "beep", "", t("Play a sound when a query is done"), Place { x: 224, y: 82, w: 400, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(beep, "page_tabs", 4);
        let copy_headers = form::control(area, "checkbox", "copy_headers", "", t("Include column headers when copying"), Place { x: 224, y: 48, w: 400, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(copy_headers, "page_tabs", 5);
        let text_format_label = form::control(area, "label", "text_format_label", "", t("Output format:"), Place { x: 224, y: 48, w: 220, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(text_format_label, "page_tabs", 6);
        let text_format = form::control(area, "combo", "text_format", "", "", Place { x: 450, y: 46, w: 200, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_items(text_format, &[t("Column aligned"), t("Comma delimited"), t("Tab delimited"), t("Space delimited")]);
        form::set_page(text_format, "page_tabs", 6);
        let text_headers = form::control(area, "checkbox", "text_headers", "", t("Include column headers in the result set"), Place { x: 224, y: 82, w: 400, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(text_headers, "page_tabs", 6);
        let text_width_label = form::control(area, "label", "text_width_label", "", t("Most characters shown in each column:"), Place { x: 224, y: 116, w: 220, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(text_width_label, "page_tabs", 6);
        let text_width = form::control(area, "number", "text_width", "", "", Place { x: 450, y: 114, w: 80, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_range(text_width, 1, 8192);
        phai_ui::ctl::NumericUpDown(text_width).set_value(60);
        form::set_page(text_width, "page_tabs", 6);
        let select_top_label = form::control(area, "label", "select_top_label", "", t("Value for Select Top <n> Rows command:"), Place { x: 224, y: 48, w: 300, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(select_top_label, "page_tabs", 7);
        let select_top = form::control(area, "number", "select_top", "", "", Place { x: 530, y: 46, w: 100, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_range(select_top, 1, 1000000);
        phai_ui::ctl::NumericUpDown(select_top).set_value(1000);
        form::set_page(select_top, "page_tabs", 7);
        let edit_top_label = form::control(area, "label", "edit_top_label", "", t("Value for Edit Top <n> Rows command:"), Place { x: 224, y: 82, w: 300, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(edit_top_label, "page_tabs", 7);
        let edit_top = form::control(area, "number", "edit_top", "", "", Place { x: 530, y: 80, w: 100, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_range(edit_top, 1, 1000000);
        phai_ui::ctl::NumericUpDown(edit_top).set_value(1000);
        form::set_page(edit_top, "page_tabs", 7);
        let browse_page_label = form::control(area, "label", "browse_page_label", "", t("Rows on a page of Browse:"), Place { x: 224, y: 116, w: 300, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_page(browse_page_label, "page_tabs", 7);
        let browse_page = form::control(area, "number", "browse_page", "", "", Place { x: 530, y: 114, w: 100, h: 23, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        form::set_range(browse_page, 5, 1000);
        phai_ui::ctl::NumericUpDown(browse_page).set_value(25);
        form::set_page(browse_page, "page_tabs", 7);
        let reset = form::control(area, "button", "reset", "", t("Reset All"), Place { x: 224, y: 430, w: 100, h: 28, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        let ok = form::control(area, "button", "ok", "primary", t("OK"), Place { x: 540, y: 430, w: 80, h: 28, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        let cancel = form::control(area, "button", "cancel", "", t("Cancel"), Place { x: 628, y: 430, w: 80, h: 28, anchor: "", dock: "none", within: (720, 500), phone: "read" });
        let me: Me<E> = Rc::new(OnceCell::new());
        let ui = OptionsWindowUi {
            hwnd,
            area,
            pages: phai_ui::ctl::TreeView(pages),
            page_tabs: phai_ui::ctl::TabControl(page_tabs),
            heading: phai_ui::ctl::Label(heading),
            language_label: phai_ui::ctl::Label(language_label),
            english: phai_ui::ctl::RadioButton(english),
            thai: phai_ui::ctl::RadioButton(thai),
            language_note: phai_ui::ctl::Label(language_note),
            theme_label: phai_ui::ctl::Label(theme_label),
            theme: phai_ui::ctl::ComboBox(theme),
            font_for_label: phai_ui::ctl::Label(font_for_label),
            font_for: phai_ui::ctl::ComboBox(font_for),
            font_name_label: phai_ui::ctl::Label(font_name_label),
            font_name: phai_ui::ctl::ComboBox(font_name),
            font_size_label: phai_ui::ctl::Label(font_size_label),
            font_size: phai_ui::ctl::NumericUpDown(font_size),
            sample_label: phai_ui::ctl::Label(sample_label),
            sample: phai_ui::ctl::Label(sample),
            color_items_label: phai_ui::ctl::Label(color_items_label),
            color_items: phai_ui::ctl::ListBox(color_items),
            item_color_label: phai_ui::ctl::Label(item_color_label),
            color_swatch: phai_ui::ctl::Label(color_swatch),
            color_value: phai_ui::ctl::Label(color_value),
            choose_color: phai_ui::ctl::Button(choose_color),
            default_color: phai_ui::ctl::Button(default_color),
            line_numbers: phai_ui::ctl::CheckBox(line_numbers),
            braces: phai_ui::ctl::CheckBox(braces),
            tab_size_label: phai_ui::ctl::Label(tab_size_label),
            tab_size: phai_ui::ctl::NumericUpDown(tab_size),
            spaces: phai_ui::ctl::RadioButton(spaces),
            keep_tabs: phai_ui::ctl::RadioButton(keep_tabs),
            result_rows_label: phai_ui::ctl::Label(result_rows_label),
            result_rows: phai_ui::ctl::NumericUpDown(result_rows),
            timeout_label: phai_ui::ctl::Label(timeout_label),
            timeout: phai_ui::ctl::NumericUpDown(timeout),
            timeout_note: phai_ui::ctl::Label(timeout_note),
            destination_label: phai_ui::ctl::Label(destination_label),
            destination: phai_ui::ctl::ComboBox(destination),
            beep: phai_ui::ctl::CheckBox(beep),
            copy_headers: phai_ui::ctl::CheckBox(copy_headers),
            text_format_label: phai_ui::ctl::Label(text_format_label),
            text_format: phai_ui::ctl::ComboBox(text_format),
            text_headers: phai_ui::ctl::CheckBox(text_headers),
            text_width_label: phai_ui::ctl::Label(text_width_label),
            text_width: phai_ui::ctl::NumericUpDown(text_width),
            select_top_label: phai_ui::ctl::Label(select_top_label),
            select_top: phai_ui::ctl::NumericUpDown(select_top),
            edit_top_label: phai_ui::ctl::Label(edit_top_label),
            edit_top: phai_ui::ctl::NumericUpDown(edit_top),
            browse_page_label: phai_ui::ctl::Label(browse_page_label),
            browse_page: phai_ui::ctl::NumericUpDown(browse_page),
            reset: phai_ui::ctl::Button(reset),
            ok: phai_ui::ctl::Button(ok),
            cancel: phai_ui::ctl::Button(cancel),
        };
        form::on(ui.pages.hwnd(), "change", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.page_chosen(ui)));
        form::on(ui.theme.hwnd(), "change", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.theme_changed(ui)));
        form::on(ui.font_for.hwnd(), "change", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.font_for_changed(ui)));
        form::on(ui.font_name.hwnd(), "change", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.font_changed(ui)));
        form::on(ui.font_size.hwnd(), "input", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.font_changed(ui)));
        form::on(ui.color_items.hwnd(), "change", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.color_item_chosen(ui)));
        form::on(ui.choose_color.hwnd(), "click", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.choose_color_clicked(ui)));
        form::on(ui.default_color.hwnd(), "click", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.default_color_clicked(ui)));
        form::on(ui.reset.hwnd(), "click", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.reset_clicked(ui)));
        form::on(ui.ok.hwnd(), "click", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.ok_clicked(ui)));
        form::on(ui.cancel.hwnd(), "click", call(&me, |e: &mut E, ui: &OptionsWindowUi| e.cancel_clicked(ui)));
        let host = Rc::new(RefCell::new(Host { ui, events }));
        let _ = me.set(Rc::downgrade(&host));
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
