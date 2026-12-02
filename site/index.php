<?php
// phai-dbstudio.monrak.net - Phai Database Studio's own page, in the look of phai-studio.monrak.net
// (its styles and scripts, in the program's red). Thai or English (?lang=, then a cookie, then the
// browser's language). The installer is on this site (files/), downloaded through /download/setup,
// which counts it; /seen counts visitors (storage/counts.json, kept when the site is uploaded again).

declare(strict_types=1);

$release = json_decode((string) @file_get_contents(__DIR__ . '/release.json'), true) ?: [
    'version' => '1.0.0', 'file' => 'Phai-Database-Studio-1.0.0-setup.exe', 'size' => 8000000,
    'sha256' => '', 'date' => '2026-12-02',
];
$storage = __DIR__ . '/storage';
$countsFile = $storage . '/counts.json';

/** The counts, changed by $change under a lock when given. */
function counts(string $file, ?callable $change = null): array
{
    $dir = dirname($file);
    if (!is_dir($dir)) {
        @mkdir($dir, 0775, true);
    }
    $h = @fopen($file, 'c+');
    if (!$h) {
        return ['downloads' => 0, 'visitors' => 0];
    }
    flock($h, $change ? LOCK_EX : LOCK_SH);
    $c = json_decode((string) stream_get_contents($h), true) ?: [];
    $c += ['downloads' => 0, 'visitors' => 0];
    if ($change) {
        $c = $change($c);
        ftruncate($h, 0);
        rewind($h);
        fwrite($h, json_encode($c));
        fflush($h);
    }
    flock($h, LOCK_UN);
    fclose($h);
    return $c;
}

// Where the site sits: / on phai-dbstudio.monrak.net, a folder under a local web server.
$B = rtrim(str_replace(chr(92), '/', dirname($_SERVER['SCRIPT_NAME'] ?? '/index.php')), '/') . '/';
$path = '/' . ltrim(substr(parse_url($_SERVER['REQUEST_URI'] ?? '/', PHP_URL_PATH) ?: '/', strlen($B)), '/');
$path = rtrim($path, '/');
$setupUrl = $B . 'files/' . rawurlencode($release['file']);

/** A crawler, a script or an AI collecting pages - counted as nobody. */
function is_bot(): bool
{
    $ua = strtolower($_SERVER['HTTP_USER_AGENT'] ?? '');
    return $ua === '' || (bool) preg_match('/bot|crawl|spider|slurp|curl|wget|python|httpclient|java\/|go-http|headless|preview|scan|monitor|fetch|gptbot|claude|perplexity|bytespider|facebookexternal|whatsapp|telegram|discord|slack/', $ua);
}

if ($path === '/download/setup') {
    // Every download counts; a HEAD only checks the link, so it does not.
    if (($_SERVER['REQUEST_METHOD'] ?? 'GET') === 'GET') {
        counts($countsFile, fn ($c) => ['downloads' => $c['downloads'] + 1] + $c);
    }
    header('Location: ' . $setupUrl, true, 302);
    exit;
}
if ($path === '/latest.json') {
    // What Help > Check for Updates reads (phai-update): the newest version and its installer.
    $site = 'https://' . ($_SERVER['HTTP_HOST'] ?? 'phai-dbstudio.monrak.net') . $B;
    header('Content-Type: application/json; charset=utf-8');
    header('Cache-Control: no-cache');
    echo json_encode([
        'version' => $release['version'],
        'file' => $release['file'],
        'url' => $site . 'files/' . rawurlencode($release['file']),
        'size' => $release['size'],
        'sha256' => $release['sha256'],
        'date' => $release['date'],
    ], JSON_UNESCAPED_SLASHES | JSON_PRETTY_PRINT);
    exit;
}
if ($path === '/seen') {
    if (empty($_COOKIE['seen']) && !is_bot()) {
        counts($countsFile, fn ($c) => ['visitors' => $c['visitors'] + 1] + $c);
        setcookie('seen', '1', ['expires' => time() + 86400 * 365, 'path' => $B, 'samesite' => 'Lax', 'secure' => !empty($_SERVER['HTTPS'])]);
    }
    http_response_code(204);
    exit;
}
if ($path !== '' && $path !== '/index.php') {
    http_response_code(404);
}

$lang = $_GET['lang'] ?? $_COOKIE['lang'] ?? null;
if (isset($_GET['lang']) && in_array($_GET['lang'], ['th', 'en'], true)) {
    setcookie('lang', $_GET['lang'], ['expires' => time() + 86400 * 365, 'path' => $B, 'samesite' => 'Lax']);
}
if (!in_array($lang, ['th', 'en'], true)) {
    $lang = str_starts_with(strtolower($_SERVER['HTTP_ACCEPT_LANGUAGE'] ?? 'th'), 'en') ? 'en' : 'th';
}
$th = $lang === 'th';
$c = counts($countsFile);

function e(string $s): string
{
    return htmlspecialchars($s, ENT_QUOTES, 'UTF-8');
}
function v(string $f): string
{
    global $B;
    return $B . 'assets/' . $f . '?v=' . (@filemtime(__DIR__ . '/assets/' . $f) ?: 1);
}
$mb = number_format($release['size'] / 1048576, 1);
// A phone or tablet: the program installs on Windows only - the page is sent to a computer instead.
$phone = (bool) preg_match('/Android|iPhone|iPad|iPod|Mobile/i', $_SERVER['HTTP_USER_AGENT'] ?? '');
$date = date($th ? 'd/m/Y' : 'd M Y', strtotime($release['date']));

$T = $th ? [
    'title' => 'Phai Database Studio — ออกแบบและดูข้อมูลในฐานข้อมูล ทั้งไฟล์และเซิร์ฟเวอร์ ใช้ฟรี หน้าจอภาษาไทย',
    'desc' => 'Phai Database Studio โปรแกรมจัดการฐานข้อมูลบน Windows ใช้ฟรี เปิดไฟล์ SQLite และ phai-sql (เข้ารหัสได้) ต่อ MySQL, MariaDB, PostgreSQL, SQL Server, Firebird, MongoDB, Redis ดูและแก้ข้อมูล ออกแบบตาราง เขียน SQL วาดไดอะแกรม สำรองข้อมูล หน้าจอภาษาไทย พร้อมบทเรียน SQL ภาษาไทย 18 บท',
    'tag' => 'วิทยาทาน · ใช้ฟรี · ภาษาไทย',
    'h1' => 'ดูแลฐานข้อมูลของคุณ <em>ในโปรแกรมเดียว ภาษาไทย</em>',
    'lead' => 'เปิดไฟล์ฐานข้อมูลในเครื่อง หรือต่อเซิร์ฟเวอร์ในสำนักงาน แล้วดูข้อมูล แก้ข้อมูล ออกแบบตาราง เขียน SQL และวาดไดอะแกรมได้ในที่เดียว ทำงานในเครื่องของคุณ ไม่ต้องพึ่งบริการบนคลาวด์ และมีบทเรียน SQL ภาษาไทยในตัวสำหรับคนที่เพิ่งเริ่ม',
    'btnDownload' => 'ดาวน์โหลดตัวติดตั้ง', 'btnLessons' => 'ดูบทเรียน SQL',
    'statDownloads' => 'ดาวน์โหลดแล้ว', 'statWin' => 'ใช้บน', 'statVersion' => 'เวอร์ชัน', 'cta' => 'ดาวน์โหลด',
    'zoom' => 'คลิกเพื่อดูภาพเต็ม', 'prev' => 'ก่อนหน้า', 'next' => 'ถัดไป', 'close' => 'ปิด',
    'phoneH' => 'Phai Database Studio ติดตั้งบนคอม Windows', 'phoneP' => 'ส่งลิงก์นี้ไปเปิดบนคอมเพื่อดาวน์โหลด',
    'phoneShare' => 'ส่งลิงก์ไปเปิดบนคอม', 'phoneShareText' => 'Phai Database Studio โปรแกรมจัดการฐานข้อมูล ภาษาไทย ใช้ฟรี', 'phoneCopied' => 'คัดลอกลิงก์แล้ว',
    'shotsH' => 'หน้าจอจริง', 'shotsSub' => 'ภาพจากโปรแกรมตอนทำงานจริง บนข้อมูลฝึกหัดของบทเรียน',
    'shots' => [
        ['main', 'หน้าต่างหลัก', 'ฐานข้อมูลและตารางอยู่ทางซ้าย แท็บของตารางที่เลือกอยู่ทางขวา'],
        ['sql-tab', 'เขียน SQL', 'เขียนคำสั่ง กดรัน ผลลัพธ์อยู่ข้างล่าง ข้อความบอกว่าแต่ละคำสั่งทำอะไร'],
        ['query', 'หน้าต่าง Query', 'สคริปต์ยาวหลายคำสั่ง เติมชื่อตารางและคอลัมน์ให้ บันทึกเป็นไฟล์ .sql ได้'],
        ['structure', 'โครงสร้างตาราง', 'แก้คอลัมน์ ดัชนี และ foreign key ในที่เดียว ดู SQL ที่จะรันก่อนบันทึก'],
        ['edit-rows', 'แก้ข้อมูล', 'แก้ในช่องได้เลย เพิ่ม ลบแถว แล้วบันทึกทีเดียว'],
        ['diagram', 'ไดอะแกรม', 'ตารางและความสัมพันธ์ ลากจัดได้ บันทึกเป็นภาพหรือ PDF และพิมพ์ได้'],
        ['plan', 'แผนการรัน', 'ดูว่าฐานข้อมูลจะหาข้อมูลอย่างไร โดยไม่ต้องรันจริง'],
        ['lessons-window', 'บทเรียน SQL', '18 บทภาษาไทย ลองรันได้ทุกตัวอย่าง มีแบบฝึกหัดและตรวจคำตอบให้'],
    ],
    'featH' => 'ครบสำหรับงานฐานข้อมูลทุกวัน', 'featSub' => 'ตั้งแต่เปิดดูข้อมูล จนถึงออกแบบ สำรอง และเข้ารหัส',
    'feat' => [
        ['ti-plug-connected', 'ต่อได้หลายแบบ', 'ไฟล์ SQLite และ phai-sql, MySQL, MariaDB, Percona, TiDB, PostgreSQL, CockroachDB, YugabyteDB, TimescaleDB, SQL Server, Firebird, MongoDB และ Redis / Valkey / Garnet'],
        ['ti-list-tree', 'Explorer', 'ฐานข้อมูล ตาราง วิว ฟิลด์ ดัชนี และ trigger เป็นต้นไม้ เซิร์ฟเวอร์ใหญ่ก็เปิดเร็ว เพราะอ่านเฉพาะส่วนที่กางดู'],
        ['ti-table', 'ดูและแก้ข้อมูล', 'แบ่งหน้า กรอง ค้นหา เพิ่มแถว แก้ในช่อง และบันทึกทีเดียวในธุรกรรมเดียว'],
        ['ti-layout-columns', 'ออกแบบตาราง', 'คอลัมน์ ชนิดข้อมูล ค่าเริ่มต้น คีย์หลัก ดัชนี และ foreign key เห็น SQL ที่จะรันก่อนบันทึก'],
        ['ti-code', 'เขียน SQL', 'สีตามไวยากรณ์ เติมชื่อตารางและคอลัมน์ หลายผลลัพธ์ในครั้งเดียว ผลเป็นตารางหรือข้อความ ประวัติคำสั่ง และแผนการรัน'],
        ['ti-hierarchy-3', 'ไดอะแกรม', 'ตารางและความสัมพันธ์ทั้งฐาน ลากจัดเอง บันทึกเป็น PNG หรือ PDF ที่ตัวหนังสือคมทุกขนาด และพิมพ์ได้'],
        ['ti-file-export', 'นำเข้า ส่งออก', 'ส่งออกเป็น SQL หรือ CSV รันไฟล์ .sql นำเข้า CSV สำรองและกู้คืนฐานข้อมูล'],
        ['ti-lock', 'เข้ารหัสไฟล์', 'ไฟล์ phai-sql เข้ารหัสแบบ SQLCipher พร้อมช่องกุญแจรายคน และกุญแจกู้คืน'],
        ['ti-keyboard', 'ปุ่มลัดคุ้นมือ', 'F5 รัน, Ctrl+L แผนการรัน, Ctrl+K Ctrl+C ใส่คอมเมนต์, Ctrl+T / Ctrl+D ผลแบบข้อความหรือตาราง, Alt+Break หยุดคำสั่ง'],
        ['ti-school', 'บทเรียน SQL ภาษาไทย', '18 บทตั้งแต่ SELECT จนถึงดัชนีและแผนการรัน บนข้อมูลร้านค้าฝึกหัด ตรวจคำตอบให้'],
        ['ti-refresh', 'อัปเดตเอง', 'เมนูตรวจหารุ่นใหม่ ดาวน์โหลดและตรวจไฟล์ให้ก่อนติดตั้ง'],
        ['ti-language', 'ไทย / อังกฤษ', 'สลับภาษาหน้าจอได้ ธีมสว่างหรือมืด และแสดงตัวอักษรไทยถูกต้องทุกที่'],
    ],
    'madeH' => 'ทำด้วย Phai Studio', 'madeP' => 'ทุกหน้าต่างของ Phai Database Studio ออกแบบด้วยการลากวางใน Phai Studio เขียนด้วยภาษา Rust และใช้ phai-sql ฐานข้อมูลของตระกูลไผ่เองในการเปิดไฟล์',
    'madeLink' => 'รู้จัก Phai Studio',
    'insH' => 'ติดตั้งง่าย', 'insSub' => 'ไม่ต้องใช้สิทธิ์ผู้ดูแลเครื่อง ไม่ต้องลงโปรแกรมอื่นเพิ่ม',
    'ins' => [
        'กด <b>ดาวน์โหลดตัวติดตั้ง</b> ได้ไฟล์ <code>Phai-Database-Studio-' . $release['version'] . '-setup.exe</code>',
        'ดับเบิลคลิกไฟล์ แล้วกด <b>ติดตั้ง</b> โปรแกรมลงให้ผู้ใช้คนนี้ พร้อมไอคอนบนเดสก์ท็อปและในเมนู Start',
        'เปิดโปรแกรม แล้วเลือก <b>ไฟล์ &gt; เพิ่มการเชื่อมต่อ</b> เพื่อเปิดไฟล์หรือต่อเซิร์ฟเวอร์ หรือกด F1 เปิดบทเรียน SQL',
    ],
    'smart' => 'ตัวติดตั้งยังไม่ได้เซ็นชื่อดิจิทัล Windows อาจขึ้นหน้าจอสีน้ำเงิน <b>Windows protected your PC</b> ให้กด <b>More info</b> แล้ว <b>Run anyway</b>',
    'uninst' => 'ถอนการติดตั้งได้จาก การตั้งค่า > แอป เหมือนโปรแกรมทั่วไป',
    'dlH' => 'ดาวน์โหลด', 'dlName' => 'Phai Database Studio ' . $release['version'] . ' สำหรับ Windows',
    'dlDesc' => 'ตัวติดตั้งไฟล์เดียว Windows 10 / 11 (64 บิต)',
    'dlMeta' => fn ($c) => "รุ่น {$release['version']} · {$mb} MB · ออกเมื่อ {$date} · <b>ดาวน์โหลดแล้ว " . number_format($c['downloads']) . ' ครั้ง</b>',
    'histH' => 'มีอะไรใหม่',
    'hist' => [
        ['1.0.0', '2 ธ.ค. 2569', [
            'รุ่นแรกบนเว็บ: เปิดไฟล์และต่อเซิร์ฟเวอร์ 13 แบบ ดู แก้ ค้นหา ออกแบบตาราง เขียน SQL และวาดไดอะแกรม',
            'Explorer อ่านเซิร์ฟเวอร์เฉพาะส่วนที่กางดู เปิดเซิร์ฟเวอร์ที่มีหลายร้อยตารางได้ในหนึ่งวินาที',
            'เชื่อมต่อและตัดการเชื่อมต่อได้ โปรแกรมจำไว้ให้',
            'ไดอะแกรมบันทึกเป็น PDF ตัวอย่างก่อนพิมพ์ และพิมพ์ได้',
            'ปุ่มลัดครบชุดสำหรับงาน SQL และเมนูตรวจหารุ่นใหม่',
        ]],
    ],
    'license' => 'ใช้ฟรีทุกงาน · ชื่อ Phai Database Studio และโลโก้เป็นของ Monrak Net',
    'quote' => 'เราได้เรียนรู้จากซอฟต์แวร์โอเพนซอร์สของผู้อื่นมามาก จึงขอมอบซอฟต์แวร์ตระกูลไผ่ เป็นวิทยาทานแก่ทุกคน ให้ใครก็ได้มาเรียนรู้ ใช้งาน และต่อยอดได้ฟรี',
    'family' => 'ตระกูลไผ่',
    'suite' => [
        ['https://phai-studio.monrak.net/', 'Phai Studio', 'เขียนโปรแกรม Windows ด้วย Rust ออกแบบหน้าจอแบบลากวาง', 'phai-studio.svg'],
        ['https://phai-sql.monrak.net/', 'phai-sql', 'ฐานข้อมูลของตระกูลไผ่ เขียนด้วย Rust ไฟล์ SQLite เข้ารหัสได้ ทำงานในเครื่องของคุณ', 'phai-sql.png'],
        ['https://phai-erp.monrak.net/', 'Phai ERP', 'ERP ภาษาไทย จัดซื้อ ขาย คลัง ผลิต บัญชี และภาษีไทย', 'phai-erp.svg'],
        ['https://phai-desk.monrak.net/', 'Phai Desk', 'รีโมทและดูแลเครื่อง Windows ในสำนักงาน', 'phai-desk.svg'],
        ['https://phai-suite.monrak.net/', 'Phai Suite', 'เซิร์ฟเวอร์สำนักงานสำเร็จรูป ลงครั้งเดียวได้ Phai ERP และ Phai Desk', 'phai-suite.svg'],
        ['https://www.monrak.net/#products', 'Phai Sign', 'เร็ว ๆ นี้ · ให้คู่ค้าและลูกค้านอกบริษัทเซ็นเอกสารออนไลน์ได้ ผลกลับเข้า Phai ERP พร้อมหลักฐานการลงนาม', 'phai-sign.svg'],
        ['https://www.monrak.net/#products', 'Phai AI', 'อยู่ในแผน · กล่อง AI ที่ตั้งในบริษัท ถามข้อมูลและเอกสารของบริษัทเป็นภาษาคนได้ ข้อมูลไม่ออกไปนอกบริษัท', 'ti-sparkles'],
        ['https://www.monrak.net/#products', 'PhaiCity', 'เร็ว ๆ นี้ · เกมสร้างและบริหารเมือง 3 มิติธีมไทย เล่นบนเว็บเบราว์เซอร์', 'phaicity.png'],
    ],
    'moreH' => 'ซอฟต์แวร์อื่นจาก Monrak Net',
    'more' => [
        ['https://desktopserver.monrak.net/', 'Monrak Desktop Server', 'Apache, MySQL และ PHP บน Windows ติดตั้งครั้งเดียวใช้ได้ทันที', 'desktopserver.png'],
        ['https://desktopaccess.monrak.net/', 'Monrak Desktop Access', 'รีโมตเดสก์ท็อปสำหรับองค์กร ใช้ผ่าน LAN และ VPN ไม่พึ่งเซิร์ฟเวอร์ภายนอก', 'desktopaccess.png'],
        ['https://www.monrak.net/', 'Monrak Net', 'บ้านของซอฟต์แวร์ตระกูลไผ่ ตั้งแต่ปี 2545', 'monrak.png'],
    ],
] : [
    'title' => 'Phai Database Studio — design and look into databases, files and servers, free, in Thai or English',
    'desc' => 'Phai Database Studio is a free database tool for Windows: SQLite and phai-sql files (encrypted too), MySQL, MariaDB, PostgreSQL, SQL Server, Firebird, MongoDB and Redis. Browse and edit rows, design tables, write SQL, draw diagrams and back up, with 18 SQL lessons in Thai built in.',
    'tag' => 'A gift of knowledge · Free · Thai and English',
    'h1' => 'Look after your databases <em>in one program</em>',
    'lead' => 'Open a database file on your computer or connect to the office server, then browse and edit its rows, design its tables, write SQL and draw its diagram, all in one place. It works on your own computer, with no cloud service in between, and has SQL lessons for beginners built in.',
    'btnDownload' => 'Download the installer', 'btnLessons' => 'See the SQL lessons',
    'statDownloads' => 'Downloads', 'statWin' => 'Runs on', 'statVersion' => 'Version', 'cta' => 'Download',
    'zoom' => 'Click to see it full size', 'prev' => 'Previous', 'next' => 'Next', 'close' => 'Close',
    'phoneH' => 'Phai Database Studio installs on a Windows computer', 'phoneP' => 'Send this link to your computer to download it.',
    'phoneShare' => 'Send the link to my computer', 'phoneShareText' => 'Phai Database Studio, a free database tool in Thai and English', 'phoneCopied' => 'Link copied',
    'shotsH' => 'Real screens', 'shotsSub' => 'Taken from the program at work, on the lessons\' practice data',
    'shots' => [
        ['main', 'The main window', 'The databases and tables on the left, the chosen table\'s tabs on the right'],
        ['sql-tab', 'Write SQL', 'Write a statement, run it, the rows come under it and Messages say what each statement did'],
        ['query', 'The Query window', 'Long scripts of many statements, table and column names completed, saved as .sql files'],
        ['structure', 'A table\'s structure', 'Columns, indexes and foreign keys in one place, the SQL shown before it is saved'],
        ['edit-rows', 'Edit rows', 'Change cells in place, add and delete rows, save once'],
        ['diagram', 'The diagram', 'Tables and how they join: drag them about, save as a picture or PDF, print it'],
        ['plan', 'The plan', 'How the database will find the rows, without running the query'],
        ['lessons-window', 'SQL lessons', '18 lessons in Thai, every example runs, with exercises checked for you'],
    ],
    'featH' => 'Everything for everyday database work', 'featSub' => 'From a first look at the rows to design, backups and encryption',
    'feat' => [
        ['ti-plug-connected', 'Many kinds', 'SQLite and phai-sql files, MySQL, MariaDB, Percona, TiDB, PostgreSQL, CockroachDB, YugabyteDB, TimescaleDB, SQL Server, Firebird, MongoDB and Redis / Valkey / Garnet'],
        ['ti-list-tree', 'Explorer', 'Databases, tables, views, fields, indexes and triggers as a tree. A large server opens fast: only what you open is read'],
        ['ti-table', 'Browse and edit', 'Pages, filters, search, new rows, cells changed in place and saved together in one transaction'],
        ['ti-layout-columns', 'Design tables', 'Columns, types, defaults, primary keys, indexes and foreign keys, with the SQL shown before it runs'],
        ['ti-code', 'Write SQL', 'Highlighting, table and column names completed, several result sets at once, as a grid or as text, history and the plan'],
        ['ti-hierarchy-3', 'Diagrams', 'A database\'s tables and how they join: arrange them, save a PNG or a PDF sharp at any zoom, print it'],
        ['ti-file-export', 'In and out', 'Export as SQL or CSV, run .sql files, import CSV, back up and restore'],
        ['ti-lock', 'Encrypted files', 'phai-sql files encrypted as SQLCipher does, with a key slot for each person and a recovery key'],
        ['ti-keyboard', 'Familiar keys', 'F5 runs, Ctrl+L shows the plan, Ctrl+K Ctrl+C comments, Ctrl+T / Ctrl+D results as text or grid, Alt+Break stops a query'],
        ['ti-school', 'SQL lessons in Thai', '18 lessons from SELECT to indexes and plans, on a practice shop\'s data, answers checked'],
        ['ti-refresh', 'Updates itself', 'Help > Check for Updates downloads the new version and checks the file before it installs'],
        ['ti-language', 'Thai / English', 'Switch the program\'s language, a light or dark theme, and Thai drawn right everywhere'],
    ],
    'madeH' => 'Made with Phai Studio', 'madeP' => 'Every window of Phai Database Studio was designed by drag and drop in Phai Studio and written in Rust, and it opens files with phai-sql, the Phai family\'s own database engine.',
    'madeLink' => 'About Phai Studio',
    'insH' => 'Easy to install', 'insSub' => 'No administrator rights, nothing else to install first',
    'ins' => [
        'Press <b>Download the installer</b> for <code>Phai-Database-Studio-' . $release['version'] . '-setup.exe</code>',
        'Double-click it and press <b>Install</b>: it installs for you, with an icon on the desktop and in the Start menu',
        'Open it and choose <b>File &gt; Add Connection</b> to open a file or a server, or press F1 for the SQL lessons',
    ],
    'smart' => 'The installer is not signed yet, so Windows may show a blue <b>Windows protected your PC</b> screen: press <b>More info</b>, then <b>Run anyway</b>.',
    'uninst' => 'Uninstall it from Settings > Apps, like any other program.',
    'dlH' => 'Download', 'dlName' => 'Phai Database Studio ' . $release['version'] . ' for Windows',
    'dlDesc' => 'One installer, Windows 10 / 11 (64-bit)',
    'dlMeta' => fn ($c) => "Version {$release['version']} · {$mb} MB · released {$date} · <b>downloaded " . number_format($c['downloads']) . ' times</b>',
    'histH' => 'What\'s new',
    'hist' => [
        ['1.0.0', '2 Dec 2026', [
            'First on the web: files and 13 kinds of server, browse, edit, search, design tables, write SQL and draw diagrams',
            'The Explorer reads a server only where it is opened: a server of hundreds of tables opens in a second',
            'Connect and Disconnect, remembered',
            'Diagrams saved as PDF, previewed and printed',
            'A full set of keys for SQL work, and Check for Updates',
        ]],
    ],
    'license' => 'Free for any work · The Phai Database Studio name and logo are Monrak Net\'s',
    'quote' => 'We have learned a great deal from other people\'s open-source software, so we give the Phai family of software to everyone as a gift of knowledge: anyone may learn from it, use it and build on it, free.',
    'family' => 'The Phai family',
    'suite' => [
        ['https://phai-studio.monrak.net/', 'Phai Studio', 'Build Windows programs in Rust, screens designed by drag and drop', 'phai-studio.svg'],
        ['https://phai-sql.monrak.net/', 'phai-sql', 'The Phai family\'s database, in Rust: SQLite files, encrypted if you wish, on your own machine', 'phai-sql.png'],
        ['https://phai-erp.monrak.net/', 'Phai ERP', 'A Thai ERP: purchasing, sales, inventory, production, accounting and Thai tax', 'phai-erp.svg'],
        ['https://phai-desk.monrak.net/', 'Phai Desk', 'Remote support and care for the office\'s Windows computers', 'phai-desk.svg'],
        ['https://phai-suite.monrak.net/', 'Phai Suite', 'A ready-made office server: Phai ERP and Phai Desk in one install', 'phai-suite.svg'],
        ['https://www.monrak.net/#products', 'Phai Sign', 'Coming soon · Partners and customers sign documents online, the result back in Phai ERP with proof of signing', 'phai-sign.svg'],
        ['https://www.monrak.net/#products', 'Phai AI', 'Planned · An AI box in the company: ask its data and documents in plain words, nothing leaves the company', 'ti-sparkles'],
        ['https://www.monrak.net/#products', 'PhaiCity', 'Coming soon · A 3D city-building game with a Thai look, played in the browser', 'phaicity.png'],
    ],
    'moreH' => 'More from Monrak Net',
    'more' => [
        ['https://desktopserver.monrak.net/', 'Monrak Desktop Server', 'Apache, MySQL and PHP on Windows, installed once and ready', 'desktopserver.png'],
        ['https://desktopaccess.monrak.net/', 'Monrak Desktop Access', 'Remote desktop for organizations over LAN and VPN, no outside server', 'desktopaccess.png'],
        ['https://www.monrak.net/', 'Monrak Net', 'The home of the Phai family, since 2002', 'monrak.png'],
    ],
];

$shot = fn (string $name) => v("shots/$name-" . ($th ? 'th' : 'en') . '.png');

/** A slider of screenshots on the left, and beside it what the one showing is. */
function gallery(array $T, callable $shot): string
{
    ob_start(); ?>
        <div class="gallery">
            <div class="slider">
                <div class="slides">
                    <?php foreach ($T['shots'] as $i => [$f, $h, $p]): ?>
                        <a class="slide" href="<?= $shot($f) ?>" data-gallery="screens" data-caption="<?= e("$h — $p") ?>" data-h="<?= e($h) ?>" data-p="<?= e($p) ?>" data-more="[]"><img src="<?= $shot($f) ?>" alt="<?= e($h) ?>" width="1100" height="732" loading="<?= $i ? 'lazy' : 'eager' ?>"></a>
                    <?php endforeach ?>
                </div>
                <button type="button" class="nav-btn sl-prev" aria-label="<?= e($T['prev']) ?>"><i class="ti ti-chevron-left"></i></button>
                <button type="button" class="nav-btn sl-next" aria-label="<?= e($T['next']) ?>"><i class="ti ti-chevron-right"></i></button>
                <span class="zoom"><i class="ti ti-photo"></i> <?= e($T['zoom']) ?></span>
            </div>
            <div class="shot-info" aria-live="polite">
                <span class="shot-n"><b>01</b> / <?= sprintf('%02d', count($T['shots'])) ?></span>
                <h3><?= e($T['shots'][0][1]) ?></h3>
                <p><?= e($T['shots'][0][2]) ?></p>
                <ul></ul>
            </div>
        </div>
<?php return ob_get_clean();
}

$base = 'https://phai-dbstudio.monrak.net/';
$share = fn (string $cls) => '<button type="button" class="btn ' . $cls . ' js-share" data-url="' . $base . '#download" data-text="' . e($T['phoneShareText']) . '" data-done="' . e($T['phoneCopied']) . '"><i class="ti ti-send"></i> ' . e($T['phoneShare']) . '</button>';
?><!doctype html>
<html lang="<?= $lang ?>">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title><?= e($T['title']) ?></title>
    <meta name="description" content="<?= e($T['desc']) ?>">
    <link rel="canonical" href="<?= $base ?>">
    <link rel="alternate" hreflang="th" href="<?= $base ?>?lang=th">
    <link rel="alternate" hreflang="en" href="<?= $base ?>?lang=en">
    <meta property="og:title" content="Phai Database Studio">
    <meta property="og:description" content="<?= e($T['desc']) ?>">
    <meta property="og:type" content="website">
    <meta property="og:image" content="<?= $base ?>assets/shots/main-<?= $th ? 'th' : 'en' ?>.png">
    <link rel="icon" href="<?= v('logo.png') ?>" type="image/png">
    <link rel="stylesheet" href="<?= v('tabler-icons/tabler-icons.min.css') ?>">
    <link rel="stylesheet" href="<?= v('site.css') ?>">
</head>
<body>
<div id="grid-bg" aria-hidden="true"></div>

<header class="top">
    <div class="wrap top-row">
        <a class="brand" href="<?= $B ?>"><img src="<?= v('logo.png') ?>" alt="" width="34" height="34"><span><small>MONRAK</small><b>Phai Database Studio</b></span></a>
        <nav class="nav">
            <a class="hide-sm" href="#screens"><i class="ti ti-photo"></i> <?= e($T['shotsH']) ?></a>
            <a class="hide-sm" href="#features"><i class="ti ti-sparkles"></i> <?= $th ? 'ความสามารถ' : 'Features' ?></a>
            <a class="hide-sm" href="#install"><i class="ti ti-package"></i> <?= e($T['insH']) ?></a>
            <a class="hide-sm" href="#history"><i class="ti ti-history"></i> <?= e($T['histH']) ?></a>
            <a class="gh" href="https://github.com/kirati-ai/phai-dbstudio" title="<?= $th ? 'ซอร์สโค้ดบน GitHub' : 'Source code on GitHub' ?>"><i class="ti ti-brand-github"></i> GitHub</a>
            <a class="lang" href="?lang=<?= $th ? 'en' : 'th' ?>"><i class="ti ti-world"></i> <?= $th ? 'EN' : 'ไทย' ?></a>
            <a class="cta" href="#download"><?= e($T['cta']) ?> <i class="ti ti-arrow-right"></i></a>
        </nav>
    </div>
</header>

<main>
<section class="hero">
    <div class="wrap hero-row">
        <div>
            <span class="label"><i class="ti ti-bolt"></i> <?= e($T['tag']) ?></span>
            <h1><?= $T['h1'] ?></h1>
            <p class="lead"><?= e($T['lead']) ?></p>
            <?php if ($phone): ?><p class="phone-note"><i class="ti ti-device-desktop"></i><span><b><?= e($T['phoneH']) ?></b><?= e($T['phoneP']) ?></span></p><?php endif ?>
            <div class="actions">
                <?php if ($phone): ?><?= $share('btn-primary') ?><?php else: ?><a class="btn btn-primary" href="<?= $B ?>download/setup" rel="nofollow"><i class="ti ti-download"></i> <?= e($T['btnDownload']) ?></a><?php endif ?>
                <a class="btn btn-ghost" href="#screens"><i class="ti ti-school"></i> <?= e($T['btnLessons']) ?></a>
            </div>
            <div class="stats">
                <div><small><?= e($T['statDownloads']) ?></small><b><?= number_format($c['downloads']) ?></b></div>
                <div><small><?= e($T['statWin']) ?></small><b>Windows</b></div>
                <div><small><?= e($T['statVersion']) ?></small><b><?= e($release['version']) ?></b></div>
            </div>
        </div>
        <div class="hero-art" aria-hidden="true"><img src="<?= v('logo.png') ?>" alt="" width="300" height="300"></div>
    </div>
</section>

<section id="screens" class="section tint">
    <div class="wrap">
        <span class="label">Real screens</span>
        <h2><?= e($T['shotsH']) ?></h2>
        <p class="sub"><?= e($T['shotsSub']) ?></p>
        <?= gallery($T, $shot) ?>
    </div>
</section>

<section id="features" class="section">
    <div class="wrap">
        <span class="label">Features</span>
        <h2><?= e($T['featH']) ?></h2>
        <p class="sub"><?= e($T['featSub']) ?></p>
        <div class="grid g3">
            <?php foreach ($T['feat'] as [$icon, $h, $p]): ?>
                <article class="card"><div class="icon"><i class="ti <?= $icon ?>"></i></div><h3><?= e($h) ?></h3><p><?= e($p) ?></p></article>
            <?php endforeach ?>
        </div>
    </div>
</section>

<section id="made" class="section tint">
    <div class="wrap">
        <span class="label">Made with Phai Studio</span>
        <h2><?= e($T['madeH']) ?></h2>
        <p class="sub"><?= e($T['madeP']) ?></p>
        <p><a class="btn btn-ghost" href="https://phai-studio.monrak.net/" target="_blank" rel="noopener"><i class="ti ti-external-link"></i> <?= e($T['madeLink']) ?></a></p>
    </div>
</section>

<section id="install" class="section">
    <div class="wrap">
        <span class="label">Install</span>
        <h2><?= e($T['insH']) ?></h2>
        <p class="sub"><?= e($T['insSub']) ?></p>
        <div class="grid g3">
            <?php foreach ($T['ins'] as $i => $s): ?>
                <article class="card step"><span class="num"><?= $i + 1 ?></span><p><?= $s ?></p></article>
            <?php endforeach ?>
        </div>
        <p class="note mt"><i class="ti ti-shield-exclamation"></i> <?= $T['smart'] ?></p>
        <p class="note"><i class="ti ti-trash"></i> <?= e($T['uninst']) ?></p>
    </div>
</section>

<section id="download" class="section tint">
    <div class="wrap">
        <span class="label">Download</span>
        <h2><?= e($T['dlH']) ?></h2>
        <div class="card main file mt">
            <div>
                <h3><?= e($T['dlName']) ?></h3>
                <p><?= e($T['dlDesc']) ?></p>
                <details><summary><code><?= e($release['file']) ?></code></summary><?php if ($release['sha256']): ?><small>SHA-256 <code class="sha"><?= e($release['sha256']) ?></code></small><?php endif ?></details>
            </div>
            <?php if ($phone): ?><?= $share('btn-primary') ?><?php else: ?><a class="btn btn-primary" href="<?= $B ?>download/setup" rel="nofollow"><i class="ti ti-download"></i> <?= $mb ?> MB</a><?php endif ?>
        </div>
        <p class="note mt"><?= $T['dlMeta']($c) ?></p>
    </div>
</section>

<section id="history" class="section">
    <div class="wrap">
        <span class="label">Releases</span>
        <h2><?= e($T['histH']) ?></h2>
        <div class="history">
            <?php foreach ($T['hist'] as [$ver, $when, $items]): ?>
                <article class="card release"><h3><?= e($ver) ?> <small><?= e($when) ?></small></h3>
                    <ul class="muted"><?php foreach ($items as $it): ?><li><?= e($it) ?></li><?php endforeach ?></ul></article>
            <?php endforeach ?>
        </div>
    </div>
</section>
</main>

<footer class="foot">
    <div class="wrap">
        <p class="note"><?= e($T['license']) ?></p>
        <blockquote><?= e($T['quote']) ?></blockquote>
        <h3><?= e($T['family']) ?></h3>
        <div class="grid g3 family">
            <?php foreach ($T['suite'] as [$href, $b, $s, $logo]): ?>
                <a class="card" href="<?= $href ?>"><?php if (str_starts_with($logo, 'ti-')): ?><span class="family-logo icon-only"><i class="ti <?= $logo ?>"></i></span><?php else: ?><img class="family-logo" src="<?= v('family/' . $logo) ?>" alt="" width="40" height="40" loading="lazy"><?php endif ?><b><?= e($b) ?></b><span><?= e($s) ?></span></a>
            <?php endforeach ?>
        </div>
        <h3 class="mt"><?= e($T['moreH']) ?></h3>
        <div class="grid g3 family">
            <?php foreach ($T['more'] as [$href, $b, $s, $logo]): ?>
                <a class="card" href="<?= $href ?>"><?php if (str_starts_with($logo, 'ti-')): ?><span class="family-logo icon-only"><i class="ti <?= $logo ?>"></i></span><?php else: ?><img class="family-logo" src="<?= v('family/' . $logo) ?>" alt="" width="40" height="40" loading="lazy"><?php endif ?><b><?= e($b) ?></b><span><?= e($s) ?></span></a>
            <?php endforeach ?>
        </div>
        <p class="copy">© 2026 <a href="https://www.monrak.net/">Monrak Net</a> · <a href="https://github.com/kirati-ai/phai-dbstudio"><i class="ti ti-brand-github"></i> <?= $th ? 'ซอร์สโค้ดบน GitHub' : 'Source on GitHub' ?></a> · <?= $th ? 'ทำด้วยความรักในอินเทอร์เน็ต' : 'made with a love of the internet' ?></p>
    </div>
</footer>

<div class="lightbox" id="lightbox" hidden>
    <button type="button" class="lb-close" aria-label="<?= e($T['close']) ?>"><i class="ti ti-x"></i></button>
    <button type="button" class="lb-prev" aria-label="<?= e($T['prev']) ?>"><i class="ti ti-chevron-left"></i></button>
    <button type="button" class="lb-next" aria-label="<?= e($T['next']) ?>"><i class="ti ti-chevron-right"></i></button>
    <div class="lb-stage"><img alt=""></div>
    <p class="lb-caption"></p>
</div>

<script src="<?= v('thai-wrap.js') ?>"></script>
<script src="<?= v('site.js') ?>"></script>
<script>
// A visitor is counted once a person does something on the page - moves the mouse, scrolls,
// touches or types - not when a monitoring robot only opens it.
(() => {
    let done = false;
    const seen = () => {
        if (done) return;
        done = true;
        ['pointermove', 'scroll', 'touchstart', 'keydown'].forEach((e) => removeEventListener(e, seen));
        setTimeout(() => navigator.sendBeacon && navigator.sendBeacon('<?= $B ?>seen'), 800);
    };
    ['pointermove', 'scroll', 'touchstart', 'keydown'].forEach((e) => addEventListener(e, seen, { passive: true }));
})();
</script>
</body>
</html>
