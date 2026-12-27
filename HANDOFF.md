# Phai Database Studio: the handoff

## 2026-12-27: the VPS's address, user and key name out of the repository (Studio's session)

- The VPS is the ssh Host `phai-vps`, set in `~/.ssh/config` on the owner's machine (HostName, User, IdentityFile). Use it wherever a file goes up to the VPS.
- Do not write the address, the key's name or the user folder back in. Older commits still hold them.

## 2026-12-25: Phai License 1.2 (Studio's session)

The owner ("ปิดไว้ แก้ใบอนุญาตเป็น 1.2 เลย"): point 2 of the one licence (Phai Studio's `LICENSES/Phai-License-1.2.md`) now
says the source Phai publishes, or gives with a program, may be read and learnt from, and Phai chooses which parts are
published. The rest is as 1.1. LICENSE is the new text and the lines that name it say 1.2; what came out before keeps
the licence it came with. Not pushed.

## 2026-12-19: ไดอะแกรมบน Linux ได้เมาส์และการวาดจาก Studio (Phai Desk's session)

- `src/os/diagram_window_ui.rs` เขียนใหม่โดย Studio: ผืนไดอะแกรมต่อเมาส์ ล้อ และ paint แล้ว (phai-ui ฝั่ง Linux ทำได้ตั้งแต่วันนี้)
- `cargo check` musl x86_64 ผ่าน; ยังไม่ได้รันเทสต์และยังไม่ได้ลองบนจอจริง

## 2026-12-19: GitHub build ฝั่ง Linux ให้ (session ของ Studio; เจ้านาย: "ทำเลย กับทุก project")

- `.github/workflows/linux.yml` ใหม่: build Linux x86-64 และ ARM64 บนเครื่องของ GitHub แทนเครื่องนี้ (tag `v*` หรือกด Run workflow) ขั้นตอนอยู่ที่เดียวใน phai-studio `.github/workflows/linux-program.yml`
- ใช้ได้แล้ว: secret `PHAI_OS_KEY` (กุญแจอ่านอย่างเดียวของ phai-os, เจ้านายอนุญาต 2026-12-19) และ push แล้ว; run 50439751008 ผ่านทั้งสองแบบ ~4 นาที; โปรแกรมที่ได้ยังไม่ได้ลองเปิดบน Linux จริง; Cargo.toml อ้าง ../phai-studio และ ../phai-sql แทน D:/Project.Rust/... เพื่อให้ build ที่อื่นได้

## 2026-12-17: ช่อง SQL มีสีและรายการคำบน Linux ด้วย (session ของ Studio, sub-agent; แม่แก้ลูก)

ตัวแก้โค้ดของ Studio (phai-editor) วาดบนฟอร์มของ Linux ได้แล้ว (Studio commit b65e269 / 075f34d) ช่อง SQL จึงเป็นตัวเดียวกับ Windows
ไม่ตกไปเป็น TextBox เปล่าอีก:
- `Cargo.toml`: phai-editor ย้ายไป `[dependencies]` (ทั้งสองระบบ)
- `src/sql_words.rs`: ใช้ phai_editor ทั้งสองระบบ, ตัด Completion / keywords สำรองของ Linux ออก, `give()` เรียก set_words / set_members เสมอ
- `src/sqlbox.rs`: comment / ตัวพิมพ์ใหญ่เล็กผ่าน phai_editor::view (สำรองเป็น TextBox เฉพาะเมื่อช่องนั้นไม่ใช่ตัวแก้โค้ด)
- `src/options.rs`: ค่าตั้งของตัวแก้ (ขนาดอักษร) ใช้ทั้งสองระบบ
- `src/os/*_ui.rs` (history, lessons, main, query): เขียนใหม่ด้วย `phai-studio linux .` - textarea ที่มี language=sql เป็น
  `phai_editor::view::attach(..); set_language(.., "sql")`
- ตรวจ: `cargo check --target x86_64-unknown-linux-musl` ผ่าน; Windows ภาพก่อน/หลังแท็บ SQL เหมือนกัน
  (scratchpad ของ session: shots/editor-before-dbstudio-sql.png, editor-after-dbstudio-sql.png); test 47 + 32 ผ่าน
- ยังไม่ได้ถ่ายบน Alpine-Phai (VM ใช้อยู่โดย session อื่น)

## 2026-12-17: os/*_ui.rs เขียนใหม่ด้วย Studio รุ่นใหม่ (session ของ Studio, sub-agent; แม่แก้ลูก)

- **f3575e0** `phai-studio linux .` เขียน src/os/{key_slots_window,main_window,options_window,user_dialog}_ui.rs ใหม่: Studio รุ่นนี้ส่งตัวหนา/ขนาด
  ของ label ไป Linux ด้วย `form::set_font` (Studio c29080f) check ของสวนจึงเตือนว่าโค้ดไม่ตรงกับที่ Studio เขียน; musl check ผ่าน ไม่มีโค้ดของโปรแกรมเปลี่ยน
- ถ้าฟอร์มเปลี่ยนอีก: `phai-studio --gen .` (เขียนทั้ง Windows และ os/) แล้ว build ทั้งสองระบบ
- **ดับเบิลคลิกแถวบน Linux** (Studio 5b33eaf): `phai-studio linux .` เขียน src/os/history_window_ui.rs และ main_window_ui.rs ใหม่ - Linux ส่ง
  DoubleClick ของ list/grid/tree แล้ว ดับเบิลคลิกแถวใน History (ใช้คำสั่งนั้น), ช่องของตารางใน SQL และตารางใน .phdb (เปิดตาราง) ทำงานบน Linux
  เหมือน Windows; ไม่มีโค้ดของโปรแกรมเปลี่ยน; musl check ผ่าน, test บน Windows 47 + 32 ผ่าน
- **TextAlign ของ label บน Linux** (Studio 5879966): src/os/main_window_ui.rs เขียนใหม่ - `details_info` ชิดขวาบน Linux เหมือน Windows
  (สีของ label เองก็ไปถึง Linux แล้ว แต่ฟอร์มนี้ไม่มี label ที่มีสีของตัวเอง; สีของ panel เช่น explorer_head ยังเป็นของธีมบน Linux); musl check ผ่าน
- **กล่อง SQL ไม่ตัดบรรทัดบน Linux** (Studio, Output เป็นฟอร์ม): src/os/main_window_ui.rs และ query_window_ui.rs เขียนใหม่ด้วย
  `phai-studio --gen` - textarea ที่ `word_wrap = false` (sql_text, db_sql_text, text) ได้ `props::word_wrap(.., false)` บน Linux:
  บรรทัดยาวเลื่อนข้างตาม caret แทนการตัดคำ เหมือน Windows; ไม่มีโค้ดของโปรแกรมเปลี่ยน

## 2026-12-17: หน้าต่างที่สองเปิดบน Linux (session ของ Studio, sub-agent)

**ผล:** Studio (phai_ui::os) ให้แต่ละหน้าต่างมี control ของมันเอง และ `show`/`show_dialog`/`show_dialog_for` เปิดหน้าต่างของมันเอง
บน Linux (รายละเอียดใน HANDOFF ของ phai-studio วันเดียวกัน) - `phai-studio linux .` เขียน `src/os/*_ui.rs` ทั้ง 13 ฟอร์มใหม่ ไม่มี
"ยังไม่มีบน Linux" ของ Studio แล้ว: dialog (รอคำตอบ) Add Connection, Options, Key Slots, Person, Recovery Key, User, History,
Table Designer; หน้าต่างข้างหน้าต่างหลัก (`show`) Query, Table Data, Lessons - ทุกตัวเป็นหน้าต่างของมันเอง ปุ่ม OK/Cancel/DialogResult และ Enter/Escape (AcceptButton/CancelButton)
ตอบเหมือน Windows, หน้าต่างหลักไม่รับคลิกระหว่าง dialog เปิด. Database Diagram ยังบอกว่ายังไม่มีบน Linux (วาดด้วย painter ของ Windows)

- ภาพบน Alpine-Phai: `PHAI_PICTURE=/tmp/db-add_connection.png PHAI_PICTURE_MENU=add_connection ./phai-dbstudio --thai` ได้
  `db-add_connection-ConnectDialog.png` (แท็บ ไฟล์ Phai SQL/เซิร์ฟเวอร์/SSH, ปุ่มทดสอบ/ตกลง/ยกเลิก) และ `options` ได้หน้าต่างตัวเลือก
  (tree ของหน้า, แถบแท็บซ่อนตาม TabStrip = false เหมือน Windows); ไฟล์ใน scratchpad ของ session `dbstudio-linux-db-*.png`
- แก้: คำไทยของปุ่ม Reset All "คืนค่าเริ่มต้นทั้งหมด" ล้นปุ่มกว้าง 100 → "ค่าเริ่มต้น" (src/text.rs; ปุ่มต้องไม่ตกบรรทัด)
- เหลือ: Lessons มี WebBrowser ที่ยังไม่มี engine บน Linux (บอกเป็นคำ); Diagram; ยังไม่ได้เปิด dialog จริงบนจอ Linux (การรอ/คำตอบ
  มีเทสต์ใน phai-ui และ ledger ของ phai-ui-os)

## 2026-12-17: หน้าต่างหลักเปิดบน Linux จากซอร์สเดียวกับ Windows (session ของ Studio, sub-agent)

**ผล:** `cargo build --target x86_64-unknown-linux-musl --config 'target.x86_64-unknown-linux-musl.linker="rust-lld"'` ได้
`target/x86_64-unknown-linux-musl/debug/phai-dbstudio` (ELF static-pie, debug 314,111,664 ไบต์ มี debuginfo; build เต็ม 5 นาที 9 วินาที
ที่ `-j 4`) ที่มีหน้าต่างหลักและทุกฟอร์ม ไม่มี `#[cfg(windows)]` หน้า module ของหน้าต่างแล้ว. รันบน Alpine-Phai (VirtualBox) ด้วย
`PHAI_PICTURE=out.png ./phai-dbstudio practice.phdb --select product --thai` ได้ภาพหน้าต่างหลักที่วาดโดย phai-surface: เมนู, toolbar,
explorer (tree) ใน split, แท็บ เรียกดู/โครงสร้าง/SQL..., grid 12 แถวของ product, status bar; ไม่มีการเชื่อมต่อ: ว่างใต้เมนูเหมือน Windows

**ที่ทำ:**
- `phai-studio linux .` (Studio แก้ให้ Linux ใช้ phai-ui เองที่ฟีเจอร์ `drawn`, ไม่ใช่ phai-ui-os): Cargo.toml ได้
  `[target.'cfg(target_os = "linux")'.dependencies] phai-ui = {..., default-features = false, features = ["drawn"]}`, main.rs มี `main` เดียว
  และ `#[cfg_attr(target_os = "linux", path = "os/<form>_ui.rs")]` หน้า 13 ฟอร์ม; `src/os/*.rs` เขียนโดย Studio (ห้ามแก้เอง)
- Win32 ตรงในโค้ดหน้าต่างกลายเป็น method ของ control: `win_enable(HWND)` → `phai_ui::win::enable`; `sql_words::give(HWND)` →
  `give(TextBox)`; Comment/Uncomment/Upper/Lower ผ่าน `src/sqlbox.rs` ใหม่ (Windows: phai-editor; Linux: ทำบนคำของ TextBox ด้วย
  `select`/`selection_start`/`selected_text`/`paste_text`, เทสต์ `sqlbox::tests`)
- Options ใช้บน Linux ได้ (เวลาจำกัดของคำสั่งตั้งทุกระบบแล้ว); ค่า prefs ของ phai-editor และฟอนต์ของ grid เป็นของ Windows
- phai-ui ที่ Studio โตให้ (รายการใน HANDOFF ของ phai-studio วันเดียวกัน): ListView, WebBrowser, ColorDialog, CheckedListBox ติ๊ก,
  NumericUpDown, invoke (งานจาก thread อื่น), title/set_title, set_item_text, relabel, props::copy_headers, toolbar ซ่อนได้, split ใต้ toolbar

**ยังเป็นของ Windows (gap):**
- หน้าต่างที่สอง (dialog ทั้ง 12: Add Connection, Options, Query, Lessons, Key Slots...): บน Linux `show/show_dialog` บอกว่า
  "ยังไม่มีบน Linux" แล้วตอบ Cancel (phai_ui::os แสดงทีละหน้าต่าง: id ของ control ชนกันใน Live) - งานต่อของ Studio
- Database Diagram (`diagram_window`, การวาดของ `diagram.rs`, ภาพในบทเรียน `guide::diagram_picture`): ใช้ `phai_ui::paint`/print ของ Windows
- กล่อง SQL บน Linux เป็น TextBox: ไม่มีสีของคำ ไม่เสนอคำ (คำถูกทำแล้วแต่ไม่มีที่ให้); ตรวจหารุ่นใหม่ (phai-update) บอกเป็นคำ;
  selftest ทั้งไฟล์ขับ Win32 จริง
- ยังไม่ได้เปิดหน้าต่างจริงบน Linux ที่มีจอ (ภาพมาจาก `PHAI_PICTURE`) และยังไม่ได้ลอง release

**เทสต์:** `cargo test -j 4` ผ่าน 47 + 32 (1 นาที 45 วินาที; `sqlbox::tests` ใหม่); Windows build ผ่าน; `phai-studio check` 8 เรื่องเท่าเดิม

## 2026-12-16: build ให้ Linux จากซอร์สเดียวกัน (session ของ Studio, sub-agent; กติกาใหม่: ทุกแอป build ทั้ง Linux และ Windows)

**ผล:** `cargo check --target x86_64-unknown-linux-musl` ผ่าน (47 วินาที, ไม่มี warning ของโปรแกรมเอง) และ
`cargo build --target x86_64-unknown-linux-musl --config 'target.x86_64-unknown-linux-musl.linker="rust-lld"'` link ได้:
ELF 64-bit x86-64 แบบ static-pie, debug 118,681,560 ไบต์ (มี debuginfo; ยังไม่ได้ลอง release และยังไม่ได้รันบนเครื่อง Linux)
ใช้เวลา 15 นาที 47 วินาที ที่ `-j 3` ขณะ agent อื่น build อยู่ด้วย (phai-data/rustls ที่ opt-level 2 คือส่วนที่นาน)

**ที่ย้าย:**
- Cargo.toml: `windows`, `phai-editor` (เป็น control Win32 และพึ่ง `windows` ไม่มีเงื่อนไข), `phai-update` (ฟีเจอร์ `ui` ใช้ phai-ui ของ Win32)
  ไปอยู่ใต้ `[target.'cfg(windows)'.dependencies]`; phai-ui, phai-data, phai-sql อยู่ทุกระบบ
- เรียก Win32 ตรงในโค้ดของโปรแกรมที่ไม่ใช่หน้าต่าง ย้ายลง phai-ui (ลูกแก้แม่ ยกโค้ดของที่นี่ไป): `engine::local_zone` →
  `phai_ui::sys::local_offset()` (GetTimeZoneInformation บน Windows, ไฟล์โซน TZif บน Linux), `history::now` → `phai_ui::sys::local_now()`
  (GetLocalTime / UTC + โซน), `options::done_sound` → `phai_ui::sys::beep()` (MessageBeep; Linux ยังไม่มีเสียง ตอบ `false`)
- build.rs: คัด WebView2Loader.dll เฉพาะเมื่อ target เป็น Windows
- main.rs: บน Linux มีเฉพาะส่วน engine และไฟล์ (accounts, backup, csv, dump, engine, history, lessons, saved, search, slots, source, text);
  `main` ของ Linux บอกเป็นภาษาอังกฤษว่าหน้าต่างยังไม่มีบน Linux แล้วออก (1)

**ที่ยังเป็นของ Windows เท่านั้น (gap, `#[cfg(windows)]` ทั้ง module):** ทุกหน้าต่าง (13 ฟอร์มและ `_ui.rs` ของมัน), design, diagram,
diagram_window, guide, main_window, options, results, selftest, sql_words. เหตุ: phai-ui บน Linux (`phai_ui::os`, ล1 ของ
phai-studio/docs/linux-plan.md) ยังไม่มีสิ่งที่หน้าต่างเหล่านี้ใช้: Grid (`grid::*`, `props::*` ของ grid), TreeView, TabControl,
SplitContainer, เมนู/`popup`, MDI (`mdi::*`), `invoke`, `print`, `browser` (หน้าบทเรียน), `components` (เปิด/บันทึกไฟล์, โฟลเดอร์),
`dialogs::ask_fields/wait_for`, `theme` (CSS ของ Windows), `shot`, `paint`, `icon::glyph`, `keys`, `inspect`; และ phai-editor
(กล่อง SQL) เป็น Win32 ล้วน. งานต่อ (ล2-ล4 ใน linux-plan.md): โต `phai_ui::os` ทีละชนิดตามรายการนี้ แล้ว `phai-studio linux .`
เขียน `src/os/<form>_ui.rs` และสลับ main.rs; Win32 ที่เหลือในโค้ดของหน้าต่าง (selftest.rs ทั้งไฟล์, `diagram_window.rs` HWND ของ
canvas ให้ `draw_picture`, `main_window.rs` `win_enable(HWND)`, `sql_words.rs` `give(HWND)`) ต้องเป็น method ของ control เมื่อถึงตอนนั้น
- บน Linux ยังไม่มี: TLS ของ phai-data บน musl (บอกเป็นคำเมื่อขอ), เวลาจำกัดของคำสั่ง (Options เป็นของหน้าต่าง: ไม่ตั้ง)
- phai-sql เตือน `libc::time_t` deprecated บน musl (`src/sql/datetime.rs:91`): ของ session phai-sql

**เทสต์ (Windows, `cargo test -j 3`):** 46 + 32 ผ่าน ไม่มีที่ล้ม ไม่มี warning (32 ตัวของหน้าต่างจริงใช้ 202 วินาที); Windows build เหมือนเดิม
(Win32 ที่เหลือในโค้ดหน้าต่างไม่เปลี่ยน) `phai-studio check Phai.phw`: เหลือแต่คำขอที่รอ

## 2026-12-15: งานที่ค้างถูก commit ตามคำเจ้านาย (โดย session ของ Studio)

Connect dialog ใหม่, ตรวจว่าเซิร์ฟเวอร์คือตัวที่เลือกก่อนอ่าน (`verified`, `is_what_was_chosen`), การเชื่อมต่อที่ตัดแล้วออกจาก explorer
(Connect เสนอใน Recent) ของ session ก่อน commit ไว้ build ผ่าน test ผ่าน 77 จาก 78. selftest `disconnect` แก้ตามแบบใหม่แล้ว (ไม่มีโหนดเหลือใน explorer, ต่อกลับผ่าน Recent: Test connection แล้ว OK) test ผ่านทั้งหมด

What was done, as SSMS and phpMyAdmin do it, what is not done yet, and the tests: a section each,
the newest last. Until 2026-12-01 the program lived in phai-sql (`phai-sql/phai-dbstudio/`) and
these sections were in phai-sql's HANDOFF.md, among the engine's; the ones about the program were
copied here as they were written (paths in them are as they were then: `phai-dbstudio/...` is
this repository's root).

## 2026-11-29, night: Phai Database Studio (`phai-dbstudio/`), made with Phai Studio

The owner's word: take the database designer out of Phai Studio (`D:\Project.NET\phai-studio`) into a
project of its own inside phai-sql, named `phai-dbstudio` ("Phai Database Studio" on screen), and
**design every window of it in Phai Studio**. What Studio can't do is fixed in Studio, not worked
around here: one project, two projects made better.

### What was done

- `phai-dbstudio/` made by Studio's own New Project (`phai-studio --new-project`), a workspace of its
  own (`[workspace]` in its Cargo.toml) so the engine builds and tests without Windows' UI crates.
- Its libraries by path, not copied: `phai-ui` and `phai-data` from `D:\Project.NET\phai-studio\crates`
  (both MIT, as phai-sql), so a fix there is a fix here; `phai-sql = { path = ".." }`.
- Two windows, each a `.phf` form with its `_ui.rs` written by Studio (`phai-studio --gen src`):
  - **MainWindow**: the Server Explorer down the left (each connection; a server's databases; the
    tables and views), the chosen table's columns on the right (name, type, null, key, default);
    File > Add Connection / Remove Connection, View > Refresh. A file named on the command line
    opens at once.
  - **ConnectDialog** (Add Connection): a tab for a phai-sql file (Browse, Encrypted + password) and a
    tab for a server (MySQL / MariaDB or PostgreSQL, host, port, user, password, database); Test
    connection; OK keeps it only when the fields are filled in.
- `src/source.rs`: files are opened with **phai-sql itself** (encrypted ones with `Key::Password`);
  servers go through phai-data, as Studio's Server Explorer talks to them. Each call opens and closes.
- Thai for every word (`src/text.rs`; the template's test catches a missing one).

### What Phai Studio got from it (phai-studio commits f441522, b38d967; not pushed)

- `phai-studio --gen [--check] <form.phf | folder>`: a form's code without a window (and `--check`
  for CI: ends with 1 when a `_ui.rs` is not what its form makes).
- The theme a debug build watches was `src/../theme.css` after saving a form; `theme.css` now.
- A folder named `phai-dbstudio` gave package `phai_dbstudio`; `-` is kept now.
- The build.rs Studio writes into every project had two clippy warnings; gone.

### Not done yet

- Connections aren't remembered between runs (phai-data has `to_lines` / DPAPI `protect`).
- phai-data still opens SQLite files with rusqlite (C SQLite). phai-dbstudio doesn't use that path
  (its files go through phai-sql), but Studio's own Server Explorer does. A hook in phai-data for
  the file engine would let both use phai-sql; not started.
- The Table Designer (phai-data's `schema.rs`: CREATE / ALTER from a design), the query window, the
  rows of a table, key slots and `COLLATE THAI` in the UI: the next forms, each designed in Studio.
- Clicking a table was not checked by picture (PHAI_SHOT can't click); the column list is covered by
  `source.rs`'s tests.

### Tests

- `cd phai-dbstudio; cargo test`: source.rs (tables, views, columns, defaults of a file; an encrypted
  file refuses a wrong or missing password) and the Thai check. `cargo clippy --all-targets` clean.
- `phai-studio --gen --check phai-dbstudio/src` says both forms are up to date.
- Pictures (`PHAI_SHOT`): the main window with a file open; ConnectDialog open in Studio's designer.
- phai-studio: `cargo test --workspace` passes; its drag-and-drop test
  (`words_dragged_from_one_control_drop_on_another`) failed once with 1004 and passed on rerun.
- The engine was not changed: no soak, no full suite needed.

## 2026-11-29, night: the Table Designer in Phai Database Studio

The owner: "the Table Designer, designed in full, and buffered - no form may flicker".

### What was done

- **TableDesigner** (`phai-dbstudio/src/table_designer.phf`, designed in Phai Studio): table name;
  tabs Columns (name, data type from a drop-down in the database's own words, allow nulls, primary
  key, auto number, default; Add, Remove, Move up, Move down), Indexes (name, columns, unique),
  Foreign keys (name, columns, the table it references from a drop-down, its columns, on delete /
  on update from a drop-down), SQL (the script the design makes, read only, Consolas); Save and
  Close; the status bar says what is wrong or how many statements will run, and Save is greyed
  until there is something to run. A rebuild (a change SQLite can't ALTER) asks first.
- MainWindow: a Table menu (New Table Ctrl+T, Design Table Ctrl+D, Delete Table), toolbar buttons;
  after a save the explorer is read again with the same node chosen.
- **Files go through phai-sql everywhere now**: phai-data got a file-engine hook
  (`sqlite::set_file_engine`), and `phai-dbstudio/src/engine.rs` puts phai-sql there. So
  phai-data's `table_def` and `design_script` (the same code Studio's own designer uses) read and
  write phai-sql files; `source.rs` is now only `file()` and `label()`.
- **No flicker**: phai-ui already double-buffers list, tree and grid and lays out with
  DeferWindowPos; what flickered was a tab's page, shown and hidden control by control. Studio's
  generated `show_page` now runs inside `win::without_flicker` (drawing stopped, drawn once). The
  explorer and the column list are filled with drawing stopped (suspend / resume layout).
- Command line, for pictures and tests: `phai-dbstudio file.phdb [--select t] [--design t | --new-table] [--page n]`.
  A file named there must exist (it used to be made, empty); Add Connection asks before making a
  new file, and Test connection makes nothing.

### What it found, fixed

- **phai-sql** (6588b86): ADD COLUMN on a table with table constraints wrote the column after them:
  SQLite then called the schema malformed and would not open the file. Now placed as SQLite
  places it, text kept byte for byte; a Pair test. Also `phai_sql::split_statements`.
- **Phai Studio** (455f641): the flicker above; a tab chosen in Loaded didn't show its page;
  25 glyphs missing from `glyph::NAMES`; the grid had no way to remove, move or choose a row.

### Not done yet

- Clicking Save in the window was not driven by a test (PHAI_SHOT can't click); its path is the
  tested one (`design_script`, then the statements in one session), checked in source.rs's tests
  with SQLite's integrity_check after each change.
- Remembered connections; the query window; the rows of a table; key slots in the UI.
- A view's design (it is a query) and triggers are not shown in the designer.

### Tests

- phai-dbstudio `cargo test`: 6 (a design made, changed by a rebuild, then by RENAME / ADD COLUMN,
  on a phai-sql file, SQLite's integrity_check after each; an encrypted file; Save's refusals; the
  Thai check). Clippy clean.
- phai-sql: the whole suite and sqllogictest 622/622, 0 wrong, after the engine change.
- phai-studio: `cargo test --workspace` passes; clippy's 6 warnings are the ones phai-ui had before.
- Pictures: each tab of the Table Designer on `orders` (columns, foreign key read from the file,
  SQL), a new table, the explorer with a table chosen.

## 2026-11-29, night: Phai Database Studio finished (the owner's list)

The owner: "finish phai-dbstudio's list, don't ask, decide and write it in HANDOFF". Every window
is a form designed in Phai Studio (`phai-studio --gen --check phai-dbstudio/src` says all 8 are up
to date); what Studio couldn't do was fixed in Studio.

### The list, done (a commit each)

1. **Query window** (5644a5e): F5 runs; .sql open / save; results to CSV; a split container (SQL
   above, result below, columns made per query); rows / changed / time in the status bar.
2. **Edit Rows** (5644a5e): cells, new rows, deleted rows, Save in one transaction by the primary
   key (phai-data's Binding: someone else's change to the same rows stops it); CSV in and out.
3. **Remembered connections** (2ff9202): `%APPDATA%\Phai Database Studio\connections.txt`,
   passwords and file keys kept by Windows' DPAPI.
4. **Key slots** (6eb7b7f): set up (from plain or one password), add a person, add the Windows
   user, remove, re-key; the recovery key shown once (RecoveryKeyDialog).
5. **Export / import** (ab61af7): Export as SQL (sqlite3 .dump's form, values through quote()),
   Run SQL File; with the CSV and .sql of items 1 and 2.
6. **Real-window tests** (4562f38): `--selftest <scenario>` drives the windows by messages;
   tests/windows.rs runs designer, rows, query and keys and checks the files.

### Decisions made without asking (the owner said so)

- **Edit Rows shows at most 1000 rows** (phai-data's MAX_ROWS), as SSMS's "Edit Top 200 Rows";
  the status bar says when there were more. Paging is not done.
- **A file's table without a primary key** is edited by its rowid (a hidden column); a server's
  can only take new rows (no key to find a row by). A view is read only.
- **Values are shown as SQLite shows them**: REAL as `25.0` (`phai_sql::real_to_text`), NULL as
  `NULL`. Typing `NULL` in a cell stores NULL (phai-data's rule).
- **Remembered: every connection added in the dialog, password included** (DPAPI, this Windows
  user only). Files named on the command line are that run's only.
- **A key slot file opens with a person's password, or with the Windows user when the password is
  empty.** The file key an unlocked slot gives is kept in memory for the run (Argon2id costs about
  half a second a try) and forgotten when the slots change.
- **A password in a slot needs at least 8 characters** (PersonDialog). The recovery key's OK is
  greyed until "I have kept it" is ticked, and the dialog has no close box.
- **Removing a person doesn't re-key** by itself: the window says to re-key afterwards (KeySlots'
  own rule: someone who kept the file key could still open it).
- **Opening a file never makes it by surprise**: a file on the command line must exist; Add
  Connection asks before making a new, empty one; Test connection makes nothing.
- **Export as SQL writes the whole database in one transaction**; a server's dump uses its own
  CREATE TABLE and quoting, and skips views (a view's text is the server's own).
- **The real-window tests run with `cargo test`** in phai-dbstudio: windows appear briefly but take
  neither the foreground nor the keyboard (phai-ui's PHAI_QUIET).

### What Phai Studio got (phai-studio a075c1a, b535456, 455f641, b38d967, f441522; not pushed)

`--gen`; tab pages without flicker; a tab chosen in Loaded shows its page; Grid set_columns,
rows_remove_at, rows_swap, select_row; every glyph named; files through an engine a program
chooses (phai-data); quiet mode, control_by_id, menu_command; the status bar's text readable.
Studio's own HANDOFF.md (kept out of its git) has the same list in Thai.

### What phai-sql got

The ADD COLUMN fix (6588b86); `split_statements`; `real_to_text`.

### Not done (beyond the list)

- Studio's own Server Explorer still opens files with rusqlite (it could set phai-sql as phai-data
  does here, but Studio would then depend on phai-sql's repository).
- Paging past 1000 rows; a view's design; triggers in the designer; MySQL / PostgreSQL were not
  tried against real servers from phai-dbstudio (phai-data's own tests cover its SQL).
- Running Selection only (F5 runs the whole SQL), as SSMS does when text is selected.

### Tests

`cd phai-dbstudio; cargo test`: 14 unit tests (designs, rows and conflicts, key slots from plain
and from a password, dump made again by phai-sql and by SQLite, CSV, remembered connections, Thai)
and 4 real-window tests. phai-studio `cargo test --workspace` passes, clippy as before.

## 2026-11-29, night: Phai Database Studio as phpMyAdmin lays it out; users and hosts; encryption; red

The owner, while trying it: "all white", then: lines and colour, right-click menus, tabs on the
right, Browse first then Fields, paging, copy phpMyAdmin's layout and make it beautiful, the
sidebar must move, a database chosen changes the right side as phpMyAdmin does, users (from this
computer or from outside) and GRANT as MySQL, a key to encrypt a phai-sql file, toolbar words,
real database icons with tables and fields under them, a field chosen as phpMyAdmin opens one,
views, logos for Phai Database Studio and phai-sql (approved), then red: hot, small, fast.
Only phpMyAdmin's layout and features were followed; its code (GPL) was not read.

### The main window now (phai-dbstudio/src/main_window.phf)

- **Explorer** (left, a split container: drag the bar; never narrower than 150; its width
  remembered in settings.txt): a database cylinder for a file or a database, a monitor for a
  server, a grid for a table, a magnifier for a view, and each table's fields under it (a key for
  the primary key's). Right-click: Browse, Edit Rows, New Query, Design / New / Delete Table, Run
  SQL File, Export as SQL, Key Slots, Refresh, Remove Connection (the node under the pointer is
  chosen first).
- **A table chosen** - tabs as phpMyAdmin's: Browse (a filter on the page on top; under the table, red paging buttons first / previous /
  rows a-b of n, page p of q / next / last, and rows per page 25-1000),
  Structure (fields, indexes, foreign keys, Change Structure), SQL (starts
  `SELECT * FROM t WHERE 1`), Search (an operator and a value a column, every value a parameter),
  Insert (a value a column, Null ticks, "then insert another"), Export (SQL or CSV), Import (a CSV
  in one transaction, or a SQL file), Operations (rename, copy with or without rows, check,
  optimize, empty, delete).
- **A field chosen** - the column's own tabs, as phpMyAdmin opens a column: **Change** (name,
  type, default, nulls, primary key, auto number; the SQL it would run shown as it is typed;
  Save - asked first when the table must be made anew; Drop Column, asked first) and **Values**
  (its values, the most frequent first, up to 1000). A view's field is shown greyed.
- Search: a value typed alone is enough - a text column finds rows containing it (LIKE %...%), a
  number column rows equal to it (=), the operator filled in for it; a line above says so.

### Every tab tested through the real window (phai-dbstudio/tests/windows.rs, 15 tests)

The owner: test everything, without being told. Each test starts the program on a scratch file,
drives it by messages (no mouse, no keyboard, nothing taking the foreground), answers its
questions Yes or No as a person does, and then SQLite checks the file (integrity_check):
the field's Change (rename; a default, which makes the table anew - No, then Yes), Drop Column
(No, then Yes), Values; the explorer clicked - table, field, field, database, view, table - and
the right side following each; Search (a value alone, a number, IS NULL, Clear); Insert; paging
(next / last / previous / first greyed where they should be, 50 rows a page); Operations (copy
with rows, rename, check, empty No then Yes, delete); Export CSV and SQL (the SQL makes the table
again in a new file), Import a CSV and a SQL file; the database's SQL, Structure, Export, Import,
Check, and Encryption (keys not the same refused; encrypted - the key opens it, nothing else
does; Remove Encryption No, then Yes). What Phai Studio got for it (phai-studio 23c2f9f): in
quiet mode a message box is never activated, and file dialogs take their answers from
PHAI_FILE_ANSWERS. The tests run one program at a time; the crates under phai-dbstudio build
optimised even in a debug build (PBKDF2's 256,000 rounds took minutes unoptimised).
Then the owner: why Open Table, why Change Structure - edit the fields on the page itself; and
the Values tab needs paging. So: the table's **Structure tab is the designer now** - its fields,
indexes and foreign keys edited in place (data types and referenced tables offered, ticks for
nulls / key / auto number / unique), Add / Remove / Move a column, Add / Remove an index or a
foreign key, the SQL it would run under them, Save (asked first when the table is made anew).
The toolbar's Design and the explorer's Design Table open that tab; the Table Designer window is
for a new table only, and both share src/design.rs. The database's Structure tab: New Table
first, Open Table gone - a double-click opens a table on Browse, its right-click menu opens
Structure, Search or Insert, or empties or deletes it. The Values tab is paged as Browse is
(red buttons, values a page). Window tests for each (18 now); Phai Studio got PHAI_MENU_ANSWERS
for a test to choose from a context menu (phai-studio, after 23c2f9f).
Then the owner: paging belongs in Phai Studio's grid, so both projects have it ("anything good
goes into Studio too"), with page number buttons (how many: a property). Phai Studio 88e4cb2: a
grid's `page_size` puts a paging bar under its rows - arrows, page numbers (`page_buttons`, 7:
`1 ... 4 5 [6] 7 8 ... 40`), "Rows a-b of n", rows a page; the grid pages its own rows, or with
`page_changed` heard the program fills each page (`page()`, `page_size()`, `fill`, `set_total`,
`move_to_page`). Browse and Values now use it; their hand-made bars are gone. phai-ui tests cover
both ways, the slots and the bar under a horizontal scroll bar.
Not driven by a window test: a server connection's Users tab (accounts.rs tests it against
phai-dbserver), the Table Designer's every field, the right-click menu.
- The icon: 16-48 px drawn on their own (simplified, sharpened), the .ico holds 15 sizes, and
  phai-ui picks the one for the window's DPI (phai-studio e45178c), so the taskbar's is sharp.
- **A view chosen**: the same tabs; Insert, Import, rename, copy and empty greyed with why; its
  SQL tab holds `DROP VIEW ...; CREATE VIEW ...` to change it (MySQL: CREATE OR REPLACE).
- **A database chosen** - the database's own tabs, in the same place: Structure (its tables:
  rows, fields, indexes; Open Table, New Table), SQL, Export, Import, **Users** (a server's
  accounts: who, from this computer or anywhere, rights; Add / Edit / Remove through UserDialog -
  or, for a file, its key-slot people), **Encryption** (a file: its state; a new key typed twice
  encrypts it or changes its key; Remove Encryption; Key Slots), Operations.
- Toolbar with words under the icons; the program's icon; a red theme (accent #d42a3c).

### Decisions made without asking

- Users and GRANT go through MySQL's own statements (src/accounts.rs), so the tab works on MySQL /
  MariaDB and on phai-dbserver alike; the rights offered are phai-sql's model (everything, or
  SELECT on the tables ticked). PostgreSQL: a note to use SQL (CREATE ROLE).
- A file has no accounts: its Users tab lists who has a key slot.
- Encryption keys need 8 characters; a file with key slots changes its key in Key Slots (Re-key);
  removing the encryption of a key-slot file removes its `-keys` file too (asked first).
- The leaf in the red logos stays green (it is the bamboo's). The logos' tagline says only what is
  measured: small, light on memory, fast - not "faster than SQLite" (its writes take ~1.4x).

### phai-dbserver: a user from this computer only, or from anywhere (an engine change)

`CREATE USER 'u'@'localhost'` makes a user who may log in from this computer only (127.0.0.1,
::1); `'u'@'%'` from anywhere - as MySQL's accounts. One host a user here: `'u'@'%'` beside
`'u'@'localhost'` is refused (1235); naming the other host finds no such account (1396, 1141,
1133), as MySQL answers. Kept in `_users.phdb`'s new `host` column (an older file reads `%`).
mysql.user and tables_priv show the host; SHOW GRANTS FOR 'u'@'h' checks it. A local-only user
logging in from another computer gets 1045 with the client's address, after the same wait as a
wrong password. Tests: tests/server.rs (the mysql command), auth.rs `may_connect`, and
phai-dbstudio's accounts.rs end to end through phai-data against an in-process phai-dbserver.

### What Phai Studio got (phai-studio d01c3cd and the commits before it; not pushed)

`page_of` (two tab sets on one form, `show_tabs_<id>`), `toolbar_text = "below"`, tree icons and
`select_at` on a right-click, labels taking a CSS background, `win::visible_flag`, Grid
`set_columns`, the quiet mode / `control_by_id` / `menu_command` / the status bar's text for tests,
glyphs DATABASE TABLE KEY FIELD, the Thai scanner reading `\u{...}` in a literal.

### Brand

docs/brand/make_logos.py draws both logos (SVG, PNG) and phai-dbstudio.ico, in red; approved by
the owner on 2026-11-29. The website (phai-sql.monrak.net) is not changed yet.

### Not done

- A server connection's Users and Encryption tabs were tested by code (accounts.rs against
  phai-dbserver), not by picture with a saved server connection.
- MySQL or PostgreSQL servers other than phai-dbserver were not tried from phai-dbstudio.
- The website's colours and logo.

## 2026-11-30: the paging bar's page numbers take a click again; paging on the web (Phai Studio)

The owner: the page numbers under Browse could not be clicked, and Studio's HTML (the web
version of a form) should page too. Both are in Phai Studio (`D:\Project.NET\phai-studio`),
so every program made with it gets them.

### Why a click did nothing

Clicks sent to the program as messages changed the page every time, so the logic was right.
The bar itself was not there: after the Structure tab (or any other) and back to Browse, the
bar's window stayed hidden while its picture stayed on the screen, and a click went to the grid
under it. A tab's page is changed with the form's drawing off (`win::without_flicker`); with
drawing off, Windows sends WM_SHOWWINDOW *before* it changes the grid's WS_VISIBLE, and no
WM_WINDOWPOSCHANGED after. The grid placed the bar (and the find box) by its WS_VISIBLE, so it
got it backwards: shown when the grid was hidden, hidden when the grid came back. Now
WM_SHOWWINDOW's own "shown or hidden" is used (`place_bar_as` / `place_find_as` in grid.rs).

### Paging on the web

phai-web (the same `phai_ui` API on a web page) has a grid's paging as Windows has it:
`crates/phai-web/src/pager.rs`. Both kinds: the grid pages its own rows (edits on a page kept
when another is shown), or the program fills each page (PageChanged is the grid's DOM event
`phai-page`; hearing it turns that on, as on Windows). The bar is a `div.phai-pager` under the
rows, held at the bottom while they scroll, wrapping on a phone; its buttons take the theme's
`button.pager`, `pager-page`, `pager-current`, `pager-gap`. Which page numbers show
(`page_slots`), how many (7) and the rows a page offered are one file both use:
`crates/phai-ui/src/paging.rs` (phai-web takes it by `#[path]`). Studio's web code generator
writes `set_page_size` / `set_page_buttons` from PageSize / PageButtons and hears `page_changed`.

While trying it in a browser, two web bugs came out and were fixed: filling a page reset the
bar to page 1 (the program's paging empties the grid before it fills it), and choosing the rows
a page didn't ask the program for the page (Windows raises PageChanged then; the web now does).

### Not done

- dbstudio itself does not build for the web (it opens files and databases on this computer);
  the web paging was tried in a page built from a small form of its own (two grids: 53 rows of
  its own, 100,000 the program's), not in dbstudio.
- A real mouse click from a script was refused here; the tests check that what is under a page
  number is the button (ChildWindowFromPointEx from the form down) and then send the button its
  mouse press and release.

### Tests

- phai-ui `the_paging_bar_follows_the_grid_when_a_tab_changes`: hides and shows the grid with
  drawing off, as a tab does; the bar follows, and page 2's button is what is under its middle.
  Fails without the fix ("the bar hidden with the grid").
- phai-form `a_grid_s_paging_reaches_the_page`: the web code sets PageSize and PageButtons and
  hears `phai-page`; the bar's CSS and the theme's pager classes reach the page.
- dbstudio `browse_pages_through_a_table` (selftest `paging`): `bar_click` now refuses when
  what is under the button is not the button, then sends a mouse press and release; after
  paging, Structure and back to Browse, the bar hidden and shown again, page 2 clicked. Fails
  without the fix (waited for the bar hidden on Structure).
- In a browser (Claude's): page numbers, arrows, rows a page, both kinds of paging, an edit
  kept across pages, a double-click on the bar adding no row, a phone-width screen.

## 2026-11-30: the table's SQL tab as phpMyAdmin's: its fields, statements to start from, Format

The owner: on a table's SQL tab, the fields to choose from as phpMyAdmin has them.

### What it does

- The title says where the SQL runs: "Run SQL query/queries on table orders:" (a server's
  `db.table`; a SQLite file's table alone - its one database is "main").
- The box starts with `SELECT * FROM "t" WHERE 1`, as before. Beside it, the table's fields
  (several may be chosen); a double-click on one, or `<<` with the chosen ones, puts their names
  in at the caret, quoted as the connection quotes (`"a"` for SQLite and PostgreSQL, `` `a` ``
  for MySQL), commas between.
- SELECT * / SELECT / INSERT / UPDATE / DELETE write the statement to start from, as phpMyAdmin's
  buttons do: `SELECT "id", "name" FROM "t" WHERE 1`, `INSERT INTO "t" ("id", "name") VALUES
  ('[value-1]', '[value-2]')`, `UPDATE "t" SET "id" = '[value-1]', ... WHERE 1`, `DELETE FROM "t"
  WHERE 0` (nothing deleted until the rows are written). A view's INSERT, UPDATE and DELETE are
  greyed. Clear empties the box.
- Format lays the query out a clause a line, keywords in capitals (SELECT / FROM / WHERE ... on
  lines of their own, what they take indented, a list's items a line each, AND / OR starting
  their lines, joins on one line, a blank line between statements). Only spaces, line ends and
  keywords' case change: strings, quoted names (with doubled quotes and MySQL's `\'`) and
  comments stay as written; formatting twice gives the same text.

The formatter and the statements are Phai Studio's (`phai_data::sqltext`), so Studio has them
too: Data > Format Query lays out the query file in front (one undo step).

### Not done

- phpMyAdmin's options under the box (Bind parameters, Show this query here again, Retain query
  box, Rollback when finished, foreign key checks) are not here. The box keeps the query after Go
  already; Rollback would need the statements run on one connection in a transaction, and
  `Connection::query` opens one each time.
- Format knows the usual clauses; anything else (CREATE TABLE's columns, CASE) keeps its words on
  one line.

### Tests

- phai-data `sqltext`: five tests - clauses a line (SELECT with a join, GROUP BY, ORDER BY, LIMIT;
  UPDATE; INSERT; DELETE with BETWEEN ... AND), what is quoted untouched (every token kept in
  order), statements and comments, formatted twice = once, the five statements to start from.
- dbstudio `the_sql_tab_writes_with_the_tables_fields` (selftest `sql_tab`): the title, the
  first query, the fields listed; each button's statement exactly; Clear; two fields chosen and
  `<<` between SELECT and FROM; a double-click at the end; Format; Go runs the formatted query.

## 2026-11-30: a bamboo icon; the Structure tab's Execute and Cancel

### The icon

The owner chose it from drawings shown here: the white drum with the table overlapping its lower
right (as before), and in place of the sprout on top a bamboo sprig coming out of the drum's side
(a stem with a node, three long narrow leaves), on the red tile. `phai-dbstudio.ico` holds 15
sizes (16-256, PNG each, as before); 16-40 px are drawn simpler so they stay clear (no rings or
leaf midribs, a thicker stem, two wider leaves, bigger table cells). `art/make_icon.py` draws it
(Pillow, 8x then scaled down): `python art/make_icon.py phai-dbstudio.ico sheet.png` - the sheet
shows every size on white and on a dark taskbar.

### Execute and Cancel

The owner, stuck with a foreign key typed half-way (Save greyed, "needs as many referenced
columns as columns"): there should be Execute, or Cancel. Save is now **Execute** (it runs the
SQL shown under the grids; greyed while there is a mistake or nothing to run), and **Cancel**
throws the edits away - the design as the database has it, back in the grids - clickable whenever
anything was changed, a mistake too. Both sit at the bottom, under the SQL they run, with
what it will do beside them (the owner: at the top they did not say what they act on).

Tests: the structure scenario adds a foreign key with no columns of its own, checks Execute
greyed and Cancel clickable, renames a field, Cancel, and finds the foreign key gone, the field's
name back and both buttons greyed.

## 2026-11-30: as SSMS (1): the SQL boxes are a code editor - colours, line numbers, completion

The owner, after the comparison with SQL Server Management Studio: make it all as SSMS. Item 1 of
the list (the order in "Next, as SSMS" below).

### What it does

The table's and the database's SQL tabs and the Query window are Phai Studio's code editor now
(phai-editor, the one Studio edits code in): SQL keywords, types and functions in their colours,
'strings', "names" / `names` / [names], `--` and `/* */` comments; line numbers; Ctrl+/ comments
lines with `--`. Completion as SSMS's IntelliSense: a word begun opens a list of SQL's keywords
and functions, the database's tables and views and their columns; after `table.` that table's
columns (its name in any case, quoted or not). Ctrl+Space opens it too.

### How (Phai Studio d2711b3)

- phai-form: a textarea's `language` (`text`, `sql`, `rust`, `css`, `toml`). A code language makes
  the generated code create phai-editor's editor in its place - still a `TextBox`, because the
  editor now answers what a Windows edit box answers (WM_GETTEXT / SETTEXT with CR LF,
  EM_GETSEL / SETSEL / REPLACESEL in UTF-16 places, EM_UNDO / CANUNDO, EM_SCROLLCARET), so the
  program's code, `win::text_of` and the tests' WM_SETTEXT / EM_SETSEL work as before. Framed as a
  text box. Studio (saving the form, or `--gen`) names `phai-editor` in the project's Cargo.toml.
- phai-editor: `Language::Sql`; `set_words`, `set_members` (completion with no language server);
  `set_language`, `set_framed`.
- dbstudio: `sql_words.rs` - a database's words (keywords, functions, tables, views, columns; at
  most 300 tables' columns read), kept per connection and database until the explorer is read
  again; given to the three boxes.

### Not done

- Aliases: after `c.` (FROM customer AS c) no columns - only a table's own name is known.
- The read-only SQL boxes (Structure's "The SQL it runs", the field page's) stay plain: the editor
  has no read-only mode yet.
- The web version of a form keeps a plain textarea for `language`.

### Tests

phai-editor: SQL tokens (`sql_keywords_names_strings_and_comments`), the edit-box messages
(`it_answers_as_an_edit_box`), its own words and a table's columns after `table.`
(`its_own_words_and_a_tables_columns`). phai-form: `a_textarea_with_a_language_is_a_code_editor`.
Studio: `a_library_is_named_once`. dbstudio: `sql_words::a_databases_tables_and_columns`; the SQL
tab's window test now runs on the editor (templates, `<<` at the caret, a double-click, Format,
Go) and passes unchanged.

### Next, as SSMS (the owner's word: all of it)

2. Results: several result sets, a Messages tab, results as text.
3. The execution plan (EXPLAIN QUERY PLAN).
4. Query history.
5. The explorer: indexes and triggers; Script as CREATE / DROP / SELECT / INSERT.
6. A database diagram (tables and their foreign keys).
7. Backup and restore.
What SSMS has that this engine has no part of (SQL Server Agent, replication, Always On, Profiler)
is not on the list.

## 2026-11-30: as SSMS (2): results statement by statement, Messages, results as text

### What it does

A script run on the table's SQL tab, the database's, or in the Query window shows what SSMS shows:
- each statement its own result set: the first with rows in the grid; with several, a list
  ("Result 2: 3 row(s) affected") chooses which;
- **Messages** under it: a line for each statement - `(1 row(s))`, `(3 row(s) affected)` - the
  error that stopped the script, and `Completed in 0.012 s`;
- **As text**: every set lined up as SSMS's Results to Text (headings, dashes, the rows, each column
  as wide as its widest value up to 60), in the grid's place;
- a statement that fails stops the script; what ran before it is kept and shown (a file's - a
  server's batch is all or nothing, as phai-data talks to it).

### How

- Phai Studio bdd6362: phai-data `Connection::query_sets` -> `Batch { sets, error }`; the file
  engines (SQLite built in, and phai-sql in dbstudio's engine.rs) run statement by statement
  (`FileSession::query_each`).
- Phai Studio, same commit: a control the program hid (`set_visible(false)`, `hide`) stayed hidden
  only until its tab page was shown again - the generated page code showed every control on it.
  Now phai-ui keeps two flags as window properties, hidden by the program and its page away, and
  shows a control only when neither holds (`set_held`, `show_on_page`; codegen uses them).
- dbstudio `results.rs`: Messages, the text, the list's lines, which set first; `Area` drives the
  controls. The forms got the list, "As text", the text box and Messages on both SQL tabs and in
  the Query window (now in its split's lower pane).

### Tests

phai-data `a_scripts_results_statement_by_statement`; phai-ui
`a_control_the_program_hid_stays_hidden_when_its_page_comes`; dbstudio `results` (Messages, text
lined up with Thai); the SQL tab's window test runs a four-statement script with an error third:
Messages exactly, two sets listed, the second chosen, As text with every set, another tab and back
(the text stays, the grid stays hidden), the grid back.

## 2026-11-30: as SSMS (3): Display Plan - servers' plans; the engine's waits as a patch

### What it does

A Plan button beside Go on both SQL tabs, Display Plan (Ctrl+L) in the Query window and in the
Table menu: the plan the database chooses for the query, without running it, as a tree in the
results grid (a step a row, indented, `└─`) and as text, Messages saying the query was not run.
- MySQL / MariaDB: `EXPLAIN FORMAT=TREE`; PostgreSQL: `EXPLAIN` - each line's depth from its
  indent (phai-data `Connection::plan`, Phai Studio f89e6a3).
- A phai-sql file: **not yet** - the Plan says "not supported yet: the phai-sql engine does not
  give a query's plan yet". The engine has no EXPLAIN QUERY PLAN (on its list since 11-28), and
  SQLite's own plan of the same file would be another engine's answer, so none is guessed.

### The engine's plan, as a patch (not applied)

The owner has another session working on the engine, and asked that it not be touched here
unless needed. A way for the engine to give its plan was written and tested, then taken back out
of the engine and kept as `phai-dbstudio/engine-query-plan.patch` (`git apply --check` passes on
2150811): `Database::query_plan(sql) -> Vec<PlanStep { depth, detail }>` - the engine's own
account of a SELECT from its compiled plan (SCAN t; SEARCH t USING [COVERING] INDEX ix (a=? AND
b>?); SEARCH t USING INTEGER PRIMARY KEY (rowid=?); LEFT-JOIN; subqueries, compounds, VALUES;
USE TEMP B-TREE FOR ORDER BY / GROUP BY / DISTINCT), and tests/plan.rs (3 tests, all passed). It
is an API, not the SQL statement: SQLite's EXPLAIN QUERY PLAN numbers its rows by its bytecode,
which this engine does not have, so that statement stays an error. When it goes in, dbstudio's
engine.rs `plan` becomes one line (`self.0.query_plan(sql)` mapped to (depth, detail)).

### Tests

phai-data `plans_become_steps_with_depths` (MySQL's tree, PostgreSQL's with details under a step,
SQLite's rows by their parents, and the built-in SQLite's real plan through `Connection::plan`);
dbstudio `results::a_plan_as_a_tree`; the SQL tab's window test asks for a file's plan and gets
"not supported yet".

## 2026-11-30: as SSMS (4): query history

Every script run (the table's and the database's SQL tabs, the Query window) is remembered in
`history.txt` beside the connections (when, where, how long, what came of it, the SQL; the latest
1000). History... beside Plan (and Ctrl+H in the Query window) opens the Query History window
(history_window.phf, made in Phai Studio's form format): the queries the latest first, found by
every word typed (in the SQL, where it ran, or its result), the one chosen shown whole in a code
editor below (it may be changed there before it is used); Use puts it back in the SQL box the
window was opened from, Open in a Query Window opens it in a new one on that connection; Delete,
Clear History... (asked first). Nothing in the engine.

Tests: dbstudio `history` (a line written and read back with tabs, line ends and backslashes;
found by words, the latest first; the first line); window test `queries_run_are_remembered`: two
queries run, History lists both (the latest first), found by "id = 3", Use, the SQL box has it.

## 2026-11-30, afternoon: as SSMS (5): indexes and triggers in the explorer, Script Table as

### What it does

- Under each table in the explorer, after its fields: **Indexes (n)** with each index (its columns,
  "unique") and **Triggers (n)** with each trigger, as SSMS's folders; a folder is there only when
  the table has some. An index chosen shows the table's Structure tab (where its indexes are).
- The explorer's menu: **Script Table as** > CREATE / DROP / DROP And CREATE / SELECT / INSERT /
  UPDATE / DELETE To New Query, each opening a Query window with the script. On an index or a
  trigger: **Script as CREATE To New Query** and **Delete...** (asked first). Each item is offered
  only where it fits (the menu's `opening` event).
- What the scripts are, as SSMS writes them: CREATE is the table and then its indexes and
  triggers - a file's statements as they were written (sqlite_master), MySQL's SHOW CREATE TABLE
  (indexes and foreign keys in it) and its triggers, PostgreSQL's design (columns, defaults,
  identity, primary and foreign keys) with pg_get_indexdef and pg_get_triggerdef; a view's CREATE
  VIEW. INSERT and UPDATE are templates: `<name, TYPE>` where each value goes and
  `WHERE <search condition>`, so they do not run until written (an identity column, and SQLite's
  lone INTEGER PRIMARY KEY, left out of INSERT as SSMS leaves an identity out).

### How

- Phai Studio: phai-data `script.rs` (`triggers`, `index_script`, `drop_index_script`,
  `drop_trigger_script`, `create_script`, `drop_script`, `drop_create_script`, `select_script`,
  `insert_script`, `update_script`, `delete_script`); phai-ui's glyphs INDEX and TRIGGER;
  `popup::answer` - a test's menu answer (PHAI_MENU_ANSWERS) chooses only what a person could:
  an item the program hid or greyed is not there.
- dbstudio: `Item::Part` (the folders, an index, a trigger) in main_window.rs; the menu items and
  `explorer_menu_opening` in main_window.phf, its code written again by `phai-studio --gen`.

### Not done

- MySQL triggers with BEGIN ... END are scripted as one statement; the Query window sends a
  script to a server as it is, so it runs, but `mysql` the client would need DELIMITER.
- PostgreSQL's CREATE leaves out CHECK constraints and comments (the design holds neither).
- Script as ALTER, and scripting to a file or the clipboard (SSMS's other targets), are not here.

### Tests

phai-data `templates_in_ssms_shape`, `a_sqlite_table_scripted_and_made_again` (a table with an
index and a trigger scripted; DROP And CREATE run: the index and the trigger are back and the
trigger works; a template does not run); phai-ui `an_answer_is_only_what_a_person_could_choose`;
window test `a_table_scripted_and_its_indexes_and_triggers` (the folders in the explorer; the
index's item not offered on a table; CREATE with the index and trigger; INSERT without the key;
the index's own CREATE; the trigger deleted, integrity_check ok). dbstudio 28 unit and 21 window
tests ok.

## 2026-11-30, noon: the server is phai-sql-server (PhaiSQL Server); three databases side by side

### The name (the owner's word)

- The program is `phai-sql-server` (src/bin/phai-sql-server.rs, was phai-dbserver.rs); people see
  it as **PhaiSQL Server**, the engine as **PhaiSQL** (one word, as MySQL / PostgreSQL; never "Phai
  SQL Server", which reads as Microsoft's). File and command names stay lower case.
- `phai-sql-server --version` (or -V): `PhaiSQL Server 0.1.0 (phai-sql-server; MySQL protocol,
  reported as 8.0.27-PhaiSQL-0.1.0)`. The version is Cargo.toml's (`server::PRODUCT_VERSION`); the
  string clients see is `server::VERSION` = "8.0.27-PhaiSQL-" + that (was "8.0.27-phai-sql-0.1"):
  clients still read 8.0.27 first and pick their syntax by it. The start-up line names it too.
- Every mention outside HANDOFF changed (CLAUDE.md, blueprint, facts, docs/bench-mysql, fuzz,
  server comments, tests/server.rs, phai-dbstudio's accounts test). Older HANDOFF sections keep the
  old name as history. An old target/release/phai-dbserver.exe may still be there from earlier
  builds: anything that starts it by that name (the phpMyAdmin set-up on 3307) needs the new name.
- Tests: tests/server.rs 6/6 with the real mysql, mysqldump, PHP mysqli/PDO, phpMyAdmin and TLS;
  the library's unit tests 43/43; phai-dbstudio `accounts_on_phai_sql_server` ok.

### SQLite, phai-sql, PhaiSQL Server and MySQL on the same work

docs/compare-3-databases.md (Thai). examples/bench_same_work.rs runs docs/bench-mysql/bench.php's
work (100,000 rows) in-process on SQLite 3.54.1 or phai-sql, rollback journal or `--wal` (the
server opens every new database in WAL mode, src/server/session.rs). All four in one sitting on
the idle machine. In short: phai-sql ahead of SQLite on writes and aggregates both modes; PhaiSQL
Server ahead of MySQL everywhere but id lookups (even).

### Found, not done

- **(Fixed the same afternoon: see "speed after review step 1" below.)** **Point lookups in WAL mode, embedded: SQLite is 2.9x faster** (20,000 lookups by id: 0.119 s
  against 0.340 s; about 6 against 17 microseconds each; by index 1.15x). In rollback mode phai-sql
  is ahead (0.847 against 1.297 s), so the cost is in starting a WAL read per statement
  (wal_begin_read / the wal-index), not in the B-tree. The next speed item.
- Embedded RAM is higher than SQLite's (45 against 31 MB at 100,000 rows in WAL mode).

## 2026-11-30, afternoon: as SSMS (6): the database diagram

### What it does

View > Database Diagram (Ctrl+G; Diagram on the toolbar; the explorer's menu) opens the chosen
database's diagram in a window of its own (diagram_window.phf), as SSMS's Database Diagrams:
each table a box - its name, its columns with their types, a key beside the primary key's, a link
beside a foreign key's - and a line from each foreign key's column to the column it refers to, a
crow's foot at the referring end (many) and a bar at the other (one). Laid out by how the tables
refer to each other: a table that refers to no other at the left, each other one right of those
it refers to and near them, a layer taller than 1400 px going on in another column, tables no
foreign key touches at the right. Lines leaving a table across one gap are spread apart; boxes
one above the other are joined round their right; a key to its own table loops on the right.
A box is dragged with the mouse (it comes on top; the line follows); dragging the space around
moves the view, so does the wheel (Shift: across). Arrange Tables lays them out again; Save as
Picture... writes the whole diagram to a PNG. Views are not drawn (they have no keys); at most 300
tables, the rest said to be left out.

### How

- Phai Studio, phai-ui: `PaintEventArgs::draw_rect`, `text_size` / `text_size_bold`,
  `draw_text_bold`, `draw_glyph`; `paint::picture` draws into memory without a window (RGBA) and
  `shot::save_png` writes it; `Control::set_capture` / `capture` (WinForms' Capture), not taken
  while a test drives the program quietly. docs/phaiform.md has them.
- dbstudio: `diagram.rs` (the model read from phai-data's table designs, measuring, layout,
  hit-testing, routing, drawing) and `diagram_window.rs`.

### Not done

- Where boxes were moved is not remembered (SSMS keeps a diagram in the database); no scroll bars
  (the view is dragged); no zoom; tables are not added to or taken from a diagram, nor keys made
  by drawing a line.

### Tests

dbstudio `tables_left_of_those_that_refer_to_them` (layers, no two boxes overlapping, the tables
no key touches at the right), `a_box_found_dragged_over_and_lines_routed` (hit-testing, raising,
the routes across, round, and to itself), `drawn_where_the_boxes_are` (drawn in memory with the
real font; `PHAI_SHOT=<file.png>` keeps the picture to look at); phai-ui `drawn_on_a_picture_in_memory`;
window test `a_database_diagram_drawn_dragged_and_saved` (two tables and their key; a box chosen
and dragged, the space around clicked, saved as a PNG, laid out again). dbstudio 31 unit and 22
window tests ok, clippy clean; phai-ui 84 ok.

Also fixed: the window test `queries_run_are_remembered` failed once in the whole suite - two
queries can say the same words to the hundredth of a second, and it waited for the words to
change; the words are cleared before each query now.

## 2026-11-30, afternoon: as SSMS (7): back up and restore a file - the list done

### What it does

File > Back Up... and Restore... (and on the explorer's menu), as SSMS's Back Up and Restore
Database, for a phai-sql file:

- **Back Up**: the file as it is at one moment copied into a new file (`shop-20261130-1530.bak`
  offered), with phai-sql's `Database::backup_to` (page by page, a WAL's changes in it, encrypted
  with the same key); its key slots (`-keys`) beside the copy, so the same people open it; the
  copy then opened and checked (integrity_check) and its tables counted.
- **Restore**: asked first; the backup checked (it must open with the connection's password and
  be whole); refused while the file, its -wal or its journal is open in any program (Windows
  lets a file be opened with no sharing only when no one else has it); the file as it is now is
  kept beside it (`shop.before-restore-20261130-1530.phdb`, with its -wal, -shm, -journal and
  -keys, so an old WAL is never played over the restored file), then the backup copied in its
  place (written beside first, then renamed: the file is not touched until the copy is whole).
- A server is refused with a word: its backup is its own tool's (mysqldump, pg_dump); Export as
  SQL writes its tables and rows but not its views, triggers or routines, and does not order its
  foreign keys, so it is not called a backup here.

### Not done

- Restore through the engine's pager while others have the file open: ENGINE-NEEDS.md item 2.
- Servers' backup and restore; SSMS's differential and log backups, backup sets in one file,
  and a schedule (SQL Server Agent) have no part here.

### Tests

dbstudio `a_plain_file_backed_up_and_restored` and `an_encrypted_file_backed_up_and_restored`
(WAL mode: backed up, changed, refused while a program holds the file, restored: the rows as
backed up, the changed file kept with its WAL; plain files checked by SQLite itself, encrypted
ones by phai-sql and opened only with the password), `a_server_is_refused_with_a_word`; window
test `a_file_backed_up_and_restored` (backed up, rows deleted on the SQL tab, restored, the rows
back, the file from before the restore kept, all three whole for SQLite). dbstudio 34 unit and 23
window tests ok, clippy clean.

### The SSMS list

Items 1-7 of "Next, as SSMS" are done (1-4 this morning, 5-7 this afternoon). What waits on the
engine is in phai-dbstudio/ENGINE-NEEDS.md: the query plan (a patch, still applying to d2ca29b),
a restore into an open file.

## 2026-11-30, night: a query's plan in the engine (Display Plan for a phai-sql file)

The owner's word, once the engine was free again (1128652): dbstudio's ENGINE-NEEDS item 1 put in.

**What was done**
- `Database::query_plan(sql) -> Result<Vec<PlanStep { depth, detail }>>` (src/database.rs),
  `pub use sql::exec::PlanStep` (src/lib.rs), and `describe` on `SelPlan` / `CorePlan` / `Level`
  with `plan_of` (src/sql/exec.rs, beside `compile_select`): the compiled plan's choice for each
  table in SQLite's EXPLAIN QUERY PLAN words - SCAN t; SEARCH t USING [COVERING] INDEX ix (a=? AND
  b>?); SEARCH t USING INTEGER PRIMARY KEY (rowid=?); LEFT-JOIN; subqueries, recursive CTEs,
  table-valued functions, compounds (COMPOUND QUERY, LEFT-MOST SUBQUERY, UNION USING TEMP
  B-TREE...), VALUES (SCAN n CONSTANT ROWS), USE TEMP B-TREE FOR ORDER BY / GROUP BY / DISTINCT.
- An AI's or a guest's connection: the SELECT goes through `guard::check_select` first, as
  `query_each` does - what it may not run, it may not plan (the same error).
- Phai Database Studio's Display Plan (SQL tab, Query window) shows it for a phai-sql file
  (phai-dbstudio/src/engine.rs `plan`); before, it said "not supported yet".
- The old engine-query-plan.patch is gone. It had stopped applying only because the engine's files
  have CRLF line ends and the patch LF; the code it hooked into (Access, Level, CorePlan) had not
  changed with the speed work.

**As SQLite does it**: SQLite's EXPLAIN QUERY PLAN is a statement whose rows are numbered by its
bytecode (`id`, `parent`). This engine has no bytecode, so the statement stays refused and the plan
is an API - the words the same where they say the same thing.

**Not done**: UPDATE / DELETE's plans (their WHERE uses the same access choice, by another path);
subqueries inside expressions. The fast paths for count(*) and plain aggregates over one table
read the rows the plan names (SCAN t), only faster, so the plan stays true for them.

**Tests**: tests/plan.rs (4: each access, joins/sorts/compounds, only SELECT, a restricted
connection). The whole suite ok (46 test binaries). Phai Database Studio: 34 unit and 23 window
tests ok (the SQL tab's scenario checks `SEARCH customer USING INTEGER PRIMARY KEY (rowid=?)` and
a DELETE refused with "SELECT only"); clippy clean. No soak: wal.rs, pager.rs and the B-tree writer
are untouched. dbstudio never named the server `phai-dbserver`; only examples/bench_same_work.rs's
comments and old HANDOFF sections still do.

## 2026-11-30, night: Phai Database Studio - Tools > Options, as SSMS's; the SQL box framed

The owner asked for a border round the SQL box, then for a Tools menu with Options "to adjust
things like the font, just as SSMS".

**The SQL box's border**: phai-editor drew a frame, but in the theme's --border (#d4d4d4), which
can't be seen on white, and inside the client area (the scroll bar outside it). Now (Phai Studio
2de79ac) the frame is outside the client area, round the scroll bars, in the grey Windows draws
round an edit box (#7a7a7a, as the Fields and Messages boxes beside it), and the theme's edit:focus
colour while it has the keyboard. Checked by a picture of the SQL tab (selftest sql_tab, PHAI_SHOT).

**Tools > Options** (options.rs, options_window.phf/.rs; T&ools menu after View, as SSMS's): a
tree on the left, a page on the right, OK / Cancel / Reset All. Settings are kept in settings.txt
as `option.<name> = value`. Each is applied as soon as OK is pressed:
- Environment > General: the language, English or Thai. The menus, tabs and explorer change at
  once (relabel); `--thai` on the command line still shows Thai for that run.
- Environment > Fonts and Colors: "Show settings for" Text Editor (the SQL boxes, through
  phai-editor's prefs and font size), Grid Results (the results' grids, Browse, Search, Edit
  Rows; WM_SETFONT) and Text Results (results as text and Messages). Each has a font, a size and a
  sample.
- Text Editor > SQL: line numbers, the matching bracket, tab size, insert spaces or keep tabs.
- Query Execution: the rows a result keeps (SET ROWCOUNT, phai-data result_rows; 1000 as before).
  The execution time-out stops a statement on a phai-sql file (the engine's set_time_limit). It
  doesn't set a server's timeout; the page says so.
- Query Results: results to the grid or to text first; a sound when a query is done; the grid's
  copy with its headings; Results to Text's output format (aligned, comma, tab, space), headings
  on or off, the most characters per column (60 as before).
- Object Explorer > Commands: Select Top <n> Rows (its menu item says the number), Edit Top <n>
  Rows (Binding::load_top), rows on a page of Browse.

The defaults are how the program looked before, so nothing changes until someone changes it. What
Phai Studio gained for it (a8a679f): tabs `tab_strip = false`, `ui.set_item_text`,
`win::font_names` / `font_face`, phai-data's result_rows / table_rows_top / Binding::load_top.

**Not done**: an open Query window takes new fonts and its language when it is next opened (the
SQL box's font follows at once); colours (SSMS's Fonts and Colors also sets them) and a dark theme;
SSMS's batch separator, script options and designer options (nothing here acts on them yet).

**Found**: the window tests checked only the program's exit code, so a program that ended before
its scenario finished still passed. Every scenario now prints "selftest <name>: done" at its end,
and tests/windows.rs requires it; all 24 scenarios do. (I first blamed phai-ui's shot::save for
the early exit. That was wrong, and it is corrected in the next section: the scenario's picture
used PHAI_SHOT, a variable phai-ui already uses.)

**Tests**: options::tests::kept_and_read_back; results::tests::results_as_text_as_options_say;
window test options_are_chosen_taken_and_kept (a page found by the tree; Thai, results to comma
text, 2 rows kept, Select Top 7, the grid in Consolas: the Thai menus, "เลือก 7 แถวแรก", the grid's
font, the query's text with 2 rows of 3, settings.txt; Options again shows them, Reset All then
Cancel changes nothing); phai-data a_tables_first_rows_as_many_as_asked. dbstudio: 36 unit and 24
window tests, clippy clean; phai-ui 84, phai-form 57, phai-editor 54, phai-data 27.

## 2026-11-30, night: Phai Database Studio 1.0.0 - a dark theme, colours, Help > About; open windows take Options at once

The owner asked for colours and a dark theme, version 1.0.0, and a Help menu with an About like
PhaiDesk's. Open Query windows should take new settings at once, not when they are next opened.

**Dark theme** (theme-dark.css beside theme.css): Phai's dark sheet with the program's red lifted
for a dark grey; the pane strips, paging buttons, tree and grids follow. Environment > General >
Color theme: Use the Windows setting (AppsUseLightTheme), Light, Dark. The choice holds for every
window, including one opened later, because Phai Studio gained `theme::set_program` (c3db6cd). A
form's own sheet and the debug-build theme watcher no longer replace it.

**Colours** (Fonts and Colors > Display items): Keyword, Type, String, Number, Comment (the SQL
boxes, `--code-*`) and Accent (the program's red; its hover and pressed shades follow). Choose...
opens Windows' colour box; Default returns to the theme's own colour. The swatch shows the colour
the chosen theme would use. Colours are kept as `option.color.<name>`. The program's sheet is
light or dark, plus `:root { ... }` with the chosen colours.

**Colours in the forms follow the theme**: the forms' fixed colours are now theme variables
(`var(--grid-header, #fbeeee)`, `--grid-alt`, `--pane-back`, `--pane-line`, `--diagram-back`).
Phai Studio gained `var(--name)` for form colours, read again when the theme changes. The database
diagram takes its colours from `--diagram-*` too, in both themes.

**Open windows take Options at once**: `options::on_change` holds a callback for each open Query,
Edit Rows and Diagram window. It sends each one its own work (begin_invoke): words in the new
language (relabel), the theme, the results' fonts, its title. A callback is dropped once its
window is gone. The main window relabels when the language, theme or colours change.

**Version 1.0.0** (Cargo.toml). **Help > About Phai Database Studio**: a Windows message box, as
PhaiDesk's. It gives the name and version (from CARGO_PKG_VERSION), what the program is, its files
(SQLite 3, SQLCipher 4 when encrypted), Monrak Net, https://phai-sql.monrak.net, © 2026 Monrak Net,
and "Made with Phai Studio.". Everything is in Thai too.

**Also**: the As text boxes are wider (the Thai words were cut off). The scenarios' pictures now use
PHAI_SELFTEST_SHOT: PHAI_SHOT is phai-ui's own variable, which photographs the first window after
800 ms and ends the program. That was the "shot::save ends the program" I wrongly reported before.

**Not done**: in the dark theme the grids' lines stay light, because Windows draws a ListView's
grid lines in a colour that can't be changed. Two kinds of words don't change language until they
are next written, both made when the window was: a grid's column headings set from the form, and
the paging bar's "Rows per page".

**Tests**: options::tests::the_theme_with_the_colours_chosen. Window test
the_dark_theme_and_a_colour_are_taken_by_every_window covers:
- Help > About shows "Phai Database Studio 1.0.0".
- With a Query window open, Options sets Dark, the keyword colour #ff8800 (from the colour box,
  PHAI_COLOR_ANSWERS) and Thai.
- The program's theme is then dark with that colour, and the open Query window's menu is in Thai
  ("รัน").
- A second Query window opened afterwards keeps the dark theme.
- settings.txt keeps all of it.

Pictures of the dark main window and Query window were checked. dbstudio: 37 unit and 25 window
tests pass, and clippy is clean. Phai Studio's library tests pass.

## 2026-11-30, late night: Phai Database Studio - SQL Lessons, in Thai and English (Help > SQL Lessons, F1)

The owner asked for SQL lessons in Thai and English, as a gift to whoever wants to learn: clear
examples to follow on the practice data, the story told first (what SQL is, where to start), as
Phai Studio's own guide does, with pictures of the program and a way to try SQL from the guide.

**The practice data** (lessons.rs `PRACTICE_SQL`) is a small shop: category (4), product (12),
customer (10, two with no phone, two who never ordered), orders (15: paid, shipped and cancelled)
and order_item (28). It is a phai-sql file of its own, `lessons\practice.phdb` beside the
settings. Reset Practice Data makes it again.

**18 lessons**, each with a title, explanation, example, exercise and answer in both languages:
1. SELECT
2. WHERE
3. AND / OR / IN / BETWEEN
4. LIKE and NULL
5. ORDER BY / LIMIT
6. Calculations and AS
7. Aggregates
8. GROUP BY / HAVING
9. JOIN
10. LEFT JOIN
11. Subqueries
12. CASE
13. INSERT
14. UPDATE / DELETE
15. CREATE TABLE and its rules
16. Indexes and the plan (SCAN, then SEARCH ... USING INDEX)
17. Transactions
18. Views and WITH

**Check My Answer** runs the learner's SQL and the lesson's answer, each on a fresh copy of the
practice data, then compares them:
- the rows (order-free, or in order where the lesson asks for it);
- or, for a change, a query run afterwards (Check::After).

When they differ it says why: a different column count, a different row count, the first row that
differs, rows right but in the wrong order, or the error. Another way to the same rows passes.

**The guide** (guide.rs): web pages made each time the window opens, in the language the program
shows, into `lessons\guide\`. The story comes first:
- What SQL is: database, table, row, column, primary key; what SQL does, by lesson.
- Where to start: the Lessons window with its picture, step by step, the buttons, how to learn.
- The practice shop: its diagram, drawn by Database Diagram's own code; every table with its rows;
  the CREATE statements.

Then each lesson: its explanation, its example with a **Try it** button, and the rows that example
really gives, run on the practice data by phai-sql as the page is made. Lesson 15's example says
how it stops (UNIQUE). Then the exercise. The look follows Phai Studio's guide (a sidebar, light
and dark), in the program's red. In an ordinary browser, Try it copies the SQL.

**The window** (lessons_window.phf, designed in Phai Studio):
- The pages on the left, the page itself in WebView2 on the right, and under it the SQL box, Run,
  Plan, Example, Check My Answer, Show Answer and Open in a Query.
- What came out shows in a grid with a line of words: green when right, red when not yet.
- A page's Try it button sends its SQL to the window (WebView2 postMessage); it goes into the box
  and runs.
- The page reached is remembered. Language and theme changes are taken at once (the pages are made
  again).

Phai Studio gained the page-to-program messages (0e3ba0a). dbstudio turns on phai-ui's `browser`
feature: webview2-com was already on this computer, nothing was downloaded. Its build.rs copies
WebView2Loader.dll, Microsoft's redistributable that webview2-com-sys brings, beside the program.
On a first clean build the DLL may not be built yet when build.rs runs; a warning says so, and the
next build copies it.

The pictures of the Lessons window in the guide (guide/lessons-window-en.png and -th.png) were
taken by the `lessons_picture` scenario (`--thai` for the Thai one, PHAI_SELFTEST_SHOT) and
shrunk to 1100 pixels wide.

**Not done**: the lessons teach the SQL that SQLite and phai-sql share. MySQL's and PostgreSQL's
differences (AUTO_INCREMENT, SERIAL, LIMIT and OFFSET forms) are mentioned only as "the details
differ". There are no pictures of the other windows in the guide yet.

**Tests**:
- lessons::tests: every example runs on phai-sql and gives rows (lesson 15's stops at UNIQUE, on
  purpose), and every answer passes its own check. Wrong answers are told why, other right ones
  pass, and the order is named when it is the fault.
- guide::tests::the_guide_is_made_in_both_languages.
- lessons_window::tests::a_file_as_an_address.
- Window test the_sql_lessons_are_run_checked_and_reset, which goes through:
  1. the guide opens on "What SQL is", then lesson 1's page;
  2. the page's Try it runs the example;
  3. a wrong answer gets "Your rows have 1 column(s); the answer has 2", then Show Answer passes;
  4. Next;
  5. lesson 16's plan is a SCAN, then a SEARCH after Run makes the index;
  6. after Reset, a SCAN again.
  It also checks that the practice file passes SQLite's integrity_check and has its 28 items, the
  page reached is remembered, and the guide's pages are there.

dbstudio: 42 unit and 26 window tests pass, and clippy is clean. Phai Studio's libraries pass.

## 2026-11-30, late night: the SQL guide shows the program's other windows

The owner asked for pictures of the other windows in the guide.

**What was done**: seven windows, each photographed on the practice data in English and in Thai
(guide/*-en.png, *-th.png, shrunk to 1100 pixels wide, about 1.6 MB in all):
- the main window (Explorer and Browse)
- the Structure tab
- the SQL tab with a JOIN run
- a plan (SCAN order_item)
- the Database Diagram
- Edit Rows
- a Query window with lesson 10's LEFT JOIN

"Where to start" gained a section on opening the practice data in the main window (File > Add
Connection, `%APPDATA%\Phai Database Studio\lessons\practice.phdb`), with the main window, the
SQL tab and the Query window shown. Each lesson where a window does the same thing shows it under
the example, as "In Phai Database Studio":

| Lesson | Picture |
|---|---|
| 1 | Browse |
| 9 | the SQL tab's JOIN, and the diagram |
| 10 | the Query window |
| 13, 14 | Edit Rows |
| 15 | Structure |
| 16 | the plan |

**How they are made again**: guide/take_pictures.py (Pillow). It makes the practice file with
sqlite3 from lessons.rs's PRACTICE_SQL. It starts the built program on it twice: as it is, then
with `--thai`. Each run uses selftest `guide_pictures`, which finds every menu item and window
title by the program's own words in that language (t()). Then it shrinks the pictures into guide/.

The Lessons window's own pictures (lessons-window-en/th.png) come from selftest `lessons_picture`:

```
PHAI_SELFTEST_SHOT=<png> phai-dbstudio.exe <a .phdb> [--thai] --selftest lessons_picture
```

`PHAI_SELFTEST_PAGE=2` photographs the practice-data page instead.

**Tests**: guide::tests checks the pictures are written and placed (Where to start, lessons 15 and
16). dbstudio: 42 unit and 26 window tests pass, and clippy is clean.

**Seen, not changed**: the Query window's menu "Query" has no Thai.

## 2026-12-01: Phai Database Studio is its own repository

The owner asked for Phai Database Studio to be a project of its own, apart from phai-sql.

**What was done**:
- This repository, `D:\Project.Rust\phai-database-studio`, made from phai-sql's `phai-dbstudio/`
  with its history: the 33 phai-sql commits that changed that folder, oldest first, each as a
  commit of the folder alone, with the same author, dates and message (a small script with
  `git commit-tree`; `git subtree split` would have taken most of an hour on Windows). The last
  commit's tree is the folder's tree at phai-sql's HEAD, byte for byte.
- Cargo.toml finds the engine at `D:/Project.Rust/phai-sql` instead of `..`; Phai Studio's crates
  as before (`D:/Project.NET/phai-studio/crates/...`). The crate and the program keep their name,
  `phai-dbstudio` / `phai-dbstudio.exe`, and the settings folder stays `%APPDATA%\Phai Database
  Studio`: nothing a user has changes.
- CLAUDE.md and AGENTS.md of its own; this HANDOFF made of phai-sql's sections about the program.
- phai-sql: `phai-dbstudio/` taken out; its CLAUDE.md points here; docs/brand/make_logos.py writes
  the icon into `../phai-database-studio`. The garden in AGENTS.md (phai-sql, Phai Studio, Phai OS,
  here) has a row for this repository.

**Not done**: no repository on GitHub yet, and nothing pushed: the owner decides. Building here
still needs phai-sql and Phai Studio in those two folders; another machine needs them there too,
or the paths changed to git dependencies.

**Tests**, here, against phai-sql's and Phai Studio's folders as they are: 42 unit and 26 window
tests pass, and clippy is clean.

## 2026-12-02: Phai Studio's new path; the Query menu in Thai

**What was done**:
- Cargo.toml and CLAUDE.md name Phai Studio at its new place, `D:\Project.Rust\phai-studio`
  (moved from D:\Project.NET on 2026-12-01; the old path is a junction, so the build worked
  before too, but the new path is the one to write). Earlier sections of this HANDOFF keep the
  old path, as written at the time.
- AGENTS.md: the shared sections (The owner, Standing rules, Why Phai exists, The garden) copied
  again from `D:\Project.Rust\CLAUDE.md`, which had moved on (a proposal rather than questions,
  passwords.txt, the garden with Phai Studio and Phai Suite under D:\Project.Rust).
- The Query window's menu "&Query" is "&คิวรี" in Thai, as the program says คิวรี elsewhere
  ("หน้าคิวรีใหม่", "การรันคิวรี"); it is no longer in text.rs's KEEP. The window's title stays
  "Query", the name the Thai text uses for it ("หน้าต่าง Query").
- The section before this one said "no repository on GitHub yet": it is there now,
  kirati-ai/phai-database-studio, and main was pushed (9973ba4).

**Still open**: ENGINE-NEEDS item 2 (a restore into an open file) waits for the engine to be free.

**Tests**: 42 unit and 26 window tests pass, and clippy is clean. They were run against phai-sql
as committed (49299a0, copied out with `git archive`), not its folder: another session had
phai-sql's `src/sql` half changed (a `with` field in `ast::Stmt`), and it did not build then.

## 2026-12-02: the title bar says "Phai Database Studio 1.0"

The owner asked for the version in the title bar.

**What was done**: main_window.rs `title()` gives "Phai Database Studio" and the version as
people say it, major.minor from Cargo.toml (`CARGO_PKG_VERSION_MAJOR` / `_MINOR`), so 1.1 will
say 1.1 by itself; the main window takes it when it is loaded. The form's own title (.phf) stays
"Phai Database Studio", what Studio shows while designing. Help > About keeps the full 1.0.0.

**Tests**: selftest `field` waits for the main window's title to be exactly "Phai Database
Studio 1.0". 42 unit and 26 window tests pass and clippy is clean, this time against phai-sql's
folder as it is (it builds again; another session's changes in src/sql are still uncommitted).
The window tests took 617 s instead of about 113 s: other work was running on the machine.

## 2026-12-02: more databases - MariaDB and the others of the MySQL / PostgreSQL families, SQL Server, MongoDB (Firebird and Redis to come)

The owner asked for Phai Database Studio to connect to every database: (A) the servers that speak
MySQL's or PostgreSQL's protocol, (B) protocols of their own - Firebird and SQL Server, (C) data
that is not SQL - Redis and MongoDB. "Do all of A, B and C; don't ask back."

**What was done**:
- phai-data (D:\Project.Rust\phai-studio, its own commits there) has four more kinds:
  `Kind::Firebird`, `SqlServer`, `Redis`, `MongoDb`, each a driver of its own file behind the
  same calls (connect, query, execute, databases, tables, columns, rows, plan, begin / commit /
  rollback; Redis's and MongoDB's own edits by key); `Kind::is_sql`; `Connection::page_clause`
  and `page_sql` (LIMIT / OFFSET, OFFSET ... FETCH for SQL Server and Firebird, a find for
  MongoDB) and `mark` public (SQL Server's `@Pn`).
- **SQL Server** (tds.rs, TDS 7.4 from [MS-TDS]): PRELOGIN with TLS inside it, LOGIN7, batches,
  sp_executesql for values, every common type (varchar by the collation's code page: 874 Thai,
  1252, UTF-8), SHOWPLAN_TEXT, transactions. Checked byte for byte against the spec's own
  examples and end to end against a mock server over TCP and TLS; **not yet against a real SQL
  Server**: this machine has no admin rights to install one. Not done: Windows login, named
  instances (`host\NAME`), cancelling a query.
- **MongoDB** (mongo.rs and mongo/: BSON, SCRAM-SHA-256 / SHA-1, mongosh's words - find with sort,
  limit, skip; insert, update, delete, aggregate, countDocuments, distinct, db.getCollection(...),
  runCommand, show dbs / collections): tested live against MongoDB 9.0.8 (official zip, in
  D:\dev-cache\db-servers\mongodb; PHAI_TEST_MONGO), with a replica set for transactions.
- **MariaDB**: phai-data's tests/compat_live.rs runs the calls this program makes (catalog, Thai,
  edits by key, a transaction undone, a plan) against servers in PHAI_TEST_SERVERS; on MariaDB
  11.4.5 (official zip, D:\dev-cache\db-servers\mariadb, port 3310) it found that MariaDB has no
  `EXPLAIN FORMAT=TREE`: the plan now falls back to EXPLAIN's table there.
- This program: Add Connection's Kind lists 13 servers by name, each with its protocol and usual
  port (connect_dialog.phf, `_ui.rs` written by Studio); Browse, Select Top Rows, the Values tab
  and Search page in each kind's words; the explorer shows a collection's fields from a sample of
  its documents and a Redis key without reading each; the Users tab says another kind keeps its
  own users; Design Table and Script as say plainly that Redis and MongoDB have none.

**Not done**:
- **Firebird and Redis drivers**: firebird.rs and resp.rs are still stubs ("not written yet").
  Starting them as background agents was refused by the session's permission check; they wait for
  the owner.
- Only MariaDB was run of family A. Percona, TiDB, CockroachDB, YugabyteDB and TimescaleDB speak
  the same protocols but were not run here (no Windows builds, or no free licence: CockroachDB
  has not been free software since 24.3).
- No window test drives a MongoDB or SQL Server connection yet; the drivers' own tests do.
- Firebird's and SQL Server's indexes, foreign keys and triggers are not read into Design Table
  and Script as yet (their columns are).

**Tests**: dbstudio 42 unit and 26 window tests pass, clippy clean; phai-data 77 tests pass (23 SQL Server's, 27 MongoDB's: 7 live, run against the
server), compat_live on MariaDB 11.4.5, clippy clean.

## 2026-12-02, later: Redis and Firebird written - every kind in Add Connection now has its driver

The owner said to go on with the two left ("ทำต่อเลย"); they were written in this session.

**What was done** (phai-data, D:\Project.Rust\phai-studio):
- **Redis** (resp.rs): RESP2 and RESP3 from the protocol's specification; AUTH by password or
  ACL user, HELLO 3 when the server has it, SELECT for the database's number; the Query window
  takes commands a line each as redis-cli splits them (quotes, \x escapes); replies as grids
  (value; # and value; field and value; member and score). The explorer lists a database's keys
  (SCAN, at most 1000); a key's rows are what its type holds (string, hash, list, set, sorted set,
  stream), edited by their key (HSET, LSET, ZADD, SREM + SADD, ...). A transaction's writes are kept
  and sent as one MULTI ... EXEC at commit: inside MULTI every command answers QUEUED, so the reads
  an edit needs (a key's type, a field's value) are made first - found by the live test.
  Tested live against Microsoft's Garnet 2.2.14 (official release, D:\dev-cache\db-servers\garnet;
  `GarnetServer.exe --port 6380 --bind 127.0.0.1 --auth Password --password <test password>`;
  PHAI_TEST_REDIS=`host:port:user:password:db`). Redis itself has no Windows build.
- **Firebird** (firebird.rs): wire protocol 13 to 15 from Firebird's documentation; Srp256 / Srp
  login (SRP-6a) and the wire encrypted with Arc4 (the server's default asks for it; RC4 written
  here and checked by its published vectors); attach in UTF8; transactions; statements prepared,
  executed and fetched with messages this driver describes in BLR: every column asked for as
  VARCHAR in UTF8, so the server writes numbers, dates and DECFLOAT as Firebird does - except
  INT128, read as its 16 bytes, because Firebird's own text of an INT128 stops at 32 characters
  (found by the live test; a 39-digit value sent as a parameter is refused the same way, Firebird's
  limit). Blobs are read by segment (text as text, other bytes as 0x hex). Statements split on `;`
  keep BEGIN ... END blocks whole. Catalog from RDB$RELATIONS / RDB$RELATION_FIELDS; the explained
  plan. Tested live against Firebird 5.0.4 (official zip, D:\dev-cache\db-servers\firebird\fb5;
  `firebird.exe -a -p 3050`; database D:/dev-cache/db-servers/firebird/phai_test.fdb;
  PHAI_TEST_FIREBIRD=`host:port:user:password:database`). A Firebird connection's "database" is
  the file's path on the server or its alias; the server cannot list its databases.

**Not done**: no window test drives these kinds yet (the drivers' tests do); Firebird's and SQL
Server's indexes, foreign keys and triggers are not read into Design Table yet; SQL Server still
untested against a real server (no admin rights here to install one).

**Tests**: dbstudio 42 unit and 26 window tests pass, clippy clean; phai-data 95 tests pass (Redis 7, 2 live; Firebird 11, 2 live; SQL Server 23; MongoDB
27, 7 live), clippy clean.

## 2026-12-02, evening: SQL Server tested against a real server - SQL Server 2025 Express

The owner allowed installing SQL Server Express and approved Windows' administrator prompt.

**What was done**:
- Installed from Microsoft's own bootstrapper (signed by Microsoft; its "SQL2022" link now gives
  SQL Server 2025, 17.0.1000): instance SQLEXPRESS, SQL logins, TCP on (a dynamic port: find it
  with `netstat -ano` and sqlservr.exe's PID; 62397 today). The script is
  D:\dev-cache\db-servers\sqlserver\install.ps1; the test `sa` password is in sa.txt beside it.
  The service MSSQL$SQLEXPRESS starts with Windows.
- tds.rs's live test passed against it the first time: Thai in nvarchar and in a Thai_CI_AS varchar
  (cp874), NULL values, a transaction undone, the catalog, a plan, TLS, a wrong password.
- phai-data's tests/compat_live.rs now takes `sqlserver` and checks Browse's page (OFFSET ... FETCH);
  it found one thing: listing the databases and CREATE DATABASE logged into the connection's own
  database, which may not be there yet - they now go through master.

**Tests**: phai-data 95 tests and compat_live against SQL Server 2025 Express pass, clippy clean.

## 2026-12-02, afternoon: an installer, with an icon on the desktop

The owner: "install น่าจะมี icon อยู่หน้า desktop นะ" - Phai Database Studio had no installer at all
(Phai Studio's own offers a desktop shortcut ticked, and this computer has it).

**What was done**, as any Phai Studio program is published (Build > Publish):
- `phai-publish.txt` beside Cargo.toml keeps Publish's answers: Phai Database Studio, Monrak Net,
  a desktop shortcut offered ticked, for this user only (no administrator), no kinds of file taken
  (so .db and .sqlite stay with whatever opens them now). `/publish` is in .gitignore.
- Made through Studio: `phai-studio.exe src\main_window.phf --publishtest` (with PHAI_QUIET=1 and a
  PHAI_SETTINGS_DIR of the test's own) - a Release build, then
  `publish\Phai-Database-Studio-1.0.0-setup.exe` (7.7 MB) and a portable folder. The setup shows the
  program's own icon (Cargo.toml's `[package.metadata.phai] icon`).
- Installed here with `/S` (run it through PowerShell's Start-Process: Git Bash turns `/S` into a
  path and the wizard opens instead): %LOCALAPPDATA%\Programs\Phai Database Studio
  (phai-dbstudio.exe, uninstall.exe), `Phai Database Studio.lnk` on the desktop and in the Start
  menu, and an entry in Settings > Apps (version 1.0.0, Monrak Net). It is left installed.
- WebView2Loader.dll does not need to go along: with the MSVC target webview2-com-sys links the
  loader statically (`WebView2LoaderStatic`); the Release program's imports do not name it, and
  selftest `lessons` passed from the installed folder, which has no such DLL. build.rs still copies
  it beside the program; that copy is not needed.

**Not done yet**: no GitHub Release of the installer (it is on this computer, in publish\); not
signed; not tried on a computer without Visual C++'s runtime (VCRUNTIME140.dll - Phai Studio's own
program needs it too).

**Tests**: selftest `lessons` from the installed program: done.

## 2026-12-02, evening: keys as SQL Server Management Studio's

The owner: "มี short cut เหมือนๆ กับ ssms ไหม" - and the keys the menus showed (F5, Ctrl+L, Ctrl+H...)
did nothing: Phai Studio wrote them on the menus as words only, and phai-ui had no accelerators.

**What was done**
- In Phai Studio (5249b5c), for every program made with it: phai-ui's `keys.rs` reads the key beside
  each menu item and sends its command from the message loop before the box with the focus gets
  it - two-step keys ("Ctrl+K, Ctrl+C"), a greyed item's key left to the box, a text box keeping
  its own keys (letters, Enter, Ctrl+C/V/X/Z/A/Y, Ctrl and the arrows). `keys::alias` gives an
  item another key; `keys::from_key` says where the key was pressed. Alt+Break (and Ctrl+Break)
  cancel a `wait_for`, so a running query stops as SSMS's does.
- Query window, as SSMS: F5, Ctrl+E, Alt+X run; Ctrl+L Display Plan; Alt+Break stops; Ctrl+T /
  Ctrl+D results as text / in the grid; Ctrl+R hides and shows the results; F6 between the SQL and
  the results; an Edit menu - Ctrl+K, Ctrl+C / Ctrl+K, Ctrl+U comment and uncomment,
  Ctrl+Shift+U / Ctrl+Shift+L upper and lower case; Ctrl+F4 closes (was Ctrl+W). History lost
  Ctrl+H (SSMS's Find and Replace).
- Main window: Ctrl+N New Query (was Add Connection, which has no key now, as in SSMS; Ctrl+Q is
  gone), View > Object Explorer F8, the same Edit menu. Pressed in a SQL tab's box, F5 and Ctrl+E
  run it, Ctrl+T / Ctrl+D choose text or grid, Ctrl+G opens no diagram; elsewhere they keep their
  meaning (Refresh, Edit Rows, New Table, Structure, Diagram).
- The other windows' menu keys work now too, as written: Edit Rows (Ctrl+S, F5, Ctrl+N, Ctrl+W),
  Diagram (Ctrl+R, Ctrl+S, Ctrl+W), Lessons (F5, Ctrl+L, F6, Alt+Left/Right).
- The guide's "Where to start" has a table of the keys; Ctrl+Q there became Ctrl+N.

**Not done yet**: SSMS's Ctrl+F5 (Parse), Ctrl+M (actual plan), Ctrl+U (the database box) and
Ctrl+Shift+F (results to a file). The guide's pictures were taken again, the Edit menu on the
menu bars. Not tried by hand with a real keyboard: the tests press keys through the same translate the message loop calls.

**Tests**: phai-ui 4 new (93 pass); here 42 unit and 28 window tests pass (two new:
`shortcuts`, `main_shortcuts`), clippy clean.

## 2026-12-02, evening: drawn clean, and room at the sides

The owner's screen showed the main window opened maximized with old pictures left: the header
read "ClChoChoChoose a table on the left", lines stood beside the empty grid, part of the tabs was
covered. All in phai-ui (Phai Studio 9412395 and the commit after it): controls moved without
Windows copying their old picture (SWP_NOCOPYBITS), a grid's own lines drawn only where the list
has just painted, and the window drawn again whole once its layouts stop. Seen clean here on two
starts after the first fix; the owner saw lines still, which the later two answer - not yet seen
on the owner's screen.

"Not only the paging - every button: not so close at left and right": the main window's right
pane keeps 12 px at both sides (every control there moved in; those held to the right moved
left), the Query window 8 px; the paging bar 8 px from the grid's edges (phai-ui). The guide's
pictures taken again.

**Tests**: 42 unit and 28 window tests pass (twice in a row), clippy clean. Once, in a full run
before these changes, `main_shortcuts` failed and then passed three times alone and in two full
runs: not found why (its message was not kept).

## 2026-12-02, night: the explorer's tree, and Check for Updates

- Lines still stood in the explorer on the owner's screen. Phai Studio 95b1626 makes trees paint
  through Phai's own buffer: the whole client takes the background colour first. The fix was seen
  right on the real screen (items, icons, the chosen row). A quiet drag of the bar did not bring
  the lines back even without it, so it is not proven to be the cause: the owner's screen is the
  test. Selftest `split_drag` (not in tests/windows.rs) drags the bar with mouse messages.
  - PHAI_GROW grows the window first.
  - PHAI_SCREEN_SHOT keeps what the screen shows of the window.
  - PHAI_DRAG_BY and PHAI_DRAG_STEPS set how far and in how many steps.
- "อยากมี check update ด้วย": Help > Check for Updates... through Phai Studio's new phai-update
  (a4665d7): GitHub's newest release of kirati-ai/phai-database-studio, its setup downloaded,
  checked against GitHub's SHA-256, run on Yes, and the program closed. There is also a quiet look
  once a day as the program starts, in the background, saying nothing unless there is a newer
  one; `update_checked` in settings.txt; not while tests run, unless PHAI_UPDATE_CHECK is set.
- **Not done yet**: the repository has no GitHub Release, so the check says "no release on
  GitHub yet". It works for people only once a release with a `-setup.exe` asset is published
  (Phai Studio does it with a GitHub Actions workflow on a tag). There is no Options switch to
  stop the daily look yet.

**Tests**: 42 unit and 28 window tests pass, clippy clean. phai-update's test against GitHub ran.

## 2026-12-02, night: nothing shown before a connection

The owner's screen with the tree fix showed no more lines. Then:
- "When it opens with no database connected, show it empty", then "the explorer too", then
  "the toolbar too". With no connection the main window shows only its menus and status bar:
  no toolbar, no explorer, no tabs (MainWindow::show_nothing / show_sides). File > Add
  Connection is the way in, and clear_details shows everything again once something is chosen.
  With connections but nothing chosen, the tabs are hidden and the heading stays.
- "The app icon doesn't show": the .exe has the red icon (16 to 256 px) and the window sets
  it. The debug build is a console program, so when it was started from PowerShell a console
  window came with it, and the taskbar showed the console's icon. The Release build and the
  installed copy have no console. Start the debug build for the owner with CREATE_NO_WINDOW.

**Tests**: 42 unit, 29 window tests (new: `with_no_connection_nothing_is_shown`, selftest
`empty`), clippy clean.

## 2026-12-02, night: every window opens centred

"Every window that opens should come up centred; then it's the user's to move." The main window
no longer opens maximized: it opens in the middle of the screen at its designed size (`start =
"center"`). Every other form was centred on its owner already. Phai Studio's win.rs now also puts
message boxes in the middle of the window that asks, and keeps a centred window on its owner's
screen. 42 unit and 29 window tests pass, clippy clean.

## 2026-12-02, night: the diagram previewed, printed, saved as PDF

"Can it preview as PDF?" The Diagram menu has new items:
- Save as PDF... goes through Windows' Microsoft Print to PDF and asks nothing more.
- Print Preview... shows the sheet first.
- Print... (Ctrl+P) opens Windows' Print dialog.

The whole diagram goes on one landscape sheet with its name above it, drawn by Phai Studio's new
draw_picture. It stays lines and words, not a picture: sharp at any zoom, and the words can be
searched. Paper takes the light colours (Palette::light) whatever the theme. The `diagram`
window test also saves the PDF and checks it is one. A PDF made here was read with PyMuPDF: one
page, the table and column names as text, no images. Print Preview and Print were not run here,
because they would open windows that take the screen. 42 unit and 29 window tests pass, clippy
clean.

## 2026-12-02, night: Disconnect, and the taskbar's icon

- "Having Open connection means having Close connection too": File > Connect and File >
  Disconnect, also in the explorer's menu. That menu shows Connect on a disconnected connection
  and Disconnect on a connected one.
  - Disconnect, as SSMS's Object Explorer: the connection stays in the list, the explorer shows
    only its name with "(disconnected)", and nothing is read from it until Connect.
  - The disconnected connections are remembered by label in settings.txt (`closed`, separated by
    tabs). A large server left disconnected is therefore not read as the program starts.
  - phai-data keeps no live sessions (each call connects), so there is nothing to close on the
    wire.
  - Window test `a_connection_disconnected_and_connected_again`.
- The taskbar showed a plain icon: Phai Studio's fix, its own HANDOFF has it. The `empty` test now
  checks the window's big and small icons and its class icon.
- **Found, not done**: with the owner's MySQL connection (127.0.0.1, database comache, hundreds of
  tables) the main window takes about a minute to appear. fill() reads every table's definition
  and triggers at start, on the window's thread. It should read a database's tables only when its
  node is opened (as SSMS does), or read in the background. Until then Disconnect keeps a large
  server from being read at start.

**Tests**: 42 unit, 30 window tests, clippy clean.

## 2026-12-02, night: a server read as it is opened

"ทำเลย" to the slow start. The explorer now reads a server as SSMS does:
- At start, a connection lists its databases (one query). Each database shows "Loading..." under
  it, and its tables are read when it is opened.
- A table's fields, indexes and triggers are read when the table is opened.
- This uses Phai Studio's new tree event before_expand (b2ac5c6) and TreeView::remove /
  children. The code is in main_window.rs: `Later`, `add_tables`, `add_parts`, `read_later`,
  `read_now`, `reveal`.
- What was opened is remembered (`opened`, by open_key) and read and opened again after a
  Refresh or a change.
- A choice inside a server's database (fill's `select`) first reads what lies above it
  (`reveal`).
- A file (SQLite / phai-sql) is still read whole at start: it is on this computer.

Measured against the owner's MySQL (127.0.0.1, 16 databases), with selftest `server_explorer`
and a copy of the connections file in a scratch settings folder, reading only:
- explorer filled 1.1 s after start; before this change the window had not appeared at 4 s or
  30 s and did by about 70 s;
- comache opened: 426 tables in 0.16 s;
- its table actaction opened: fields and folders in 0.12 s.

`server_explorer` needs a server, so it is not in tests/windows.rs. Run it as:
`PHAI_OPEN_DB=<db> PHAI_DBSTUDIO_SETTINGS=<folder with connections.txt> phai-dbstudio.exe --selftest server_explorer`.

**Tests**: 42 unit and 30 window tests pass (files: unchanged behaviour), clippy clean.

## 2026-12-02, night: phai-dbstudio.monrak.net

"I want this project on the web, phai-dbstudio.monrak.net", in the red theme. It is up:
https://phai-dbstudio.monrak.net/.
- **site/**, after Phai Studio's site:
  - Its site.css is recoloured red (the tokens keep their old names: `--green` is the brand
    colour). Its site.js, thai-wrap.js and tabler-icons are copied.
  - The logo is the program's 256 px icon.
  - index.php is in Thai and English, with icons on the navbar. It has 8 screenshots (the
    guide's pictures), 12 features, Made with Phai Studio, install steps, download, what's new
    and the Phai family.
  - The site never names other products to compare.
- **The installer lives on the site** (files/), because kirati-ai/phai-database-studio is a
  private repository and GitHub's release downloads would need a login.
  - /download/setup counts a GET and sends the visitor to files/.
  - /seen counts visitors.
  - Both counts are in storage/counts.json. Deploy keeps it. It was reset to 0 after the test
    download.
- **build.py**: copies site/, guide/*.png into assets/shots and publish/'s installer into files/,
  and writes release.json (version from Cargo.toml, size, SHA-256, date).
  - Make the installer first with Phai Studio's Publish: `phai-studio.exe src\main_window.phf
    --publishtest` with PHAI_QUIET=1 and a PHAI_SETTINGS_DIR of its own. It is 8.2 MB now.
- **deploy.sh**: `bash site/deploy.sh` builds and uploads to /www/wwwroot/phai-dbstudio.monrak.net
  on the VPS (`ssh phai-vps`, a Host in ~/.ssh/config), as Phai Studio's does.
- **aaPanel**: the owner's own add had not saved (aaPanel's sites table had no row for it), and
  the owner said to do it. It was added over SSH with aaPanel's own code, so the panel lists and
  manages it like any other site (site id 12):
  - `panelSite().AddSite(get)` in /www/server/panel/pyenv/bin/python3: webname JSON, path, port
    80, PHP 84 (as phai-studio), no FTP, no database.
  - The URL rewrite is nginx.conf.example in /www/server/panel/vhost/rewrite/; nginx tested and
    reloaded.
  - SSL: `acme_v2().apply_cert_api` (Let's Encrypt, HTTP check), then `panelSite().SetSSL` and
    `HttpToHttps`. The certificate is valid to 2 Mar 2027 and aaPanel renews it.
- **Checked with curl**:
  - http is redirected (301) to https, which answers 200 with a valid certificate.
  - /download/setup answers 302 to /files/..., and the file downloaded (8,198,531 bytes) has
    the same SHA-256 as publish/'s.
  - release.json and storage/ answer 404.
- **Not done yet**: Help > Check for Updates asks GitHub, which cannot see a private repository,
  so it says there is no release. It should read this site's release.json (a phai-update change:
  an App with a site URL). The installer is not signed.

## 2026-12-02, night: Check for Updates asks the site; a copy to approve

- Help > Check for Updates now reads https://phai-dbstudio.monrak.net/latest.json (APP.site,
  Phai Studio's phai-update). That is a new route in site/index.php: the version, the file, its
  https URL on the site, its size and SHA-256. Checked live: the site answers it, and phai-update
  reads it.
- The owner: "D:\DesktopServer\www - put it there to be approved first". The built site is
  copied to D:\DesktopServer\www\phai-dbstudio (http://localhost/phai-dbstudio/). It has an
  Apache .htaccess (site/.htaccess, the same rules as nginx.conf.example). Checked: the page
  answers 200, latest.json 200, /download/setup 302, release.json 403.
  - **From now on, changes go there first, and to the VPS (bash site/deploy.sh) only after the
    owner approves them.** The latest.json route went up before this was said.

## 2026-12-02, night: the Phai family as monrak.net has it, and Database Studio on monrak.net

- The site's family cards show each program's own logo (site/assets/family/): the favicon of its
  live site; phai-sql's from its local site, which is not up yet; Monrak Net's square favicon.
  monrak.net lists more than the site had, so these were added as well: Phai Sign (coming soon),
  Phai AI (planned, a sparkles icon as monrak.net has it), PhaiCity (coming soon), Monrak
  Desktop Server and Monrak Desktop Access, with monrak.net's words and logos. Sangtawan was left
  out because its service has stopped.
- monrak.net (D:\DesktopServer\www\monrak-site, not a git repository) has a new Phai Database
  Studio card in its Phai family, after Phai Desk: ready, free download, source not open (as Phai
  Desk), and the program's icon as assets/logos/phai-dbstudio.png. Its page.html before the
  change is kept in the session's scratchpad (monrak-page.html.before).
- Both are on this computer to be approved (http://localhost/phai-dbstudio/,
  http://localhost/monrak-site/). Nothing is uploaded. How monrak.net goes up is not known here.

## 2026-12-02, night: approved and uploaded

The owner approved both ("แก้ใน monrak.net ด้วย อัพเลย"):
- phai-dbstudio.monrak.net uploaded with site/deploy.sh. The footer splits the Phai family (8)
  from "More from Monrak Net" (Desktop Server, Desktop Access, Monrak Net), each card with its
  own logo. Checked live: the page has both groups; latest.json answers 200, /download/setup
  302, release.json 404.
- monrak.net: only page.html and assets/logos/phai-dbstudio.png were copied to
  /www/wwwroot/monrak.net. Before that, the server's page.html was checked to be the same file,
  byte for byte, as the local one before the change. The server's page.html from before is kept
  at /tmp/monrak-page.html.server-before on the VPS. monrak.net already keeps "ซอฟต์แวร์จาก
  Monrak Net" apart from the Phai family; the new Phai Database Studio card is in the family.
  Checked live: the card's link is on the page and its logo answers 200.

## 2026-12-03: its own public repository, a README, GitHub on the site

The owner made a new public repository, **kirati-ai/phai-dbstudio**, and said to bind the project
to it and link GitHub from the site ("เอา project นี้ ผูกไว้ที่นี่นะ และใส่ link มา github ด้วย"),
then "เขียน readme สวยๆ".
- Before the history went public it was checked: no secret in any commit. What is there: test
  passwords inside unit tests (pw-9876, owner-pass-1...), the VPS's address and the *name* of its
  SSH key in site/deploy.sh (the key itself is not in the repository).
- origin is now https://github.com/kirati-ai/phai-dbstudio.git, main and its whole history
  pushed there. The old repository, kirati-ai/phai-database-studio (private), is left as it was.
- The update check's fallback (`APP.repo` in main_window.rs), the .phj, Cargo.toml's
  `repository`, AGENTS.md and D:\Project.Rust\CLAUDE.md's garden row name the new repository.
  The other repositories' AGENTS.md copies of the garden still name the old one.
- README.md: Thai first, then English, as Phai Studio's: logo, download links, what it does,
  screenshots from guide/, getting started, building from source (phai-sql and phai-studio beside
  it; phai-sql's repository is not public yet, so others cannot build it yet), the family, licence.
- LICENSE: MIT, Monrak Net (Kirati Kittikhun), as phai-sql's and Studio's runtime crates.
- The site: a GitHub link in the navbar (ti-brand-github) and "ซอร์สโค้ดบน GitHub" in the footer.
  monrak.net's card for Phai Database Studio now says open source (MIT) on GitHub, as Phai ERP's
  does. Both are on this computer to be approved (http://localhost/phai-dbstudio/,
  http://localhost/monrak-site/); not uploaded yet. monrak.net's page.html before this change is
  in the session's scratchpad (monrak-page.html.before-github).

### Uploaded (the owner: "อัพเลย")

- phai-dbstudio.monrak.net uploaded with site/deploy.sh. Checked live: 2 GitHub links on the Thai
  and the English page, latest.json 200, /download/setup 302. That check was a GET, so it counted
  a download; it was taken out again (counts.json downloads back to 1). Next time check the link
  with HEAD (`curl -I`), which the site does not count.
- monrak.net: the server's page.html was first checked to be byte for byte the local copy before
  the change, then the new page.html was copied in (nothing else). The server's previous one is
  at /tmp/monrak-page.html.server-before-github on the VPS. Checked live: the card says
  "โอเพนซอร์ส (MIT) ดูโค้ดได้บน GitHub".

### site/ kept off GitHub

The owner: "site << คือ https://phai-dbstudio.monrak.net ใช่ไหม ไม่เอาขึ้น github นะ". site/ (the
website's source, build.py, deploy.sh) is no longer in the repository: removed from git (files
kept on this computer) and ignored (/site in .gitignore). Building and uploading the site work as
before (python site/build.py, bash site/deploy.sh); its changes now live only on this computer,
not in git. README's logo moved to art/logo.png. Older commits on GitHub still hold site/ as it
was up to 42f53eb.

### The hero's GitHub button

The owner: "เอาปุ่ม github ใส่ใน dbstudio ด้วย และบทเรียน sql ไม่มี ... มีใน app นะ". The hero's
second button, "ดูบทเรียน SQL", only jumped to the screenshots: the lessons are in the program,
not on the site. It is now a GitHub button (btn-ghost, ti-brand-github), as Phai Studio's site
has; btnLessons is gone from both languages. Approved ("อัพเลย") and uploaded; checked live:
the button on both languages' pages, no lessons button, /download/setup 302 by HEAD (not
counted), latest.json 200.

### Learn SQL with Phai

The owner: "ใส่ปุ่ม เรียน sql ใน dbstudio ให้ลิงค์มาที่นี่" (phai-sql.monrak.net/learn/, live now).
The hero has three buttons, as Phai SQL's site: download, "เรียน SQL กับ Phai" / "Learn SQL with
Phai" (ti-school), GitHub; the navbar has the same link before GitHub. Thai pages link to
/learn/th/index.html, English to /learn/en/index.html (both answer 200). Words as Phai SQL's site
has them. Approved ("อัพเลย") and uploaded; checked live: 2 links on each language's page,
/download/setup 302 by HEAD, latest.json 200.

### README: Phai SQL is public

kirati-ai/phai-sql is public now and phai-sql.monrak.net is up, so README's family row links
Phai SQL's site and its SQL lessons, the top links have "เรียน SQL กับ Phai", and building from
source shows the three `git clone`s (phai-dbstudio, phai-sql, phai-studio in D:\Project.Rust).

### "Phai SQL", not "phai-sql"

The owner: "เปลี่ยนจาก phai-sql เป็น Phai SQL ด้วย". Every word people see now says Phai SQL:
the program (the connect dialog's tab and file filter, the backups filter, the test result
"Phai SQL, n table(s)", key-slot and encryption notes, the time-out note, About, one lesson;
their Thai in text.rs; the two forms' _ui.rs written again by Studio), README and the site
(features, the family card, the description, Made with Phai Studio). Left as they are: crate
and folder names (phai-sql, phai_sql), URLs (phai-sql.monrak.net, github.com/kirati-ai/phai-sql),
and comments. About's web address is now https://phai-dbstudio.monrak.net (it was Phai SQL's).
The guide's pictures were taken again (`python guide/take_pictures.py`, quiet). Tests: 42 unit and
30 window tests pass, clippy clean. The site was approved ("อัพและ push เลย") and uploaded;
checked live: no phai-sql left in the text of either language's page, /download/setup 302 by
HEAD, latest.json 200.

## 2026-12-04: 1.0.1, a new installer

The owner, after hearing the installer on the site was the old build that still said phai-sql:
"ตัวติดตั้งใหม่ เปลี่ยนเป็น PhaiSQLServer หรือ PhaiSQL ได้เลย แก้เลย". Read as: make a new installer
with the new names (the program already says Phai SQL, and its server list "PhaiSQL Server",
both of which the owner allows).
- Version 1.0.1 (Cargo.toml); README's latest line and installer name; the site's What's new
  (Thai and English): Phai SQL everywhere, About leads to this site, the source open on GitHub
  and updates checked on this site; index.php's fallback release.
- The installer made through Phai Studio, as before: `phai-studio.exe src\main_window.phf
  --publishtest` with PHAI_QUIET=1 and a PHAI_SETTINGS_DIR of its own ->
  publish\Phai-Database-Studio-1.0.1-setup.exe.
- Not this repository's: Phai SQL's own download is still named phai-sql-0.1.0-windows-x64.zip
  (phai-sql's site/build.py). If that is the installer the owner meant, it is phai-sql's
  session's to rename.
- Made: Phai-Database-Studio-1.0.1-setup.exe, 8,207,132 bytes, SHA-256 9aebb8f4...9063ca. Its
  phai-dbstudio.exe has "Phai SQL file" and no "phai-sql file", and About's
  https://phai-dbstudio.monrak.net. release.json and latest.json say 1.0.1 with that SHA-256.
  Approved ("อัพและ push เลย") and uploaded. Checked live: latest.json says 1.0.1 with the
  phai-dbstudio.monrak.net URL, /download/setup 302 to the 1.0.1 setup (HEAD), the file 200,
  8,207,132 bytes, and the downloaded file's SHA-256 matches. Updating a 1.0.0 install through
  Help > Check for Updates was not tried.
- Found, a gap in Studio's Publish (both 1.0.0 and 1.0.1): the setup's Windows version info is
  Phai Studio's own ("Phai Studio", 0.2.21), not the program's; phai-dbstudio.exe has none. Not
  written into phai-studio/docs/requests.md, because another session has uncommitted changes
  there; told to the owner.

## 2026-12-05: Restore in place, through phai-sql's restore_from

The owner said to start `restore_from` (ENGINE-NEEDS.md item 2) and, for this repository: "ทำต่อ
เลย ครอบครัวเดียวกัน และ commit ด้วย". The engine part is phai-sql's commit of the same day.
- **backup.rs `restore`**: the backup checked as before; then the file as it is now copied beside
  it (`shop.before-restore-<stamp>.phdb` by `Database::backup_to`, one moment of it, and its
  -keys), and `Database::restore_from` writes the backup over the open file as one transaction.
  Other programs may keep the file open: they see the old database or the restored one. The file
  keeps its own key, so its key slots stay as they are. Where phai-sql answers Error::Unsupported
  (another page size in rollback mode, one file encrypted and the other not), the copy beside is
  removed and the file replaced as before (`replace`: it must be alone, moved aside with its
  -wal, -shm, -journal and -keys, the backup copied in).
- **Tests** (src/backup.rs): the plain and encrypted round trips now keep another connection
  open on the file through the restore, and it sees the restored rows; new
  `another_page_size_replaces_the_file` (an 8 KB-page backup into a 4 KB file: refused while a
  program holds it, then replaced, one kept file left). `cargo test backup`: 4 passed.
- Cargo.lock's change in the working tree is not this work's (it was there before); not
  committed.

## 2026-12-06: Import and convert a MySQL / MariaDB script

The owner: "ใน phai database studio น่าจะมี ตัว import และ convert sql นะ เสร็จงานนี้ แล้วไปทำต่อเลย".
The engine part is phai-sql's commit of the same day: `phai_sql::server::import_mysql` and
`convert_mysql` (src/server/import.rs there), the same translation phai-sql-server uses for its
clients, so a script goes in here exactly as it would through the server.
- **The database's Import tab** (main_window.phf, page 3) has two more buttons under Run a SQL
  File, with a line saying what they are:
  - **Import a MySQL Script...** (`import_mysql_clicked`): a .sql from mysqldump or phpMyAdmin
    into the chosen Phai SQL file, all of it in one transaction or nothing. Says how many
    statements and tables, what was left out (CREATE DATABASE, USE...) and rows whose foreign key
    points at nothing. On a MySQL server connection it says to use Run a SQL File: the server
    takes the script as it is.
  - **Convert a MySQL Script...** (`convert_mysql_clicked`): the script as Phai SQL's own SQL,
    saved as `<name>-phai.sql` where the person says and opened in a Query window on the chosen
    connection.
  - Both read the file as UTF-8 (one that isn't is refused with a clear word). TIMESTAMPs go
    into this computer's zone (`engine::local_zone`, Windows' GetTimeZoneInformation with summer
    time; Cargo.toml's windows features gain Win32_System_Time and lose a duplicated line). A file
    with a password or key slots opens with its key as for every other use (engine.rs `open`).
- Every new word has its Thai in src/text.rs.
- Tests: src/engine.rs `a_mysql_script_into_a_file` (a mysqldump-shaped script into a new file:
  SQLite reads the Thai rows back, the TIMESTAMPs moved from UTC to +07:00, AUTO_INCREMENT=3's
  next id, integrity_check ok; a failing script leaves the file as it was) and
  `the_local_zone_is_an_offset`. The whole suite: 75 tests passed, 0 failed (`cargo test --offline`, the window tests included), clippy clean.
- Not tried by hand in the window yet (the buttons were not clicked on screen); the windows
  test drives the main window as before.
- Cargo.lock's change from before this work is still not committed.

## 2026-12-07 night: a server through the web (PHP tunnel)

The owner: "ทำตามที่เสนอเลย ERP ก่อน แล้วค่อย tunnel" (the proposal: SSH and a PHP file, as other
tools have; PHP first, needing no download), then "ทำต่อเลยๆ". The tunnel itself is phai-data's
(`phai_data::tunnel`, Phai Studio's HANDOFF of the same night): one PHP file on the web host, every
request and answer sealed with the file's key, over HTTPS.
- **Add Connection's Server tab** (connect_dialog.phf, written by Studio's --gen; the dialog is 96 px
  taller): **Through the web (PHP tunnel)** - **Address** (`https://example.com/phai-tunnel.php`),
  **Key**, and **Make the file...**, which saves phai-tunnel.php with a new key and puts the key in its
  field (asked first when a key is there: a file made before stops answering). Ticking it turns the
  host 127.0.0.1 into localhost (the website's own machine). MySQL kinds only (PostgreSQL and the rest
  are refused in words); an address not https:// (but this computer) or a key that isn't the file's
  64 hex digits is refused before anything is sent.
- The connection is remembered with its tunnel (connections.txt, the key encrypted as the password is)
  and named `MySQL · user@localhost:3306 via shop.example.com` in the explorer. Everything else works
  as on a direct connection: the explorer, Query, Edit Rows (its save one transaction, as phai-data's
  Tx does it), the CSV import (all or nothing).
- Every new word has its Thai in src/text.rs. The tunnel's own errors (wrong key, 404, a firewall...)
  come in English, as the servers' errors do.
- **Tests**: tests/windows.rs `a_server_through_the_php_tunnel` (selftest `tunnel`): a phai-sql-server
  with database `tunnelled`, PHP's web server serving the folder the program saves the file into; the
  real dialog: the tunnel's fields greyed until ticked, the host made localhost, Make the file... writes
  it and fills the key, PostgreSQL through it refused, Test connection answers through PHP, OK adds it,
  the explorer shows it "via 127.0.0.1" with `tunnelled`, connections.txt keeps the address and not the
  password in clear. The whole suite: 76 tests pass (45 and the 31 window tests), clippy clean.
- Cargo.lock gains phai-theme (Phai Studio's new crate, cached, nothing downloaded): committed, the
  program does not build against today's Studio without it.
- Not tried by hand on screen, nor with a real hosting company's server yet.

## 2026-12-07 night: a server through SSH

The owner: "งั้นก็ทำเลย" (SSH as other tools have it, written in Phai's own phai-ssh rather than a
crate from outside). The SSH client is phai-os's `crates/phai-ssh/src/client.rs` (phai-os 15e8344
and the commit after it), used through phai-data's `net` (Phai Studio's HANDOFF of the same night),
so **every kind of server** goes through it: MySQL and its kin, PostgreSQL and its kin, SQL Server,
Firebird, Redis, MongoDB.
- **Add Connection gains a third tab, SSH** (connect_dialog.phf, written by Studio's --gen; the
  dialog keeps its size): **Through an SSH server**, then **SSH server** (`user@host` or
  `user@host:port`), **Password**, **Key file** with **Browse...** (an OpenSSH ed25519 key without a
  passphrase), and **Server key**, a read-only box (it scrolls and can be copied). Host and Port on
  the Server tab are then where the SSH server finds the database, as the tab's line says.
- **The server's key, as OpenSSH asks it:** the first Test connection (or OK) logs in to the SSH
  server and asks "The SSH server's key is SHA256:... (ssh-ed25519). Check it with the server's
  administrator ... Remember it and connect?". No: not connected, nothing kept. Yes: the key is
  shown and kept with the connection; a different key later is refused with a sentence that says
  what it may mean. Changing the SSH server, user, password or key file forgets it (asked again).
  To accept a server installed again: remove the connection and add it again (there is no Edit
  Connection yet).
- With the PHP tunnel ticked too it is refused ("through the PHP tunnel or through SSH, not both").
- Remembered in connections.txt with its SSH server, key file and server key; the SSH password
  encrypted as the database password is. Named `MySQL · user@127.0.0.1:3306 via SSH host` in the
  explorer.
- Every new word has its Thai (src/text.rs); seen in pictures in English and Thai (the Thai labels
  fit). The SSH client's own errors come in English, as the servers' do.
- **Tests**: tests/windows.rs `a_server_through_ssh` (selftest `ssh`; skipped with a note without
  PHAI_SSH_SERVER and PHAI_SSH_KEY): a phai-sql-server here with database `through_ssh`, reached
  through the SSH server; the real dialog: the SSH fields greyed until ticked, with the PHP tunnel
  refused, the key asked about - No leaves it unconnected and shows no key, Yes connects and shows
  it - OK adds it, the explorer shows it "via SSH" with `through_ssh`, connections.txt keeps the
  server and the key and not the password in clear. Run against OpenSSH 10.3 on Alpine-Phai (a
  second sshd with forwarding on, reached by a NAT rule for the time; PHAI_SSH_DB_HOST=10.0.2.2,
  this computer as the VM sees it). The selftest's words are the program's (`t(...)`), so it also
  runs with --thai. PHAI_SELFTEST_SHOT keeps a picture of the tab. The whole suite: 77 tests pass (45
  and the 32 window tests, SSH among them); "SSH" is in KEEP, a name the same in Thai.
- Found on the way: a phai-sql-server refuses CREATE DATABASE as a prepared statement (MySQL takes
  it); phai-sql's HANDOFF has it next. The program's own Create Database is not affected.
- Not done: keys with a passphrase, RSA / ECDSA user keys, ssh-agent, Edit Connection (to forget a
  key without removing the connection).

## 2026-12-12: Add Connection holds you to the server chosen (phai-sql's session, stopped partway: the weekly limit)

The owner, trying Phai DB Studio against Phai SQL on 3307: "disconnect แล้วก็หายไปด้วยเลยนะ ... ถ้า สิ่งที่ระบุไว้ใน หน้าต่างไม่ตรง
ก้ connect ไม่ได้นะ ไม่ต้องเลือกตัวใกล้เคียงมา", "ช่อง port มันแคบไปนะ", "ช่วงที่รอ load ให้เปลี่ยน cursor เป็น wait", "ถ้า ไม่ test
connect จะ connect ไม่ได้ และปุ่ม ok ก็ไม่ต้องให้คลิกได้". **Built, tried by the owner, NOT committed** (stopped on the owner's word).

Done (uncommitted, in this folder):
- connect_dialog.phf: Port box 80 wide (was 50; host narrowed), "Make the file..." no longer clipped; a **Recent** combo at
  the top (every control moved down 34, form 420x420); "PhaiSQL Server" is now **"Phai SQL"**; user no longer "root"
  (nothing guessed); port, user, password, database, key, ssh_host_key send `fields_changed`; **OK starts disabled**.
  connect_dialog_ui.rs written by `phai-studio --gen .` (not by hand).
- connect_dialog.rs: PRODUCTS comes from phai-data. The product chosen is kept in Connection.product. Choosing Phai SQL
  fills host/port from `phai_sql::server::running()` (the note its server writes) or says none runs. Test connection
  asks the server what it is (`is_what_was_chosen`) and refuses a near one ("127.0.0.1:3307 is Phai SQL, not Percona
  Server..."). **OK is enabled only while the fields equal the connection Test found working** (`tested`,
  `ok_only_when_tested`, called from `say`, which every change handler calls); ok_clicked checks again (Enter).
  `ConnectDialog::with_recent`, `not_what_was_chosen`, test `only_the_server_chosen` (Phai SQL in-process, and a real
  MySQL 8.0 on 3310 when one runs: passed both halves).
- main_window.rs: `fill` checks each server once per run (`verified`) before reading it; a wrong one gets a short node
  ("It is X, not Y") and the whole sentence in the status bar. **Disconnect takes the connection out of the explorer**
  (kept in connections.txt and `closed`), File > Connect opens Add Connection whose Recent lists them; all hidden: the
  explorer says "N disconnected: Connect offers them in Recent". Adding one with the same kind/host/port/user/database/
  tunnel/ssh replaces the kept one (the owner had two admin@3307 and three root ones).
- Wait cursor (`let _busy = phai_ui::props::busy();`) at the top of fill, read_now, show_chosen, show_page,
  run_sql_into, plan_into, design, rows, query, slots, database_diagram (main_window), run, plan (query_window), load,
  save_rows (table_data), server_kind_changed and test_clicked.
- source::label is now phai-data's `Connection::label()` ("Phai SQL · admin@127.0.0.1:3307"; was "... (MySQL)").
  Settings' `closed` list holds old-style labels that no longer match: those connections show again once.
- text.rs: Thai for the new sentences; "Phai SQL" in KEEP.

Tests: `cargo test --release` 46/46 unit tests pass. **windows.rs: `a_connection_disconnected_and_connected_again`
FAILS**: it expects a disconnected connection to stay in the explorer as "(disconnected)"; rewrite it for the new way
(gone from the explorer, back through Connect > Recent). The rest of windows.rs had not finished when stopped.

Next, in order: fix that window test and run windows.rs whole; Studio's check; commit these files by name (with
phai-data's and phai-ui's changes in phai-studio first, since this needs them); the owner's saved connections 1-3
(root@3306, root@3307, root@localhost:3306) have no product: they are taken as MySQL, right for 3306, wrong for
3307 (it will say "It is Phai SQL, not MySQL"; remove it). Not done: an Edit Connection; Recent offers only
disconnected ones, not every kept one.

## 2026-12-13: phai-data's Result1 says each column's kind (Phai Studio's session)

Studio's session (phs convert ก4.3, PDO for a site converted from PHP) gave phai-data's `Result1` a field `kinds`:
each column's kind (Text, Int, Float, Bytes) where the database said it (MySQL's prepared statements, Phai SQL
files; empty elsewhere: every value its text, as before). `src/engine.rs` builds a Result1, so its one literal got
`..Default::default()` (commit "engine.rs: Result1's new kinds"); nothing else here changed, and the work of the
session that is under way here (connect_dialog, main_window...) was left as it was. The grid could use `kinds` to
right-align numbers.

## 2026-12-16: 1.1.0, the Thai name first, a full and a light installer (phai-sql's session, at the owner's word)

The owner: "Prepare 1.1.0", "เปลี่ยนชื่อเป็นชื่อไทยด้วย และเขียน readme ให้ด้วยนะ", "หรือจะมีอีก version ที่ ไม่รวม C++",
"อธิบายให้ user เข้าใจด้วย".
- Cargo.toml 1.1.0, `authors` with the owner's signature (it had none), description with the Thai name.
- The name shown is **สตูดิโอฐานข้อมูลไผ่ · Phai DB Studio** (phai-names.md): the main window's title (main_window.phf
  and `title()`: "... 1.1"), About (and its line `Copyright (c) 2026 Phai Family by Monrak Net (Kirati Kittikhun)`,
  was "© 2026 Monrak Net"), the update dialogs (phai_update::App name). The menu says "About Phai DB Studio" /
  "เกี่ยวกับสตูดิโอฐานข้อมูลไผ่". main_window_ui.rs written by `phai-studio --gen src`. Kept as they were, so 1.1.0
  installs over 1.0.1 and keeps people's connections: phai-publish.txt's name (install folder, registry, file
  names) and %APPDATA%\Phai Database Studio. The Start menu still says Phai Database Studio: Publish cannot take a
  shown title apart from the name yet (phai-studio docs/requests.md, written today; main.rs there is held by
  another session's uncommitted work).
- selftest.rs finds the main window by "Phai DB Studio", checks the title against `title()` (was a fixed "1.0") and
  About's first line.
- README rewritten: the Thai name, What's new in 1.1.0 (Thai and English: Thai name, Add Connection anew, SSH, PHP
  tunnel, MySQL script import, restore over an open file, Phai SQL 0.2.0), the two installers and why the full one is
  large, the family table with Thai names first, the signature. The site (site/, not in git): the name, 1.1.0 in
  the history, the fallback release, the header shows the Thai name with PHAI DB STUDIO under it, a second card
  for the light setup (/download/lite, counted; build.py puts `lite` in release.json).
- Two installers (publish/, not in git):
  - Phai-Database-Studio-1.1.0-setup.exe, 125,598,098 bytes, sha256 f4516a67...6711b57c: the full one. It carries
    needs/PhaiWebRuntime-1.0.0-setup.exe (lessons_window.phf has a `browser`, so Publish takes it; installed first
    when the computer has none, never twice).
  - Phai-Database-Studio-1.1.0-setup-lite.exe, 21,813,771 bytes, sha256 9e195e0b...0a654ff: the program alone (no
    runtime, no Visual C++): Publish run from a copy of phai-studio.exe in a folder with no runtime near it, then
    renamed so phai-update (which takes `-setup.exe`) always takes the full one. All but the lessons window works.
  - The program inside has the Thai name and the signature (checked in the portable copy).
- Tests: `cargo test` before the change 46 + 32 pass; after it 46 + 32 pass (the windows 180 s).
- Not done: the installers on the site and the site uploaded (the owner's word); the Start menu's Thai name and
  the program's own version info (Studio's request); installing 1.1.0 over 1.0.1 was not tried.

## 2026-12-16: 1.1.0 on phai-dbstudio.monrak.net (phai-sql's session, the owner: "Upload both")

- `bash site/deploy.sh`: the site and both installers. Checked live: latest.json says 1.1.0 with the full setup's
  SHA-256 (what Help > Check for Updates reads), /download/setup and /download/lite answer 302 to files/, and both
  files downloaded from files/ have the size and SHA-256 made here.
- Found at 375 px: the Thai name in the header ran over the GitHub link and pushed Download off the edge. site.css
  (site/, not in git) under 520 px: GitHub hidden in the header (it is in the hero), smaller gaps, the name on one
  line; uploaded alone and seen in Thai and English.
- Not tried: updating an installed 1.0.1 through Help > Check for Updates.

## 2026-12-17: Phai License 1.0 (Studio's session, sub-agent)

Phai DB Studio is under the one Phai License 1.0 (ใบอนุญาตไผ่ 1.0): `LICENSE` is a copy of phai-studio's
`LICENSES/Phai-License-1.0.md` (Studio's garden check says when it is not), Cargo.toml takes `license-file`, the MIT
text is `LICENSES/MIT.txt` for what came out before, NOTICE says so. Help > About shows the signature and the licence's
name from `phai_ui::license`; Help > Licence (new, main_window.phf, _ui.rs written by Studio) opens the whole text.

## 2026-12-18: Cargo.toml [profile.dev] debug = "line-tables-only" (Phai Studio's session)

กติกาของ Studio (phai-studio docs/decisions.md 2026-12-18, เจ้านายสั่ง "ทำเลย"): build แบบ debug เก็บเลขบรรทัด ไม่เก็บตัวแปรทุกตัว target เล็กลงราวครึ่ง
F5 ใน Studio ยัง build โปรแกรมที่รันพร้อมตัวแปร; ต้องการตัวแปรใน debugger อื่น: `cargo build --config 'profile.dev.package."NAME".debug="full"'`
เปลี่ยน profile แล้ว build ครั้งถัดไป compile ใหม่ทั้งหมดครั้งเดียว; ของเก่า Studio กวาดเองหลังหนึ่งวัน (phai-studio check)


## 2026-12-18: Phai OS in the site's ตระกูลไผ่ (phai-os's session)

The owner: "ใส่ Phai OS ในแถบตระกูลไผ่ของเว็บอื่นด้วย จัดไปเลย". A card for ระบบปฏิบัติการไผ่ · Phai OS
(https://phai-os.monrak.net/, its new site) before Phai ERP in the Thai and English family lists of site/index.php
(with assets/family/phai-os.svg, monrak-site's logo, where the cards carry logos). Put up by replacing only the live
index.php (the live file had the card added the same way, so nothing else of this repository went up with it) and the
logo; checked live, Thai and English.

## 2026-12-18: Phai License 1.1 (Studio's session)

The owner changed point 2 of the one licence (Phai Studio's `LICENSES/Phai-License-1.1.md`): the source is open to read
and to learn from; changing Phai DB Studio and compiling or giving out the changed version needs a licence Kirati
Kittikhun signs; Phai's own releases may be passed on free, unchanged. `LICENSE` is now a copy of 1.1; NOTICE says 1.1
from 2026-12-18 and that what came out under 1.0 (2026-12-17 to 2026-12-18) keeps it; README and AGENTS.md say the new
rights. Help > About and Help > Licence read `phai_ui::license`, which Studio already moved to 1.1 (by path), so no
form changed. site/ (not in git) names no licence version and says only "free for any work": left as it is.
