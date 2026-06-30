from __future__ import annotations

import os
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from .document import merge_documents, merge_ocr_lines, write_ocr_document
from .protocol import ConversionRequest, emit_progress


class ConversionFailure(RuntimeError):
    def __init__(self, code: str, message: str):
        super().__init__(message)
        self.code = code
        self.message = message


@dataclass(frozen=True)
class PageRun:
    kind: Literal["digital", "ocr"]
    start: int
    end: int


def is_probably_digital(text: str, *, minimum_characters: int = 20) -> bool:
    normalized = "".join(text.split())
    if len(normalized) < minimum_characters:
        return False
    replacement_ratio = normalized.count("\ufffd") / max(1, len(normalized))
    return replacement_ratio < 0.2


def group_page_runs(kinds: list[Literal["digital", "ocr"]]) -> list[PageRun]:
    if not kinds:
        return []
    runs: list[PageRun] = []
    start = 0
    current = kinds[0]
    for index, kind in enumerate(kinds[1:], start=1):
        if kind != current:
            runs.append(PageRun(current, start, index))
            start = index
            current = kind
    runs.append(PageRun(current, start, len(kinds)))
    return runs


def _load_dependencies():
    try:
        import pymupdf
        from pdf2docx import Converter
    except ImportError as error:
        raise ConversionFailure(
            "ENGINE_NOT_INSTALLED",
            "转换引擎未安装完整，请重新安装应用。",
        ) from error
    return pymupdf, Converter


def _tessdata_path() -> str | None:
    candidates = []
    if os.environ.get("TESSDATA_PREFIX"):
        candidates.append(Path(os.environ["TESSDATA_PREFIX"]))
    bundle_root = Path(getattr(sys, "_MEIPASS", Path(__file__).resolve().parent))
    candidates.extend(
        [
            bundle_root / "resources" / "tessdata",
            bundle_root / "tessdata",
            Path(__file__).resolve().parents[1] / "resources" / "tessdata",
        ]
    )
    for candidate in candidates:
        if (candidate / "eng.traineddata").exists():
            return str(candidate)
    return None


def _open_pdf(request: ConversionRequest):
    pymupdf, _ = _load_dependencies()
    if not request.input_path.is_file():
        raise ConversionFailure("INPUT_NOT_FOUND", "找不到输入 PDF 文件。")
    try:
        with request.input_path.open("rb") as stream:
            if stream.read(5) != b"%PDF-":
                raise ConversionFailure("INVALID_PDF", "所选文件不是有效的 PDF。")
        document = pymupdf.open(request.input_path)
    except ConversionFailure:
        raise
    except Exception as error:
        raise ConversionFailure("INVALID_PDF", "PDF 已损坏或无法读取。") from error

    if document.needs_pass:
        if not request.password:
            document.close()
            raise ConversionFailure("PDF_PASSWORD_REQUIRED", "该 PDF 需要密码。")
        if not document.authenticate(request.password):
            document.close()
            raise ConversionFailure("PDF_PASSWORD_INCORRECT", "PDF 密码不正确。")
    if document.page_count == 0:
        document.close()
        raise ConversionFailure("EMPTY_PDF", "PDF 不包含任何页面。")
    return document


def _analyze(request: ConversionRequest, document) -> list[Literal["digital", "ocr"]]:
    kinds: list[Literal["digital", "ocr"]] = []
    total = document.page_count
    for index, page in enumerate(document):
        if request.ocr_mode == "always":
            kind: Literal["digital", "ocr"] = "ocr"
        elif request.ocr_mode == "never":
            kind = "digital"
        else:
            kind = "digital" if is_probably_digital(page.get_text("text")) else "ocr"
        kinds.append(kind)
        emit_progress(
            request,
            "analyzing",
            5 + ((index + 1) / total) * 15,
            current=index + 1,
            total=total,
        )
    return kinds


def _convert_digital_part(
    request: ConversionRequest,
    run: PageRun,
    output_path: Path,
    converter_type,
) -> None:
    converter = converter_type(str(request.input_path), password=request.password)
    try:
        converter.convert(str(output_path), start=run.start, end=run.end)
    finally:
        converter.close()


def _convert_ocr_part(
    request: ConversionRequest,
    document,
    run: PageRun,
    output_path: Path,
    page_offset: int,
    total_pages: int,
) -> None:
    language = "+".join(request.ocr_languages)
    tessdata = _tessdata_path()
    pages: list[tuple[float, float, list[str]]] = []

    for page_number in range(run.start, run.end):
        page = document[page_number]
        kwargs = {
            "language": language,
            "dpi": 300,
            "full": True,
        }
        if tessdata:
            kwargs["tessdata"] = tessdata
        try:
            text_page = page.get_textpage_ocr(**kwargs)
        except Exception as error:
            raise ConversionFailure(
                "OCR_UNAVAILABLE",
                "本地 OCR 无法启动，请确认语言模型已随应用安装。",
            ) from error

        raw_blocks = page.get_text("blocks", textpage=text_page, sort=True)
        blocks: list[str] = []
        for block in raw_blocks:
            if len(block) < 7 or block[6] != 0:
                continue
            paragraph = merge_ocr_lines(str(block[4]).splitlines())
            if paragraph:
                blocks.append(paragraph)
        pages.append((page.rect.width, page.rect.height, blocks))
        done = page_offset + (page_number - run.start) + 1
        emit_progress(
            request,
            "ocr",
            20 + (done / total_pages) * 65,
            current=done,
            total=total_pages,
        )

    write_ocr_document(pages, output_path)


def _partial_path(request: ConversionRequest) -> Path:
    extension = request.output_path.suffix.lstrip(".") or "partial"
    return request.output_path.with_name(
        f".{request.output_path.name}.{request.job_id}.partial.{extension}"
    )


def _prepare_output(request: ConversionRequest) -> Path:
    request.output_path.parent.mkdir(parents=True, exist_ok=True)
    if request.output_path.exists() and not request.overwrite:
        raise ConversionFailure("OUTPUT_EXISTS", "输出文件已存在。")
    partial_path = _partial_path(request)
    partial_path.unlink(missing_ok=True)
    return partial_path


def _convert_to_word(request: ConversionRequest) -> dict[str, int | str]:
    partial_path = _prepare_output(request)
    document = _open_pdf(request)

    try:
        emit_progress(request, "analyzing", 3)
        kinds = _analyze(request, document)
        runs = group_page_runs(kinds)
        _, converter_type = _load_dependencies()

        with tempfile.TemporaryDirectory(prefix=f"toolbox-{request.job_id}-") as temp_dir:
            temp_root = Path(temp_dir)
            parts: list[Path] = []
            processed = 0
            for index, run in enumerate(runs):
                part = temp_root / f"part-{index:04d}.docx"
                if run.kind == "digital":
                    emit_progress(
                        request,
                        "converting",
                        20 + (processed / document.page_count) * 65,
                        current=processed,
                        total=document.page_count,
                    )
                    _convert_digital_part(request, run, part, converter_type)
                    processed += run.end - run.start
                else:
                    _convert_ocr_part(
                        request,
                        document,
                        run,
                        part,
                        processed,
                        document.page_count,
                    )
                    processed += run.end - run.start
                parts.append(part)

            emit_progress(request, "writing", 90)
            merge_documents(parts, partial_path)
            os.replace(partial_path, request.output_path)
            emit_progress(request, "writing", 100)
            return {
                "outputPath": str(request.output_path),
                "pages": document.page_count,
                "ocrPages": kinds.count("ocr"),
            }
    except ConversionFailure:
        partial_path.unlink(missing_ok=True)
        raise
    except PermissionError as error:
        partial_path.unlink(missing_ok=True)
        raise ConversionFailure("OUTPUT_NOT_WRITABLE", "无法写入输出目录。") from error
    except Exception as error:
        partial_path.unlink(missing_ok=True)
        raise ConversionFailure("CONVERSION_FAILED", f"转换失败：{error}") from error
    finally:
        document.close()


def _convert_to_markdown(request: ConversionRequest) -> dict[str, int | str]:
    partial_path = _prepare_output(request)
    document = _open_pdf(request)

    try:
        try:
            import pymupdf4llm
        except ImportError as error:
            raise ConversionFailure(
                "ENGINE_NOT_INSTALLED",
                "Markdown 转换引擎未安装完整，请重新安装应用。",
            ) from error

        tessdata = _tessdata_path()
        if tessdata:
            os.environ["TESSDATA_PREFIX"] = tessdata

        emit_progress(request, "analyzing", 10, current=0, total=document.page_count)
        emit_progress(
            request,
            "ocr" if request.ocr_mode == "always" else "converting",
            25,
            current=0,
            total=document.page_count,
        )
        markdown = pymupdf4llm.to_markdown(
            document,
            embed_images=request.embed_images,
            use_ocr=request.ocr_mode != "never",
            force_ocr=request.ocr_mode == "always",
            ocr_dpi=300,
            ocr_language="+".join(request.ocr_languages),
            page_separators=True,
            show_progress=False,
        )
        emit_progress(
            request,
            "ocr" if request.ocr_mode == "always" else "converting",
            85,
            current=document.page_count,
            total=document.page_count,
        )
        emit_progress(request, "writing", 92)
        partial_path.write_text(markdown, encoding="utf-8", newline="\n")
        os.replace(partial_path, request.output_path)
        emit_progress(request, "writing", 100)
        return {
            "outputPath": str(request.output_path),
            "pages": document.page_count,
            "ocrPages": document.page_count if request.ocr_mode == "always" else 0,
        }
    except ConversionFailure:
        partial_path.unlink(missing_ok=True)
        raise
    except PermissionError as error:
        partial_path.unlink(missing_ok=True)
        raise ConversionFailure("OUTPUT_NOT_WRITABLE", "无法写入输出目录。") from error
    except Exception as error:
        partial_path.unlink(missing_ok=True)
        raise ConversionFailure("CONVERSION_FAILED", f"转换失败：{error}") from error
    finally:
        document.close()


def _convert_image_to_text(request: ConversionRequest) -> dict[str, int | str]:
    partial_path = _prepare_output(request)
    if not request.input_path.is_file():
        raise ConversionFailure("INPUT_NOT_FOUND", "找不到输入图片。")
    supported = {".png", ".jpg", ".jpeg", ".webp", ".bmp", ".tif", ".tiff"}
    if request.input_path.suffix.lower() not in supported:
        raise ConversionFailure("INVALID_IMAGE", "所选文件不是支持的图片格式。")

    image_document = None
    pdf_document = None
    try:
        pymupdf, _ = _load_dependencies()
        emit_progress(request, "analyzing", 10)
        image_document = pymupdf.open(request.input_path)
        pdf_bytes = image_document.convert_to_pdf()
        pdf_document = pymupdf.open("pdf", pdf_bytes)
        page = pdf_document[0]
        kwargs = {
            "language": "+".join(request.ocr_languages),
            "dpi": 300,
            "full": True,
        }
        tessdata = _tessdata_path()
        if tessdata:
            kwargs["tessdata"] = tessdata
        emit_progress(request, "ocr", 30, current=0, total=1)
        text_page = page.get_textpage_ocr(**kwargs)
        text = page.get_text("text", textpage=text_page, sort=True).strip()
        emit_progress(request, "writing", 90, current=1, total=1)
        partial_path.write_text(text + ("\n" if text else ""), encoding="utf-8", newline="\n")
        os.replace(partial_path, request.output_path)
        emit_progress(request, "writing", 100, current=1, total=1)
        return {"outputPath": str(request.output_path), "pages": 1, "ocrPages": 1}
    except ConversionFailure:
        partial_path.unlink(missing_ok=True)
        raise
    except PermissionError as error:
        partial_path.unlink(missing_ok=True)
        raise ConversionFailure("OUTPUT_NOT_WRITABLE", "无法写入输出目录。") from error
    except Exception as error:
        partial_path.unlink(missing_ok=True)
        raise ConversionFailure("OCR_UNAVAILABLE", f"图片文字识别失败：{error}") from error
    finally:
        if pdf_document is not None:
            pdf_document.close()
        if image_document is not None:
            image_document.close()


def convert(request: ConversionRequest) -> dict[str, int | str]:
    if request.operation == "image-to-text":
        return _convert_image_to_text(request)
    if request.operation == "pdf-to-markdown":
        return _convert_to_markdown(request)
    return _convert_to_word(request)
