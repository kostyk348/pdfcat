## v0.7.0 — парсер /Differences + LZW + RunLength, интерфейс, ещё скорость

- **`/Differences`**: `FontMap.diff` (код → символ), парсинг `/Encoding` (dict или ссылка) →
  `/Differences`; глифовые имена Latin-1 + `uniXXXX`/`uXXXX` + лигатуры (`glyph_char`); приоритет:
  diff → ToUnicode cmap → WinAnsi.
- **Фильтры**: `lzw_decode` (9–12 бит MSB-first, Clear/EOD, EarlyChange 0/1, толерантный обрыв) и
  `rle_decode` — в потоках страниц (`stream_of`), в xref/object streams (`raw_stream`) и в цепочках.
- **UI**: клик по узлу графа → файлы узла в «Результатах» (`graph_nodes`, заполняются в draw_graph);
  тонкие скроллбары у дерева/результатов; Ctrl+колесо над превью — масштаб (×1.15, 25–800%, % в
  заголовке), двойной клик — сброс к «по ширине»; `SetProcessDPIAware` (Win7+).
- **Скорость**: `Catalog::load` читает арену прямо в свой Vec (без второй копии 6.6 МБ файла).
- 32 теста (+5: LZW вектор и roundtrip, RLE, глифовые имена, /Differences).
- README: «Честные ограничения» ещё раз актуализированы; таблица паритета — `docs/parity-v0.7.0.md`.

## v0.6.0 — скорость загрузки, интерфейс, Win7

- **Дерево O(N²)→O(N log N)**: `rebuild_tree` фильтровал все каталоги на каждый узел; теперь
  `tree_items` — один проход (20 000 каталогов / 60 000 файлов: 168–195 мс против 398–436 мс warm,
  368 против 800 мс cold). Тест-страж: 20k+60k < 1.5 c.
- **Граф — из кэша** (`graph_dirs`/`graph_files`): раньше на каждый кадр строилась карта и для каждого
  узла сканировались все записи. Сбрасывается при перезагрузке каталога.
- **BM25-индекс в памяти** (`UiState.index`): раньше `Bm25::load` с диска на каждый Enter.
- **DIB-кэш страницы** (`PageCache` + BitBlt): WM_PAINT больше не растрирует страницу заново
  (мигание каретки/статус/прокрутка → блит); рендер только при смене дока/страницы/zoom/offset/размера.
  Тест `page_cache_renders_ink` (рендер в кэш + блит → чернила на месте).
- **Шрифты кэшируются** (thread-local `FONTS` по fpx/начертанию/повороту); отладочные env-флаги
  через `OnceLock` (было: `std::env::var` на каждый текстовый/графический оператор → вклад до 2.4×
  в старте с превью: 561–881 мс → 232–267 мс).
- **UI**: Esc не выходит (`PostQuitMessage` убран) — снимает фокус/чистит поле; Ctrl+F (GetKeyState);
  ←/→/Home/End/Delete; каретка по клику; колесо по регионам + clamp; курсор-рука над кликабельным
  (WM_MOUSEMOVE); row_h результатов 24 везде (клик попадал на строку выше); Enter не запускает поиск дважды.
- **Win7**: `#![cfg_attr(all(not(debug_assertions), not(test)), windows_subsystem = "windows")]` — нет
  мелькания консоли; CLI-команды подключаются к консоли родителя (`AttachConsole`), перенаправленный
  stdout не трогается; диалог папки — `CoInitializeEx` + `CoTaskMemFree`; правильная команда сборки —
  `cargo +1.77.2-x86_64-pc-windows-gnu build --release --target x86_64-pc-windows-gnu`
  (`+1.77.2` без суффикса — MSVC-тулчейн, падал). PE: Subsystem GUI, SubsystemVersion 6.0,
  импорты только Win7-набор (KERNEL32/USER32/GDI32/SHELL32/OLE32/ADVAPI32/bcrypt/UCRT KB2999226).
- **CLI `index [лимит]`** — появился (`pipeline::index_catalog_lim`), `help` печатает актуальную версию.
- README: устаревшие «ограничения» (xref/objstm, JPEG) актуализированы; таблица замеров обновлена.
- 27 тестов (+3). Таблица паритета: docs/parity-v0.6.0.md.

## v0.5.1 — поиск на реальных PDF + шрифты

- **Критический фикс поиска**: doc_len в чанках индексировался локальными id — «дырки» от битых
  файлов сдвигали отображение, поиск по существующим словам завершался крашем (index out of bounds).
  Теперь doc_id глобальный, merge_chunk растягивает doc_len нулями, фикстура index_real.pdfcat —
  регрессионный тест на реальном индексе.
- **Шрифты**: начертание из /BaseFont — bold/italic/mono (Consolas для моно), это улучшает вид рендера
  реальных документов (встроенные шрифты по-прежнему заменяются системными).
- Поиск «Modbus» по user_manual.pdf (PDF 1.5, 40 страниц): score 4.165, 66 мкс.
- 24 теста.

## v0.5.0 — реальные PDF: xref-потоки и object streams

- PDF 1.5+: разбор **xref-потоков** (/Type /XRef, /W, /Index, PNG-предиктор 12) и **object streams**
  (/Type /ObjStm, /N, /First) — раньше 6 из 9 реальных PDF падали с «xref streams (PDF 1.5+)»,
  теперь парсятся (осталось 2 битых файла без /Catalog — честная плитка «Ошибки»).
- inflate: терпимая распаковка — /Length некоторых файлов включает завершающий CR/LF перед endstream.
- Скан больше не индексирует текст сам: кнопка «Сканировать…» строит только каталог (быстро на
  больших сетевых папках), «Индексировать» — отдельная кнопка (8 потоков, прогресс в статусе).
- 23 теста (добавлен тест распаковки реального object stream).

## v0.4.3 — фикс вылета на Win7 (LoadImageW)

- startup.log пользователя: последняя строка «GetModuleHandleW ok», «LoadImageW(иконка)» не напечатана —
  вылет внутри LoadImageW при загрузке иконки из нашего .rsrc (Win7-загрузчик иконок не переваривает
  ресурс, собранный windres из многосайзового ico; на Win10/11 не воспроизводится).
- Фикс: h_icon = 0 (системная иконка окна). Иконка exe в Проводнике/панели задач остаётся из ресурса.
- 22/22 теста.

## v0.4.2 — диагностика вылета на Win7 + subsystem 6.0

- Проверено по PE-заголовкам и импортам: v0.3.0/v0.4.0/v0.4.1 имеют одинаковый набор импортов
  (+cos, StretchDIBits, CreateThread, LoadImageW) — все функции существуют в Win7; SubsystemVersion
  у v0.4.0/v0.4.1 = 5.2 (XP) — загрузчик их пропускает. Причина вылета на машине пользователя
  не в импортах/заголовке.
- `startup.log` (%LOCALAPPDATA%\pdfcat\startup.log): стадии старта GUI (RegisterClass, LoadImage
  иконки, CreateWindow) + паник-хук с текстом паники — паттерн dxfsign.
- SubsystemVersion явно 6.0 для gnu-таргета (build.rs): winlibs ld молча менял минимум; фиксирует
  поведение независимо от версии binutils.

## v0.4.1 — иконка приложения

- Иконка (маскот: кото-девочка + PDF-лупа) с прозрачными углами: заливка белого от углов кадра
  (BFS, порог 235), ореол смягчён; внутренние белые элементы (лицо, PDF) не тронуты.
- Многосайзовый `assets/pdfcat.ico`: 16/24/32/48/64/128 (BMP DIB 32bpp) + 256 (PNG-сжатая запись).
- Вшита без зависимостей: `build.rs` вызывает `windres assets/resource.rc -O coff`,
  объект линкуется `cargo:rustc-link-arg-bins` (windres из Mingw-w64; нет — предупреждение).
- Окно: `LoadImageW(hinst, MAKEINTRESOURCE(1), IMAGE_ICON, LR_DEFAULTSIZE)` в WndClassW.
- README: иконка в шапке.

# pdfcat v0.3.0 — визуальный превью PDF с пролистыванием

## Русский
Превью в окне теперь показывает **саму страницу PDF** (свой растеризатор: текст с позициями
и поворотами, линии, прямоугольники, цвета; клип по MediaBox). Навигация: ◀ ▶ по страницам,
колесо — прокрутка листа, масштаб по ширине плитки. Плюс всё из v0.2.0: окно Bento,
дерево и граф, BM25-поиск с кириллицей, БД рядом с exe, диск только читается.

Честные ограничения рендера: без картинок (DCT/CCITT), шейдингов, клип-путей и встроенных
шрифтов (замена системным Segoe UI). Тесты 18/18. Win7: `pdfcat-0.3.0-win7-x64.exe` (595 КБ).

## English
The preview tile now renders **the actual PDF page** (own content-stream rasterizer: positioned
text with 90° rotations, lines, rectangles, colors; MediaBox clipping). Navigation: ◀ ▶ pages,
wheel to scroll, fit-width by default. Plus everything from v0.2.0: Bento window, tree and graph
views, Cyrillic BM25 search, DB next to the exe, read-only drive.

Honest renderer limits: no images (DCT/CCITT), no shadings, no clip paths, no embedded fonts
(substituted with system Segoe UI). Tests 18/18. Win7: `pdfcat-0.3.0-win7-x64.exe` (595 KB).
## v0.4.0 — превью-основа экрана, JPEG, автоматизация горячих путей

- JPEG-DHT: счётчики кодов по длинам интерпретировались как per-symbol длины → новый `build_huff_from_counts`.
- IDCT: двойной level shift (+128 в IDCT и при записи в план) — убран из IDCT.
- `stream_of`: DCTDecode — терминальный фильтр, байты проходят сырыми (раньше Unsupported).
- Композиция матриц: `cm`/`Td`/`TD`/`T*` — `st.ctm.mul(&m)` (column-vector), `Tm` — замена.
- UI: превью — главная область; сайдбар 340 px (поиск/результаты/каталог/статистика).
- Фон-поток: `pipeline::scan_and_index` в `std::thread::spawn`, прогресс `Arc<Mutex<String>>`,
  перезагрузка каталога/индекса по флагу `reload_requested` в таймере (200 мс).
- Параллельная индексация: чанки по 8 потокам, локальные doc_id, слияние `Bm25::merge_chunk(part, offset)`.
  Ошибки суммируются по чанкам; join обязателен (регрессия: результаты дропались).
- Горячие пути (замеры): скан 360 файлов — 7–37 мс; индекс 120 PDF — 51–819 мс (холодный/тёплый);
  BM25-запрос — 59–72 мкс; SIMD AVX2/SSE2 в ядре BM25 (без изменений).

