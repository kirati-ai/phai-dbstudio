# Phai Database Studio: read this first

Phai Database Studio (`phai-dbstudio.exe`, version 1.0.0) designs and looks into phai-sql files
and MySQL / PostgreSQL servers, laid out as SSMS and phpMyAdmin are. Every window is made with
Phai Studio. The owner writes in Thai; answer in Thai and address them as เจ้านาย.

It was moved out of phai-sql (`phai-sql/phai-dbstudio/`) into this repository on 2026-12-01, its
33 commits kept. It is built from two other Phai repositories, by path:

| From | What it gives |
|---|---|
| D:\Project.Rust\phai-sql | the engine: every file opened, read, written and encrypted (src/engine.rs) |
| D:\Project.Rust\phai-studio | phai-ui (windows, themes, the browser), phai-editor (the SQL box), phai-data (servers, grids) |

## Think ahead: "what if..." (every Phai repository, same as D:\Project.Rust\CLAUDE.md)

- **Think ahead: "what if..."** (the owner, 2026-12-06: "เราจะรอให้เกิดขึ้นก่อนไม่ได้ เราจะต้องสมมติฐานก่อนว่า ถ้า...").
  And 2026-12-06: "ต้องสมมติฐาน เหตุการณ์ที่จะเกิดขึ้น มีได้กี่ทาง รับได้มากน้อยแค่ไหน และเขียน code ออกมารองรับ".
  Before writing, list every way it can go (a script or a late stylesheet changes it, it is removed,
  nested, zoomed, off screen, right-to-left, in an iframe, under fast or odd input) and how much it
  must bear (thousands of items, huge pages, long sessions that only add, fast repeats): no work that
  grows as the square of the count, nothing that keeps growing without being cleared. Write the code
  for each, in the same change, and test those that can be tested. A gap nobody has seen yet is
  still a gap: never leave a known one as "rare".

## Before any work

1. Read **HANDOFF.md's last section**.
2. **ENGINE-NEEDS.md**: what the program wants from the engine, and how far each item got.

## Rules (the owner's; they always hold)

- **Commit locally. Push only when the owner says so.**
- **Ask before downloading** anything from outside (crates, toolchains, packages).
- **Every window is a `.phf` form designed in Phai Studio**; after changing one,
  `D:\Project.Rust\phai-studio\target\debug\phai-studio.exe --gen src` writes its `_ui.rs`. What
  Studio can't do is fixed in `D:\Project.Rust\phai-studio` (with its tests), not worked around here.
- **What the engine lacks goes in ENGINE-NEEDS.md** first; it is changed in phai-sql by its own
  rules (its CLAUDE.md: SQLite's behaviour, the soak after the pager or WAL), and only when no
  other session holds the engine.
- **Every file the program writes must pass SQLite's `PRAGMA integrity_check`.**
- **Test windows never take the mouse or the keyboard** (phai-ui's quiet mode).
- **Thai is drawn right or not at all**; every word the program shows has its Thai in src/text.rs.
- **Claims are never made without evidence.**

## Building and testing

- `cargo test --offline`: unit tests, and tests/windows.rs, which drives the real windows quietly
  through `--selftest <name>` (each scenario must print "selftest <name>: done").
- `cargo clippy --offline --all-targets`: kept clean.
- build.rs copies WebView2Loader.dll beside the program (the SQL Lessons' browser); on a first
  clean build it may need a second build.
- The guide's pictures: `python guide/take_pictures.py` after `cargo build` (Pillow); the Lessons
  window's own: selftest `lessons_picture` (HANDOFF says how).

## Editing tips that saved time

- Some files use CRLF line endings. For edits spanning several lines, a small Python script that
  normalises the line endings, replaces and restores them is safer than shell quoting.
- Write a HANDOFF section in the style of the ones before it: what was done, as SSMS (or
  phpMyAdmin) does it, what is not done yet, and the tests.
