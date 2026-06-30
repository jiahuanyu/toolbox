# PDF → DOCX golden corpus

The public repository does not commit third-party documents. Add licensed test
fixtures under this directory and record them in `manifest.json`.

Required categories:

- selectable English and Simplified Chinese text;
- two-column text, images, and bordered tables;
- 300 DPI English and Simplified Chinese scans;
- mixed selectable/scanned pages;
- encrypted, corrupted, empty, and 200-page PDFs.

Each release candidate is compared with the expected normalized text and opened
in both Microsoft Word and LibreOffice without a repair prompt. Clear 300 DPI
scans must reach at least 90% character accuracy; selectable PDFs must reach at
least 99% normalized text recovery.
