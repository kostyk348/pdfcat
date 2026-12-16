## RU

**pdfcat 0.6.0 — скорость, интерфейс, Win7.**

- **Старт и перерисовка быстрее.**
  - Дерево каталога: O(N log N) вместо O(N²) (20 000 каталогов / 60 000 файлов: 168–195 мс
    против 398–436 мс; холодный старт 368 против 800 мс).
  - Граф строится один раз в кэш (раньше — пересканирование всех записей на каждый узел).
  - BM25-индекс остаётся в памяти (раньше загружался с диска на каждый Enter).
  - Страница PDF растрируется один раз в DIB-кэш и блитится при перерисовках (мигание каретки,
    статус, прокрутка списков больше не перерисовывают страницу). Старт с превью 40-страничного
    PDF: 232–267 мс против 561–881 мс.
  - Шрифты кэшируются; отладочные флаги читаются один раз.
- **Интерфейс.** Esc больше не закрывает приложение (снимает фокус/чистит поле); Ctrl+F ставит
  фокус в поиск; работают ←/→/Home/End/Delete в поле; клик ставит каретку по позиции; колесо
  прокручивает только свой список и не уезжает в пустоту; курсор-рука над кликабельным;
  исправлен клик по результатам (смещение на строку); Enter не запускает поиск дважды.
- **Win7.** GUI-подсистема: нет мелькания консоли (CLI-команды подключаются к консоли родителя).
  Диалог выбора папки инициализирует COM (нужно на Win7). Правильная команда сборки:
  `cargo +1.77.2-x86_64-pc-windows-gnu build --release --target x86_64-pc-windows-gnu`
  (старая из README с `+1.77.2` без суффикса брала MSVC-тулчейн и падала). PE: SubsystemVersion 6.0,
  импорты только из Win7-набора. Требуется KB2999226 (UCRT) — как и раньше.
- **CLI**: добавлена команда `pdfcat index [лимит]` (README её обещал); `help` печатает версию.
- README: устаревшие «ограничения» (xref/object streams, JPEG) актуализированы; таблица замеров обновлена.
- 27 тестов (было 24). Таблица паритета: `docs/parity-v0.6.0.md`.

Честно не сделано: `/Differences`, LZW/RunLength, шифрованные PDF, E3 (наблюдение за изменениями),
E5 (сниппеты, горизонтальный скролл графа), E6 (сжатие индекса), OCR (по решению владельца).

## EN

**pdfcat 0.6.0 — speed, UI, Windows 7.**

- **Faster startup and repaints.** Directory tree O(N log N) instead of O(N²) (20 000 dirs / 60 000
  files: 168–195 ms vs 398–436 ms; cold 368 vs 800 ms). The graph is built once into a cache.
  The BM25 index stays in memory (was loaded from disk on every Enter). The PDF page is rasterised
  once into a DIB cache and blitted on repaints; startup with a 40-page preview: 232–267 ms vs
  561–881 ms. Fonts are cached; debug env flags are read once.
- **UI.** Esc no longer quits the app (clears focus/query); Ctrl+F focuses search; ←/→/Home/End/Delete
  work; click positions the caret; the wheel scrolls only its own list with clamping; hand cursor over
  clickable items; results click offset fixed; Enter no longer runs the search twice.
- **Win7.** GUI subsystem (no console flash; CLI commands attach to the parent console). Folder
  dialog initialises COM (needed on Win7). Correct build command:
  `cargo +1.77.2-x86_64-pc-windows-gnu build --release --target x86_64-pc-windows-gnu`.
  PE: SubsystemVersion 6.0, Win7-only imports. KB2999226 (UCRT) still required.
- **CLI**: new `pdfcat index [limit]` command; `help` prints the version.
- README limitations updated (xref/object streams and JPEG are long done); benchmark table refreshed.
- 27 tests (was 24). Parity table: `docs/parity-v0.6.0.md`.

Not done (honestly): /Differences, LZW/RunLength, encrypted PDFs, E3 change watching, E5 snippets and
horizontal graph scroll, E6 index compression, OCR (by owner's decision).
