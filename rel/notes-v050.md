## RU

- **PDF 1.5+ теперь читается**: xref-потоки (/Type /XRef, /W, /Index, PNG-предиктор 12) и object streams (/Type /ObjStm). Раньше 6 из 9 реальных PDF падали с "xref streams (PDF 1.5+)" — теперь парсятся; 2 битых файла (без /Catalog) честно уходят в плитку «Ошибки».
- Терпимая распаковка: /Length некоторых файлов включает завершающий CR/LF перед endstream.
- **Скан больше не индексирует сам**: «Сканировать…» строит только каталог (быстро на больших папках), текст индексируется кнопкой «Индексировать» (8 потоков, прогресс в статусной строке).
- 23 теста, включая распаковку реального object stream.

## EN

- **PDF 1.5+ support**: xref streams (/Type /XRef, /W, /Index, PNG predictor 12) and object streams (/Type /ObjStm). Previously 6 of 9 real PDFs failed with "xref streams"; now they parse (2 broken files go to the error tile).
- Tolerant inflate: /Length sometimes counts the trailing CR/LF before endstream.
- **Scanning no longer auto-indexes**: Scan builds the catalog only; "Index" button indexes text (8 threads, live progress).
- 23 tests, including a real object-stream inflate test.
