from __future__ import annotations

import sys

from .converter import ConversionFailure, convert
from .protocol import ProtocolError, emit, parse_line


def configure_stdio() -> None:
    """Make the Rust ↔ Python JSONL boundary independent of Windows ACP."""
    for stream in (sys.stdin, sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if reconfigure is not None:
            reconfigure(encoding="utf-8", errors="strict")


def main() -> int:
    configure_stdio()
    for raw_line in sys.stdin:
        line = raw_line.strip()
        if not line:
            continue
        request = None
        try:
            request = parse_line(line)
            result = convert(request)
            emit("completed", request.job_id, **result)
        except ProtocolError as error:
            emit("failed", request.job_id if request else "unknown", error={
                "code": "INVALID_REQUEST",
                "message": str(error),
            })
        except ConversionFailure as error:
            emit("failed", request.job_id if request else "unknown", error={
                "code": error.code,
                "message": error.message,
            })
        except Exception as error:
            print(f"Unexpected sidecar error: {error}", file=sys.stderr, flush=True)
            emit("failed", request.job_id if request else "unknown", error={
                "code": "INTERNAL_ERROR",
                "message": "转换器发生内部错误。",
            })
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
