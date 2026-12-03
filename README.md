<p align="center"><img src="art/logo.png" width="96" alt=""></p>

<h1 align="center">Phai Database Studio</h1>

<p align="center">
ดูแลฐานข้อมูลของคุณในโปรแกรมเดียว ภาษาไทย · ใช้ฟรี · ทำงานในเครื่องของคุณ<br>
Look after your databases in one program, in Thai or English · free · on your own machine
</p>

<p align="center">
<b>รุ่นล่าสุด / Latest: v1.0.0</b> (2 ธ.ค. 2569 · 2026-12-02) · Windows 10 / 11 (64-bit)<br>
<a href="https://phai-dbstudio.monrak.net/#download"><b>ดาวน์โหลด / Download</b></a> ·
<a href="https://phai-dbstudio.monrak.net">phai-dbstudio.monrak.net</a> ·
<a href="https://phai-sql.monrak.net/learn/th/index.html">เรียน SQL กับ Phai / Learn SQL with Phai</a> ·
<a href="#ภาษาไทย">ภาษาไทย</a> ·
<a href="#english">English</a>
</p>

![Phai Database Studio](guide/main-th.png)

---

## ภาษาไทย

Phai Database Studio (ไผ่ ดาต้าเบส สตูดิโอ) เปิดไฟล์ฐานข้อมูลในเครื่อง หรือต่อเซิร์ฟเวอร์ในสำนักงาน
แล้วดูข้อมูล แก้ข้อมูล ออกแบบตาราง เขียน SQL และวาดไดอะแกรมได้ในที่เดียว ทำงานในเครื่องของคุณ
ไม่ต้องพึ่งบริการบนคลาวด์ และมีบทเรียน SQL ภาษาไทยในตัวสำหรับคนที่เพิ่งเริ่ม

เป็นส่วนหนึ่งของ **Phai (ไผ่)** - ไผ่ดิจิทัลที่ให้เป็นวิทยาทาน: ทำงานได้โดยไม่ต้องต่อเน็ต ข้อมูลอยู่ในเครื่องของเรา
ใช้ได้บนเครื่องเก่า และไม่พึ่งบริการของใครที่วันหนึ่งอาจหายไป

### ทำอะไรได้

| | |
|---|---|
| 🔌 **ต่อได้หลายแบบ** | ไฟล์ SQLite และ Phai SQL, MySQL, MariaDB, Percona, TiDB, PostgreSQL, CockroachDB, YugabyteDB, TimescaleDB, SQL Server, Firebird, MongoDB และ Redis / Valkey / Garnet |
| 🌳 **Explorer** | ฐานข้อมูล ตาราง วิว ฟิลด์ ดัชนี และ trigger เป็นต้นไม้ เซิร์ฟเวอร์ใหญ่ก็เปิดเร็ว เพราะอ่านเฉพาะส่วนที่กางดู |
| 📋 **ดูและแก้ข้อมูล** | แบ่งหน้า กรอง ค้นหา เพิ่มแถว แก้ในช่อง และบันทึกทีเดียวในธุรกรรมเดียว |
| 🧱 **ออกแบบตาราง** | คอลัมน์ ชนิดข้อมูล ค่าเริ่มต้น คีย์หลัก ดัชนี และ foreign key เห็น SQL ที่จะรันก่อนบันทึก |
| ✍️ **เขียน SQL** | สีตามไวยากรณ์ เติมชื่อตารางและคอลัมน์ หลายผลลัพธ์ในครั้งเดียว ผลเป็นตารางหรือข้อความ ประวัติคำสั่ง และแผนการรัน |
| 🗺️ **ไดอะแกรม** | ตารางและความสัมพันธ์ทั้งฐาน ลากจัดเอง บันทึกเป็น PNG หรือ PDF ที่ตัวหนังสือคมทุกขนาด และพิมพ์ได้ |
| 📦 **นำเข้า ส่งออก** | ส่งออกเป็น SQL หรือ CSV รันไฟล์ .sql นำเข้า CSV สำรองและกู้คืนฐานข้อมูล |
| 🔒 **เข้ารหัสไฟล์** | ไฟล์ Phai SQL เข้ารหัสแบบ SQLCipher พร้อมช่องกุญแจรายคน และกุญแจกู้คืน |
| ⌨️ **ปุ่มลัดคุ้นมือ** | F5 รัน, Ctrl+L แผนการรัน, Ctrl+K Ctrl+C ใส่คอมเมนต์, Ctrl+T / Ctrl+D ผลแบบข้อความหรือตาราง, Alt+Break หยุดคำสั่ง |
| 🎓 **บทเรียน SQL ภาษาไทย** | 18 บทตั้งแต่ SELECT จนถึงดัชนีและแผนการรัน บนข้อมูลร้านค้าฝึกหัด ตรวจคำตอบให้ (กด F1) |
| 🔄 **อัปเดตเอง** | เมนูตรวจหารุ่นใหม่ ดาวน์โหลดและตรวจไฟล์ให้ก่อนติดตั้ง |
| 🌏 **ไทย / อังกฤษ** | สลับภาษาหน้าจอได้ ธีมสว่างหรือมืด และแสดงตัวอักษรไทยถูกต้องทุกที่ |

### หน้าจอจริง

<table>
<tr>
<td width="50%"><img src="guide/sql-tab-th.png" alt="เขียน SQL"><br><b>เขียน SQL</b> - กดรัน ผลลัพธ์อยู่ข้างล่าง</td>
<td width="50%"><img src="guide/structure-th.png" alt="โครงสร้างตาราง"><br><b>โครงสร้างตาราง</b> - คอลัมน์ ดัชนี foreign key ในที่เดียว</td>
</tr>
<tr>
<td><img src="guide/diagram-th.png" alt="ไดอะแกรม"><br><b>ไดอะแกรม</b> - บันทึกเป็น PNG / PDF หรือพิมพ์</td>
<td><img src="guide/lessons-window-th.png" alt="บทเรียน SQL"><br><b>บทเรียน SQL</b> - 18 บท ตรวจคำตอบให้</td>
</tr>
</table>

### เริ่มใช้

1. ดาวน์โหลด `Phai-Database-Studio-1.0.0-setup.exe` จาก [phai-dbstudio.monrak.net](https://phai-dbstudio.monrak.net/#download)
2. ดับเบิลคลิกแล้วกด **ติดตั้ง** - ติดตั้งให้ผู้ใช้คนเดียว ไม่ต้องใช้สิทธิ์ผู้ดูแลระบบ ไม่ต้องลงโปรแกรมอื่นเพิ่ม
3. เปิดโปรแกรม เลือก **ไฟล์ > เพิ่มการเชื่อมต่อ** เพื่อเปิดไฟล์หรือต่อเซิร์ฟเวอร์ หรือกด **F1** เปิดบทเรียน SQL

> ตัวติดตั้งยังไม่ได้เซ็นชื่อดิจิทัล Windows อาจขึ้น **Windows protected your PC** ให้กด **More info** แล้ว **Run anyway**

---

## English

Phai Database Studio opens a database file on your computer or connects to the office server, then
lets you browse and edit its rows, design its tables, write SQL and draw its diagram, all in one
place. It works on your own computer, with no cloud service in between, and has SQL lessons for
beginners built in.

It is part of **Phai** (ไผ่, bamboo): digital bamboo, given freely - working offline, keeping data on
your own machine, running on old hardware, depending on no one's service that could vanish.

### What it does

- **Many kinds** - SQLite and Phai SQL files, MySQL, MariaDB, Percona, TiDB, PostgreSQL,
  CockroachDB, YugabyteDB, TimescaleDB, SQL Server, Firebird, MongoDB and Redis / Valkey / Garnet.
- **Explorer** - databases, tables, views, fields, indexes and triggers as a tree; a large server
  opens fast, because only what you open is read.
- **Browse and edit** - pages, filters, search, new rows, cells changed in place and saved together
  in one transaction.
- **Design tables** - columns, types, defaults, primary keys, indexes and foreign keys, with the SQL
  shown before it runs.
- **Write SQL** - highlighting, table and column names completed, several result sets at once, as a
  grid or as text, history and the plan.
- **Diagrams** - a database's tables and how they join: arrange them, save a PNG or a PDF sharp at
  any zoom, print it.
- **In and out** - export as SQL or CSV, run .sql files, import CSV, back up and restore.
- **Encrypted files** - Phai SQL files encrypted as SQLCipher does, with a key slot for each person
  and a recovery key.
- **Familiar keys** - F5 runs, Ctrl+L shows the plan, Ctrl+K Ctrl+C comments, Ctrl+T / Ctrl+D
  results as text or grid, Alt+Break stops a query.
- **SQL lessons in Thai** - 18 lessons from SELECT to indexes and plans, on a practice shop's data,
  answers checked (press F1).
- **Updates itself** - Help > Check for Updates downloads the new version and checks the file before
  it installs.
- **Thai / English** - switch the program's language, a light or dark theme, and Thai drawn right
  everywhere.

![Diagram](guide/diagram-en.png)

### Getting started

1. Download `Phai-Database-Studio-1.0.0-setup.exe` from [phai-dbstudio.monrak.net](https://phai-dbstudio.monrak.net/#download).
2. Double-click it and press **Install**: it installs for you alone, with no administrator rights
   and nothing else to install first.
3. Open it and choose **File > Add Connection** to open a file or a server, or press **F1** for the
   SQL lessons.

> The installer is not signed yet, so Windows may show **Windows protected your PC**: press
> **More info**, then **Run anyway**.

---

## สร้างเอง / Building from source

Phai Database Studio is written in Rust, and every window is a `.phf` form designed in
[Phai Studio](https://phai-studio.monrak.net). It is built from two other Phai repositories, by
path, so they sit beside it:

```
D:\Project.Rust\
├── phai-dbstudio\      this repository (any folder name)
├── phai-sql\           Phai SQL, the database engine (files, SQLCipher encryption)
└── phai-studio\        phai-ui, phai-editor, phai-data, phai-update
```

```powershell
cd D:\Project.Rust
git clone https://github.com/kirati-ai/phai-dbstudio.git
git clone https://github.com/kirati-ai/phai-sql.git
git clone https://github.com/kirati-ai/phai-studio.git
cd phai-dbstudio
cargo build --release
cargo test               # unit tests, and the real windows driven quietly (--selftest)
```

- `src/*.phf` are the forms; the `*_ui.rs` beside each is written by Phai Studio
  (`phai-studio --gen src`), never by hand. The program's own code is in the form's `.rs`.
- Every word the program shows has its Thai in `src/text.rs`.
- Every file the program writes passes SQLite's `PRAGMA integrity_check`.
- [HANDOFF.md](HANDOFF.md) is the working log; [ENGINE-NEEDS.md](ENGINE-NEEDS.md) lists what the
  program wants from Phai SQL.

## ตระกูลไผ่ / The Phai family

| | |
|---|---|
| [Phai Studio](https://phai-studio.monrak.net) | เขียนโปรแกรม Windows ด้วย Rust ออกแบบหน้าจอแบบลากวาง |
| [Phai SQL](https://phai-sql.monrak.net) | ฐานข้อมูลของตระกูลไผ่ เขียนด้วย Rust ไฟล์ SQLite เข้ารหัสได้ พร้อม[บทเรียน SQL](https://phai-sql.monrak.net/learn/th/index.html) |
| [Phai ERP](https://phai-erp.monrak.net) | ERP ภาษาไทย จัดซื้อ ขาย คลัง ผลิต บัญชี และภาษีไทย |
| [Phai Desk](https://phai-desk.monrak.net) | รีโมทและดูแลเครื่อง Windows ในสำนักงาน |
| [Phai Suite](https://phai-suite.monrak.net) | เซิร์ฟเวอร์สำนักงานสำเร็จรูป ลงครั้งเดียวได้ Phai ERP และ Phai Desk |

## สัญญาอนุญาต / License

[MIT](LICENSE) · ใช้ฟรีทุกงาน · free for any use.
ชื่อ Phai Database Studio และโลโก้เป็นของ Monrak Net · The name and logo belong to Monrak Net.

<p align="center"><sub>เราได้เรียนรู้จากซอฟต์แวร์โอเพนซอร์สของผู้อื่นมามาก จึงขอมอบซอฟต์แวร์ตระกูลไผ่เป็นวิทยาทานแก่ทุกคน<br>
ให้ใครก็ได้มาเรียนรู้ ใช้งาน และต่อยอดได้ฟรี</sub></p>
