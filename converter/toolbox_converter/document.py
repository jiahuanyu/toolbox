from __future__ import annotations

import re
from pathlib import Path
from typing import Iterable

from docx import Document
from docx.enum.section import WD_SECTION
from docx.shared import Pt
from docxcompose.composer import Composer


_CJK = re.compile(r"[\u3400-\u9fff]")


def merge_ocr_lines(lines: Iterable[str]) -> str:
    """Turn OCR lines into an editable paragraph without spacing Chinese glyphs."""
    cleaned = [line.strip() for line in lines if line.strip()]
    if not cleaned:
        return ""
    result = cleaned[0]
    for line in cleaned[1:]:
        if result.endswith("-") and not _CJK.search(result[-2:]):
            result = result[:-1] + line
        elif _CJK.search(result[-1:]) or _CJK.search(line[:1]):
            result += line
        else:
            result += " " + line
    return result


def write_ocr_document(pages: list[tuple[float, float, list[str]]], output_path: Path) -> None:
    document = Document()

    for page_index, (width, height, blocks) in enumerate(pages):
        if page_index > 0:
            section = document.add_section(WD_SECTION.NEW_PAGE)
        else:
            section = document.sections[0]
        section.page_width = Pt(width)
        section.page_height = Pt(height)
        section.top_margin = Pt(36)
        section.bottom_margin = Pt(36)
        section.left_margin = Pt(40)
        section.right_margin = Pt(40)

        for text in blocks:
            paragraph = document.add_paragraph()
            paragraph.paragraph_format.space_after = Pt(6)
            paragraph.add_run(text)

    document.save(output_path)


def merge_documents(parts: list[Path], output_path: Path) -> None:
    if not parts:
        raise ValueError("No document parts were produced")
    if len(parts) == 1:
        output_path.write_bytes(parts[0].read_bytes())
        return

    master = Document(parts[0])
    composer = Composer(master)
    for part in parts[1:]:
        composer.append(Document(part))
    composer.save(output_path)
