from __future__ import annotations

import json
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Literal


class ProtocolError(ValueError):
    """The sidecar request is malformed."""


@dataclass(frozen=True)
class ConversionRequest:
    protocol_version: int
    job_id: str
    operation: Literal["pdf-to-word", "pdf-to-markdown", "image-to-text"]
    input_path: Path
    output_path: Path
    overwrite: bool
    ocr_mode: Literal["auto", "always", "never"]
    ocr_languages: tuple[str, ...]
    password: str | None = None
    embed_images: bool = False

    @classmethod
    def from_dict(cls, value: dict[str, Any]) -> "ConversionRequest":
        required = ("protocolVersion", "jobId", "operation", "inputPath", "outputPath")
        missing = [key for key in required if not value.get(key)]
        if missing:
            raise ProtocolError(f"Missing required fields: {', '.join(missing)}")
        if value["protocolVersion"] != 1:
            raise ProtocolError("Unsupported protocol version")
        operation = value["operation"]
        if operation not in {"pdf-to-word", "pdf-to-markdown", "image-to-text"}:
            raise ProtocolError("Unsupported operation")

        ocr_mode = value.get("ocrMode", "auto")
        if ocr_mode not in {"auto", "always", "never"}:
            raise ProtocolError("ocrMode must be auto, always, or never")

        languages = tuple(value.get("ocrLanguages") or ("chi_sim", "eng"))
        supported = {"chi_sim", "eng"}
        if not languages or any(language not in supported for language in languages):
            raise ProtocolError("Unsupported or empty OCR language selection")

        return cls(
            protocol_version=1,
            job_id=str(value["jobId"]),
            operation=operation,
            input_path=Path(value["inputPath"]).expanduser(),
            output_path=Path(value["outputPath"]).expanduser(),
            overwrite=bool(value.get("overwrite", False)),
            ocr_mode=ocr_mode,
            ocr_languages=languages,
            password=value.get("password") or None,
            embed_images=bool(value.get("embedImages", False)),
        )


def emit(event_type: str, job_id: str, **payload: Any) -> None:
    message = {"type": event_type, "jobId": job_id, **payload}
    # Keep the transport ASCII-only. Unicode values are represented as JSON
    # escapes and decoded by serde on the Rust side, so the protocol remains
    # safe even when a frozen Windows process inherits a legacy code page.
    sys.stdout.write(json.dumps(message, ensure_ascii=True) + "\n")
    sys.stdout.flush()


def emit_progress(
    request: ConversionRequest,
    stage: str,
    progress: float,
    *,
    current: int | None = None,
    total: int | None = None,
) -> None:
    payload: dict[str, Any] = {
        "stage": stage,
        "progress": max(0.0, min(100.0, progress)),
    }
    if current is not None:
        payload["current"] = current
    if total is not None:
        payload["total"] = total
    emit("progress", request.job_id, **payload)


def parse_line(line: str) -> ConversionRequest:
    try:
        value = json.loads(line)
    except json.JSONDecodeError as error:
        raise ProtocolError(f"Invalid JSON: {error.msg}") from error
    if not isinstance(value, dict):
        raise ProtocolError("Request must be a JSON object")
    return ConversionRequest.from_dict(value)
