"""Smoke-test the frozen Windows sidecar through its public JSONL protocol."""

from __future__ import annotations

import json
import os
import subprocess
import tempfile
from pathlib import Path

import pymupdf
from docx import Document


def main() -> int:
    repository = Path(__file__).resolve().parents[2]
    candidates = [
        Path(value)
        for value in [os.environ.get("TOOLBOX_CONVERTER")]
        if value
    ] + [
        repository
        / "binaries"
        / "toolbox-converter-x86_64-pc-windows-msvc.exe",
        repository / "converter" / "dist" / "toolbox-converter.exe",
    ]
    executable = next((path for path in candidates if path.is_file()), None)
    if executable is None:
        raise RuntimeError(f"Packaged sidecar not found; checked: {candidates}")

    with tempfile.TemporaryDirectory(prefix="toolbox-packaged-smoke-") as directory:
        root = Path(directory)
        source = root / "中文路径_输入.pdf"
        output = root / "中文路径_输出.docx"
        pdf = pymupdf.open()
        page = pdf.new_page()
        page.insert_text(
            (72, 72),
            "Frozen Toolbox sidecar protocol smoke test with selectable text.",
        )
        pdf.save(source)
        pdf.close()

        request = {
            "protocolVersion": 1,
            "jobId": "packaged-smoke",
            "operation": "pdf-to-word",
            "inputPath": str(source),
            "outputPath": str(output),
            "overwrite": False,
            "ocrMode": "auto",
            "ocrLanguages": ["eng"],
        }
        result = subprocess.run(
            [str(executable)],
            input=json.dumps(request) + "\n",
            text=True,
            encoding="utf-8",
            errors="replace",
            capture_output=True,
            timeout=120,
            check=False,
        )
        if result.returncode != 0:
            raise RuntimeError(f"Sidecar exited {result.returncode}: {result.stderr}")
        events = [
            json.loads(line)
            for line in result.stdout.splitlines()
            if line.strip().startswith("{")
        ]
        if not events or events[-1].get("type") != "completed":
            raise RuntimeError(f"Missing completed event: {result.stdout}\n{result.stderr}")
        text = "\n".join(paragraph.text for paragraph in Document(output).paragraphs)
        if "Frozen Toolbox sidecar protocol smoke test" not in text:
            raise RuntimeError("Frozen sidecar output did not contain the source text")

        markdown_output = root / "中文路径_输出.md"
        markdown_request = {
            "protocolVersion": 1,
            "jobId": "packaged-smoke-markdown",
            "operation": "pdf-to-markdown",
            "inputPath": str(source),
            "outputPath": str(markdown_output),
            "overwrite": False,
            "ocrMode": "auto",
            "ocrLanguages": ["eng"],
            "embedImages": False,
        }
        markdown_result = subprocess.run(
            [str(executable)],
            input=json.dumps(markdown_request) + "\n",
            text=True,
            encoding="utf-8",
            errors="replace",
            capture_output=True,
            timeout=120,
            check=False,
        )
        if markdown_result.returncode != 0:
            raise RuntimeError(
                f"Markdown sidecar exited {markdown_result.returncode}: {markdown_result.stderr}"
            )
        markdown_events = [
            json.loads(line)
            for line in markdown_result.stdout.splitlines()
            if line.strip().startswith("{")
        ]
        if not markdown_events or markdown_events[-1].get("type") != "completed":
            raise RuntimeError(
                f"Missing markdown completed event: {markdown_result.stdout}\n{markdown_result.stderr}"
            )
        markdown_text = markdown_output.read_text(encoding="utf-8")
        if "Frozen Toolbox sidecar protocol smoke test" not in markdown_text:
            raise RuntimeError("Frozen sidecar markdown output did not contain the source text")

        image_source = root / "image-ocr-input.png"
        image_output = root / "image-ocr-output.txt"
        image_pdf = pymupdf.open()
        image_page = image_pdf.new_page(width=600, height=180)
        image_page.insert_text((45, 100), "IMAGE OCR TOOLBOX 2026", fontsize=32)
        image_page.get_pixmap(matrix=pymupdf.Matrix(2, 2), alpha=False).save(image_source)
        image_pdf.close()
        image_request = {
            "protocolVersion": 1,
            "jobId": "packaged-smoke-image-ocr",
            "operation": "image-to-text",
            "inputPath": str(image_source),
            "outputPath": str(image_output),
            "overwrite": False,
            "ocrMode": "always",
            "ocrLanguages": ["eng"],
        }
        image_result = subprocess.run(
            [str(executable)],
            input=json.dumps(image_request) + "\n",
            text=True,
            encoding="utf-8",
            errors="replace",
            capture_output=True,
            timeout=120,
            check=False,
        )
        image_events = [
            json.loads(line)
            for line in image_result.stdout.splitlines()
            if line.strip().startswith("{")
        ]
        if image_result.returncode != 0 or not image_events or image_events[-1].get("type") != "completed":
            raise RuntimeError(
                f"Image OCR failed: {image_result.stdout}\n{image_result.stderr}"
            )
        image_text = image_output.read_text(encoding="utf-8")
        if "IMAGE OCR TOOLBOX" not in image_text:
            raise RuntimeError(f"Image OCR output was unexpected: {image_text!r}")

    print("Frozen sidecar JSONL smoke test passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
