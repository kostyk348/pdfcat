## RU

**pdfcat 0.7.0 — парсер, интерфейс, Win7.**

- **Парсер PDF**: `/Differences`-кодировки простых шрифтов (глифовые имена Latin-1, `uniXXXX`/`uXXXX`,
  лигатуры), фильтры **LZWDecode** и **RunLengthDecode** — в потоках страниц, xref/object streams и
  цепочках фильтров. «Честные ограничения» сократились: остались шифрованные PDF, шейдинги,
  clip-пути и встроенные шрифты (замена системными).
- **Интерфейс**: клик по узлу **графа** показывает его файлы (раньше клик работал только в дереве);
  тонкие индикаторы прокрутки у списков; **Ctrl+колесо** над страницей — масштаб (процент в
  заголовке), двойной клик по странице — сброс к «по ширине»; DPI-awareness окна (на
  масштабированных дисплеях текст больше не мылится).
- **Скорость**: загрузка каталога без лишней копии арены (читается прямо в свой буфер).
- **Win7**: как в v0.6.0 — GUI-подсистема, PE SubsystemVersion 6.0, импорты Win7-набора; сборка
  `cargo +1.77.2-x86_64-pc-windows-gnu build --release --target x86_64-pc-windows-gnu`.
- 32 теста (было 27). Таблица паритета: `docs/parity-v0.7.0.md`.

Честно не сделано: E3 (наблюдение за изменениями), E5-сниппеты и горизонтальный скролл графа,
E6 (сжатие индекса), OCR (по решению владельца).

## EN

**pdfcat 0.7.0 — parser, UI, Windows 7.**

- **PDF parser**: `/Differences` encodings for simple fonts (Latin-1 glyph names, `uniXXXX`/`uXXXX`,
  ligatures), **LZWDecode** and **RunLengthDecode** filters — in page content, xref/object streams
  and filter chains. Honest limits shrank: encrypted PDFs, shadings, clip paths and embedded fonts
  (system substitution) remain skipped.
- **UI**: clicking a **graph** node lists that folder's files (previously clicks worked only in the
  tree); thin list scrollbars; **Ctrl+wheel** over the page zooms (percent shown in the header),
  double-click resets to fit-width; DPI awareness (crisp text on scaled displays).
- **Speed**: catalog load without the extra arena copy.
- **Win7**: same as v0.6.0 — GUI subsystem, PE SubsystemVersion 6.0, Win7-only imports; build with
  `cargo +1.77.2-x86_64-pc-windows-gnu build --release --target x86_64-pc-windows-gnu`.
- 32 tests (was 27). Parity table: `docs/parity-v0.7.0.md`.

Not done (honestly): E3 change watching, E5 snippets and horizontal graph scroll, E6 index
compression, OCR (owner's decision).
