# Phai Database Studio: a guide for AI agents and contributors

This file is for every AI agent (any assistant) and every person who works in this repository. Read it
first, then:

1. **HANDOFF.md**, its last section: where the work stands and what comes next.
2. **ENGINE-NEEDS.md**: what the program wants from the phai-sql engine, and how far each item got.

## What it is

Phai Database Studio (`phai-dbstudio.exe`) designs and looks into phai-sql files and MySQL / MariaDB /
PostgreSQL servers, laid out as SSMS and phpMyAdmin are. It is part of the Phai family, made by Monrak Net
(the Phai License 1.2, see LICENSE; NOTICE says what came before). Every window is made with Phai Studio. GitHub: kirati-ai/phai-dbstudio.

It was moved out of phai-sql (`phai-sql/phai-dbstudio/`) into this repository on 2026-12-01, its history
kept. It is built from two other Phai repositories, by path:

| From | What it gives |
|---|---|
| phai-sql | the engine: every file opened, read, written and encrypted (src/engine.rs) |
| phai-studio | phai-ui (windows, themes, the browser), phai-editor (the SQL box), phai-data (servers, grids), phai-update |

Cargo.toml names them as `D:/Project.Rust/phai-studio/crates/...` and `D:/Project.Rust/phai-sql`, so the three
repositories sit side by side in `D:\Project.Rust` (change those paths if your checkout lives elsewhere).

### Layout

- `src/*.phf`: the windows, designed in Phai Studio; beside each, `*_ui.rs` (written by Studio, never by hand)
  and `*.rs` (the window's own code: data and events).
- `src/engine.rs`: everything that touches phai-sql files. `src/text.rs`: every word the program shows, with its Thai.
- `tests/windows.rs`: drives the real windows quietly through `--selftest <name>`.
- `guide/`: the guide's pictures (Thai and English) and `take_pictures.py`.
- `theme.css`, `theme-dark.css`: the program's look. `phai-database-studio.phj`: its Phai Studio project file.
- `[package.metadata.phai]` in Cargo.toml: Studio's project settings (the icon).

## Building and testing

- `cargo test --offline`: unit tests, and tests/windows.rs, which drives the real windows quietly through
  `--selftest <name>` (each scenario must print "selftest <name>: done").
- `cargo clippy --offline --all-targets`: kept clean.
- build.rs copies WebView2Loader.dll beside the program (the SQL Lessons' browser); on a first clean build it
  may need a second build.
- Dependencies (phai-sql and everything under it) are built optimised even in a debug build: SQLCipher 4's key
  derivation took minutes unoptimised and window tests timed out.
- The guide's pictures: `python guide/take_pictures.py` after `cargo build` (Pillow); the Lessons window's own:
  selftest `lessons_picture` (HANDOFF says how).

## Rules of this repository

- **Every window is a `.phf` form designed in Phai Studio.** After changing one, run
  `phai-studio --gen src` (Studio's `target\debug\phai-studio.exe`) to write its `_ui.rs`. Never edit `_ui.rs`
  by hand. What Studio cannot do is fixed in phai-studio (with its tests), not worked around here.
- **What the engine lacks goes in ENGINE-NEEDS.md first.** It is changed in phai-sql by phai-sql's own rules
  (its guide: SQLite's behaviour, the soak test after any change to the pager or WAL), and only when nobody
  else is working on the engine at the time.
- **Every file the program writes must pass SQLite's `PRAGMA integrity_check`** (rusqlite, a dev-dependency,
  is the referee in the tests).
- **Test windows never take the mouse or the keyboard** (phai-ui's quiet mode).
- **Thai is drawn right or not at all**; every word the program shows has its Thai in src/text.rs.
- **Claims need evidence.** "Works" means run where it will run, with the numbers written down.
- **No real server names, user names or credentials** in code, tests, docs or commits.

## Editing tips

- Some files use CRLF line endings. For edits spanning several lines, a small script that normalises the line
  endings, replaces and restores them is safer than shell quoting.
- Write a HANDOFF section in the style of the ones before it: what was done, as SSMS (or phpMyAdmin) does it,
  what is not done yet, and the tests.

## Why Phai exists

Phai (ไผ่, bamboo) is digital bamboo, given as วิทยาทาน: free to use, to learn from and to build on, Thai first.
It looks ten years ahead and prepares now, so that when people look for a way out (of Windows, of paid
lock-in, of cloud AI) Phai is ready: it works offline, keeps data on the user's machine, runs on old hardware,
and depends on no one's service that could vanish. That includes AI: Phai AI is to be a local AI, so the work
never depends on any one AI provider.

Phai builds its own operating system, database engine, tools to make programs, and the programs themselves.
Phai's own parts are **Rust, written from specifications, as clean as possible**; apart from the Linux kernel,
everything is Rust, made through Phai Studio. No new C# or .NET work.

## Phai Studio is the heart, and the eldest

- **Every Phai program with windows is developed through Phai Studio** (the phai-studio repository): its
  windows, forms and screens are designed in Studio and built on Studio's crates (phai-ui, phai-form,
  phai-data...). Each project is also a test of Studio. Studio stays its own repository; projects depend on it,
  it does not depend on them.
- **A Studio project is the folder itself**: `Cargo.toml` (Studio's settings under `[package.metadata.phai]`),
  the `*.phf` forms, beside each its `*_ui.rs`, which **Studio writes: never edit `*_ui.rs` by hand**, and the
  project file `<name>.phj`. The workspace of all Phai projects is `Phai.phw`. Studio's docs: `phaiform.md`
  (the form format), `phaiproject.md`, `web.md`.
- **No screen is written in a project's code.** Every window, screen, bar, panel, dialog and icon is designed
  in Studio (a `.phf` form, Studio's icons and themes) and drawn by Studio's crates; a project's own code gives
  the data and answers the events, never lays out or paints a screen (no places, sizes and colours of a
  screen in its code). When Studio cannot make what is wanted, make Studio able to, then use it; never write it
  in the project "for now".
- **What AI can do, Studio must be able to do.** When something is built by hand (a look, icons, a screen),
  the next step is to make Studio able to make it, so people can.
- **Children may improve Studio.** A project that needs what Studio lacks makes Studio able to do it itself,
  in phai-studio, with Studio's tests passing: lift the project's own code into Studio's crate and modify it
  (do not write it anew), commit only the files it changed, and write it in Studio's HANDOFF. Only what cannot
  be done there is written as a request in `phai-studio/docs/requests.md` (who asks, what, why, where the
  hand-made version is, done when). Likewise Studio may change the projects built through it when its work
  needs it there.
- **Grow existing controls; make no look-alikes.** Read first what a control already does (its page in the
  guide, `phaiform.md`, Studio's HANDOFF), use what is there, add only what is missing.
- **A control's properties and methods are the same everywhere; its look is each project's CSS.** What changes
  what the program does or what code calls (Text, Enabled, Checked, Click) is a property or method; what only
  changes how it looks (colour, corners, shadow; a Class names a look) is in the theme CSS. Every theme speaks
  the same names (kinds such as `button`, `edit`, `checkbox`; classes such as `primary`, `flat`, `card`;
  variables such as `--accent`), so any theme fits any program. A look the theme cannot say yet is added to
  Studio's theme system once, for everyone.
- **The garden check.** When starting work and before committing, run Studio's check of the whole workspace:
  `phai-studio check Phai.phw` (build Studio first if needed). It ends with 1 when it sees something: a project
  beside the workspace that is not in it, a project missing or without its `.phj`, a form whose `_ui.rs` is not
  what this Studio writes (open and save it in Studio, or run `phai-studio --gen <folder>`), or requests still
  waiting.

## Rules in every Phai repository

- **Every app is built for both Linux and Windows** (decided 2026-12-16). A program people run (Phai Studio, Phai DB Studio,
  Phai Desk, every program made with Studio) is built and released for Windows (x86-64) and Linux (x86-64, and ARM64 where it
  runs) from the same source, every release; what is bound to Win32 lives only in phai-ui's backends. A release that builds for
  one alone is not finished: say which part stops the other and fix it there (Studio's crates first).
- **Commit locally; pushing and releasing are decided by the maintainers.**
- **Do not download anything from outside** (crates, toolchains, packages, models, data) without the
  maintainers' agreement; build with `--offline`.
- **Claims need evidence.** "Works" means run where it will run, with the numbers written down.
- **Think ahead: "what if..."** Before writing, list every way it can go (a script or a late stylesheet
  changes it, it is removed, nested, zoomed, off screen, right-to-left, in an iframe, under fast or odd input)
  and how much it must bear (thousands of items, huge pages, long sessions that only add, fast repeats): no work
  that grows as the square of the count, nothing that keeps growing without being cleared. Write the code for
  each, in the same change, and test those that can be tested. A gap nobody has seen yet is still a gap: never
  leave a known one as "rare".
- **Phai's own engines are written from specifications**, phase by phase, each with a test that checks it
  against the spec or a reference program. Not wrappers. **Never copy GPL code** into Phai's code.
- **Fix gaps in the shared layer.** When a product needs something its foundation lacks (Phai Studio's crates,
  phai-sql), fix it there with tests, so every project gains. Work across Phai repositories is normal.
- **Thai is drawn right or not at all**, and Thai comes first for people; Linux console text is English.
- **Free software only** as targets and parts; skip paid-only things.
- **One licence for every Phai project: the Phai License 1.2 (ใบอนุญาตไผ่ 1.2).** Free to use; the source code Phai publishes, or gives with a program, may be read and learnt
  from; changing a project and compiling or giving out the changed version needs a licence signed by Kirati
  Kittikhun, while Phai's own releases may be passed on unchanged; what people make with Phai is theirs to sell; selling the project itself, above all renamed, needs a
  licence signed by Kirati Kittikhun; the name and any signature the software puts on its output stay. The one text
  is `LICENSES/Phai-License-1.2.md` in Phai Studio's repository; every repository's `LICENSE` is a byte-for-byte copy
  of it (Cargo.toml `license-file`, never an SPDX name), changed only there, and every program's About reads it from
  `phai_ui::license` (its name, the signature, the whole text), never words of its own. Parts by others keep their
  own licences in NOTICE / LICENSES. Releases made before carry the licence they had (1.0, which let anyone change and share, until 2026-12-18). Never call a Phai project
  "open source" (it is free, not OSI open source). Website copy never names other products to compare.
- **Other people may be working in sibling repositories, or in this one, at the same time**: `git add` files by
  name, never `-A`; leave alone files someone else has changed and not committed.
- **A blueprint is the design only.** It says what is built, its parts, how they fit, the phases and what
  "done" means, in the present tense: no names, dates or quoted orders. An order that changes the design rewrites
  that section (never added below the old text), and the order itself, with its date and reason, goes in the
  repository's `docs/decisions.md` (added to only, each entry naming the section it changed); progress goes in HANDOFF.
  A matter several projects share is written once, in the blueprint of the project that owns it, and the others link
  to it instead of restating it. When two blueprints disagree, follow neither: ask the owner, then rewrite the side
  that lost.
- **Write down what you did**, as the repository's HANDOFF does, so the next person or AI can carry on.
- **Found it, fix it** (2026-12-15). What is wrong and met while
  working (a test behind the code, a broken link, words that disagree, a bug, a hole) is fixed in the same work, with its
  test, and told after: what was found and how it was fixed. Not asked first. Ask first only for: (1) direction the
  blueprint or docs/decisions.md does not answer, or two blueprints that disagree; (2) what cannot be undone or goes
  outside (push, delete, download, send); (3) another session's uncommitted files; (4) choices that truly differ in
  result. Even then, write the proposal for the owner to correct, not a bare question, and go on with what does not
  wait on the answer.
- **Test what was changed** (2026-12-15). While working, run only the tests of what
  was changed (`cargo test -p CRATE --test FILE NAME`); before the commit, run the changed crates' whole suites once and
  write the result down; the whole workspace only when a crate others use was changed. Run once and keep the output in
  a file to read again, never run again to see another part of the same result. One profile through the work (debug;
  release only for long fuzz rounds or measuring speed). Slow tests are short by default and long by a variable (as
  phai-http's fuzz: 20,000 rounds, 1,000,000 with PHAI_FUZZ_ROUNDS). How long is right: the tests of the part changed
  within 10 seconds, or that test is too slow and is a gap to fix (fewer rounds, split it); a crate's whole suite within
  1 minute, or it runs in the background while other work goes on and the crate is written down to be made faster;
  long fuzz rounds and tests across machines only for a certificate or a release.

## The Phai repositories

| Project | What it is | GitHub |
|---|---|---|
| **Phai OS** | Alpine + Rust: `server/` Phai Server, `desktop/` Phai Desktop | kirati-ai/phai-os |
| **phai-sql** | Phai's database engine (SQLite files, SQLCipher encryption, a MySQL server) | kirati-ai/phai-sql |
| **Phai Database Studio** | this repository | kirati-ai/phai-dbstudio |
| **Phai Desk** | remote support and IT assets (Rust agent; console made with Studio) | kirati-ai/phai-desk |
| **Phai Studio** | design programs in Rust (phai-ui, phai-form, phai-data, phai-editor...) | |
| **Phai Browser** | Phai's web browser, a Rust shell designed in Studio | |
| **Phai ERP** | Thai ERP on the web (PHP), MIT | phai-erp.monrak.net |

How they fit: Phai Studio makes the programs (Phai Desk's console, Phai Database Studio, Phai OS's own apps);
phai-sql is the database under them; Phai OS is the system they run on, with Phai Server in the office corner
and Phai Desktop on the desks.
