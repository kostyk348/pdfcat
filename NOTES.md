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

