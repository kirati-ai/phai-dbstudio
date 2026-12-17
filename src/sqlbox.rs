//! What Edit's commands do to a SQL box (Comment, Uncomment, Upper Case, Lower Case), as SSMS's: the box is
//! Phai Studio's code editor, which does them itself, on Windows and on Linux. A box on Linux that is not one
//! (a text box) has them done here on its words, through its own methods (its words, what is chosen).

use phai_ui::ctl::TextBox;

/// The lines the choice touches (the caret's line when nothing is chosen) commented out with `-- `
/// (`on`), or their `--` taken off.
pub fn comment(b: TextBox, on: bool) {
    #[cfg(not(windows))]
    if !phai_ui::os::own::is_owned(b.hwnd()) {
        let text = b.text();
        let (a, z) = chosen(b, &text);
        let (new, a, z) = comment_lines(&text, a, z, on);
        b.set_text(&new);
        b.select(new[..a].encode_utf16().count(), new[a..z].encode_utf16().count());
        return;
    }
    phai_editor::view::set_comment(b.hwnd(), on);
}

/// The words chosen in upper case (`upper`) or lower case, still chosen.
pub fn change_case(b: TextBox, upper: bool) {
    #[cfg(not(windows))]
    if !phai_ui::os::own::is_owned(b.hwnd()) {
        let words = b.selected_text();
        if words.is_empty() {
            return;
        }
        let start = b.selection_start();
        let changed = if upper { words.to_uppercase() } else { words.to_lowercase() };
        b.paste_text(&changed);
        b.select(start, changed.encode_utf16().count());
        return;
    }
    phai_editor::view::change_case(b.hwnd(), upper);
}

/// The box's choice as bytes of `text`.
#[cfg(not(windows))]
fn chosen(b: TextBox, text: &str) -> (usize, usize) {
    let byte = |units: usize| {
        let mut n = 0;
        for (i, c) in text.char_indices() {
            if n >= units {
                return i;
            }
            n += c.len_utf16();
        }
        text.len()
    };
    let start = b.selection_start();
    (byte(start), byte(start + b.selection_length()))
}

/// `text` with the lines from the one byte `a` is on to the one byte `z` is on (`z` at a line's very start,
/// after a choice of whole lines, leaves that line alone) commented out or not, and the lines' bytes in the
/// new text: from the first's start to the last's end, so the lines stay chosen.
#[cfg_attr(windows, allow(dead_code))]
pub fn comment_lines(text: &str, a: usize, z: usize, on: bool) -> (String, usize, usize) {
    let (a, z) = (a.min(z).min(text.len()), a.max(z).min(text.len()));
    let first = text[..a].rfind('\n').map_or(0, |i| i + 1);
    let z = if z > a && text[..z].ends_with('\n') { z - 1 } else { z };
    let last = text[z..].find('\n').map_or(text.len(), |i| z + i);
    let lines: Vec<String> = text[first..last]
        .split('\n')
        .map(|l| {
            let lead = l.len() - l.trim_start().len();
            let (indent, rest) = l.split_at(lead);
            if on {
                if l.trim().is_empty() {
                    l.to_string()
                } else {
                    format!("{indent}-- {rest}")
                }
            } else if let Some(r) = rest.strip_prefix("--") {
                format!("{indent}{}", r.strip_prefix(' ').unwrap_or(r))
            } else {
                l.to_string()
            }
        })
        .collect();
    let middle = lines.join("\n");
    let out = format!("{}{middle}{}", &text[..first], &text[last..]);
    (out, first, first + middle.len())
}

#[cfg(test)]
mod tests {
    use super::comment_lines;

    #[test]
    fn lines_commented_and_back() {
        let sql = "SELECT 1;\n  SELECT 2;\n\nSELECT 3;";
        // the caret on the second line
        let (c, a, z) = comment_lines(sql, 12, 12, true);
        assert_eq!(c, "SELECT 1;\n  -- SELECT 2;\n\nSELECT 3;");
        assert_eq!(&c[a..z], "  -- SELECT 2;");
        let (back, _, _) = comment_lines(&c, a, z, false);
        assert_eq!(back, sql);
        // every line chosen: the empty one left as it is; a choice ending at a line's start leaves that line
        let (all, a, z) = comment_lines(sql, 0, sql.len(), true);
        assert_eq!(all, "-- SELECT 1;\n  -- SELECT 2;\n\n-- SELECT 3;");
        assert_eq!((a, z), (0, all.len()));
        let (two, _, _) = comment_lines(sql, 0, 10, true);
        assert_eq!(two, "-- SELECT 1;\n  SELECT 2;\n\nSELECT 3;");
        // Thai, a choice past the end, an empty box: nothing breaks
        let (th, _, _) = comment_lines("เลือก 1", 3, 999, true);
        assert_eq!(th, "-- เลือก 1");
        assert_eq!(comment_lines("", 0, 0, true).0, "");
        assert_eq!(comment_lines("--x", 0, 0, false).0, "x");
    }
}
