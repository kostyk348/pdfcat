# pdfcat

<p align="center"><img src="assets/icon.png" width="192" alt="pdfcat"></p>

**Каталогизатор PDF на сетевом диске с полнотекстовым поиском (BM25). Rust, ноль зависимостей, Windows 7.**

Указываете сетевой диск — программа собирает каталог всех папок и PDF как граф (только чтение!), строит
полнотекстовый индекс и ищет по имени и по содержимому, включая кириллицу через ToUnicode.

[English below](#english)

## Парсер и интерфейс (v0.7.0)

- **парсер**: `/Differences`-кодировки простых шрифтов (глифовые имена Latin-1, `uniXXXX`/`uXXXX`,
  базовые лигатуры), фильтры **LZWDecode** и **RunLengthDecode** — в потоках страниц, xref/object
  streams и в цепочках фильтров;
- **интерфейс**: клик по узлу **графа** показывает его файлы (раньше клик работал только в дереве);
  тонкие индикаторы прокрутки у списков; **Ctrl+колесо** над страницей — масштаб (+ процент в
  заголовке), двойной клик по странице — сброс к «по ширине»; DPI-awareness окна
  (на масштабированных дисплеях текст больше не мылится);
- **скорость**: загрузка каталога без лишней копии арены (арена читается прямо в свой буфер);
- тесты 32/32.

## Скорость и интерфейс (v0.6.0)

- **страница больше не перерисовывается на каждый кадр**: растрируется один раз в DIB-кэш,
  перерисовки окна (мигание каретки, статус, прокрутка списков) блитят готовый растр;
- **шрифты кэшируются** (HFONT по размеру/начертанию/повороту), отладочные флаги читаются один раз;
- **старт на большом каталоге**: дерево строится за O(N log N) (было O(N²): 20 000 каталогов /
  60 000 файлов — 168–195 мс вместо 398–436 мс); граф — из кэша структуры, а не пересканированием
  всех записей на каждый узел; BM25-индекс грузится один раз в память, а не на каждый Enter;
- **интерфейс**: Esc больше не закрывает приложение (снимает фокус/чистит поле), Ctrl+F — в поиск,
  ←/→/Home/End/Delete работают, клик ставит каретку по позиции, колесо скроллит только свой список
  с ограничением, курсор-рука над кликабельным, исправлен клик по результатам (смещение на строку);
- **Win7**: сборка `cargo +1.77.2-x86_64-pc-windows-gnu build --release --target x86_64-pc-windows-gnu`;
  GUI-подсистема (нет мелькания консоли; CLI подключается к консоли родителя через AttachConsole);
  диалог выбора папки с CoInitialize; PE SubsystemVersion 6.0, импорты только из Win7-набора;
- **CLI**: `pdfcat index [лимит]` появился наконец (README его обещал, а руки не дошли).

## Превью — основа экрана + картинки JPEG (v0.4.0)

- плитка «Превью PDF» теперь **главная область окна** (~75% ширины); поиск, результаты,
  каталог и статистика — компактный сайдбар справа;
- **полный рендер страницы**: текст с позициями и поворотами, примитивы, клип по MediaBox
  **и изображения JPEG (DCTDecode)** через собственный DCT-декодер (baseline, YCbCr/Gray, 4:2:0);
- скан + индексация — **в фоновом потоке** с живым прогрессом в статусной строке (окно не виснет);
- индексация **параллельная** (8 потоков): 120 PDF / 90 000 токенов ≈ 50–90 мс на тёплом кеше;
- исправлены композиция матриц `cm`/`Td`/`T*` (column-vector порядок) и проход DCTDecode в `stream_of`.

## Окно Bento + визуальный превью PDF (v0.3.0)

Запуск **без аргументов** открывает окно Bento Grids на GDI (тёмная тема, сетка 8 px):
- плитки: «Каталог» (дерево **и** граф — оба режима), «Результаты поиска» с полем ввода и каретой,
  «Статистика», «Превью текста»;
- кнопка «Сканировать…» → выбор папки → скан + индексация (сетевой диск **не изменяется**);
- двойной клик по PDF — открыть в просмотрщике (`ShellExecuteW`, тоже только чтение);
- БД хранится **рядом с exe** (портативно), при отказе прав — fallback `%LOCALAPPDATA%\pdfcat`;
- OCR не существует по решению владельца — сканы ищутся только по имени.

## Возможности CLI (E0)

- `pdfcat scan <путь> [глубина]` — рекурсивный каталог (UNC/локальные диски), SoA-пулы, арена строк
- `pdfcat index [лимит]` — извлечение текста PDF собственным парсером (0 зависимостей) + BM25-индекс
- `pdfcat search <запрос>` — BM25 по содержимому (если индекс построен) или по имени
- `pdfcat stats` · `pdfcat peek <N>` — диагностика
- **Строгое правило: сетевой диск не изменяется ни на байт** — база каталога (`catalog.pdfcat`, формат
  `PDFCAT 1`) и индекс (`index.pdfcat`, `PDFBM25 1`) пишутся только локально.

## Замеры (реальные прогоны, Windows 11, warm cache)

| Операция | Результат |
|---|---|
| Скан: 60 каталогов / 360 файлов / 120 PDF | 13 мс |
| Индексация: 600 страниц / 90 000 токенов / 120 PDF | 205 мс (0,34 мс/страница), линейно |
| Старт + кадр, каталог 20 000 каталогов / 60 000 файлов | **168–195 мс** (v0.5.1: 398–436 мс) |
| Старт + кадр с превью (40 стр. PDF) | **232–267 мс** (v0.5.1: 561–881 мс) |
| Поиск BM25 (9 PDF / 8 537 токенов) | 27–44 мкс, индекс в памяти |
| Win7-сборка (rustc 1.77.2, `x86_64-pc-windows-gnu`) | exe ~932 КБ, GUI-подсистема |
| Тесты | **32/32** |

## Честные ограничения парсера

Поддержано: классический xref (+fallback-скан «N G obj»), **xref-потоки и object streams (PDF 1.5+)**,
`/FlateDecode` (свой inflate), **`/LZWDecode`**, **`/RunLengthDecode`**, literal/hex строки,
WinAnsi/PDFDocEncoding, **`/Differences`-кодировки глифов** простых шрифтов, **Type0/Identity-H через
`/ToUnicode` (bfchar/bfrange) — кириллица Word-экспортов**, `/Length` (в т.ч. косвенная).
Рендер превью: текст с позициями/поворотами и начертанием из `/BaseFont`, векторные примитивы,
клип по MediaBox, **изображения JPEG (DCTDecode)** (baseline, YCbCr/Gray, 4:2:0).
Пропускается с причиной: шифрованные PDF, шейдинги, clip-пути, встроенные шрифты (замена системными).
Сканы без текстового слоя — ищутся только по имени (OCR нет по решению владельца).

## Запуск

```bat
pdfcat.exe scan \\server\share\docs
pdfcat.exe index
pdfcat.exe search "смета вентиляция"
```

Сборка: `cargo build --release`; для Win7: `cargo +1.77.2-x86_64-pc-windows-gnu build --release --target x86_64-pc-windows-gnu`
(требуется KB2999226 на целевой машине). Примечание: `cargo +1.77.2` без суффикса — это MSVC-тулчейн.

## Архитектура

Hexagonal: порты `Source / TextExtractor / Searcher / CatalogStore`; домен (DDD) — `Catalog` с
инвариантами; память (DOP) — SoA-пулы и арена строк; SIMD-ядро BM25 (AVX2 gather, рантайм-детект).
Подробное решение: `docs/pdfcat-solution.md`.

## Планы

E2 — PDF 1.5 (xref/object streams), `/Differences`, LZW; E3 — наблюдение за изменениями;
E4 — параллельная индексация + mmap-индекс; E5 — сниппеты и горизонтальный скролл графа; E6 — сжатие индекса.

---

<a name="english"></a>
## English

**PDF catalog organizer for network drives with full-text search (BM25). Rust, zero dependencies, Windows 7.**

- `scan <path> [depth]` — recursive catalog (UNC/local), SoA pools, string arena
- `index [limit]` — text extraction by a self-contained PDF parser + BM25 index
- `search <query>` — BM25 over contents (after `index`) or filename fallback
- **Strict rule: the network drive is never written to** — the catalog (`catalog.pdfcat`, `PDFCAT 1`)
  and the index (`index.pdfcat`, `PDFBM25 1`) are stored locally only.

What's new in v0.7.0: /Differences glyph encodings for simple fonts, LZWDecode and RunLengthDecode
filters (page content, xref/object streams and filter chains), graph node clicks (shows the node's
files), thin list scrollbars, Ctrl+wheel page zoom (percent in the header; double-click resets), DPI
awareness, and a catalog load without an extra arena copy. 32/32 tests.

What's new in v0.6.0: the page is rasterised once into a DIB cache and blitted on repaints; fonts
are cached (HFONT) and debug env flags are read once; startup tree is O(N log N) instead of O(N²)
(20 000 dirs / 60 000 files: 168–195 ms vs 398–436 ms), the graph cache replaces per-node full scans,
and the BM25 index is loaded once into memory instead of on every Enter. UI fixes: Esc no longer
quits (clears focus/query), Ctrl+F focuses search, arrows/Home/End/Delete work, click positions the
caret, wheel scrolls only its own list with clamping, hand cursor over clickable items, results
click offset fixed. Win7 build — GUI subsystem, SubsystemVersion 6.0, Win7-only imports;
`cargo +1.77.2-x86_64-pc-windows-gnu build --release --target x86_64-pc-windows-gnu`. New CLI:
`pdfcat index [limit]`.

Benchmarks (real runs, warm cache): scan 360 files / 120 PDFs in **13 ms**; index 600 pages /
90 000 tokens in **205 ms** (linear); startup + frame on 20 000 dirs / 60 000 files **168–195 ms**;
startup with a 40-page preview **232–267 ms**; BM25 query **27–44 µs**; Win7 build (rustc 1.77.2,
`x86_64-pc-windows-gnu`) — **932 KB** exe; **32/32 tests**.

Supported PDF subset: classic xref + "N G obj" fallback scan, **xref streams and object streams
(PDF 1.5+)**, FlateDecode (own inflate), **LZWDecode**, **RunLengthDecode**, literal/hex strings,
WinAnsi/PDFDocEncoding, **/Differences glyph encodings** for simple fonts, Type0/Identity-H via
/ToUnicode (bfchar/bfrange — Cyrillic from Word exports), /Length (incl. indirect). Preview renderer:
positioned text with 90° rotations and /BaseFont styles, vector primitives, MediaBox clipping,
**JPEG (DCTDecode) images**. Skipped with reason: encrypted files, shadings, clip paths, embedded
fonts (system substitution); scans without a text layer (search by name only, no OCR by owner's
decision).

MIT. Docs: `docs/pdfcat-solution.md` (RU).
