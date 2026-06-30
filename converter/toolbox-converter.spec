# -*- mode: python ; coding: utf-8 -*-
from pathlib import Path

from PyInstaller.utils.hooks import collect_submodules

root = Path(SPECPATH)
tessdata = root / "resources" / "tessdata"
layout_resources = root / ".venv" / "Lib" / "site-packages" / "pymupdf" / "layout" / "resources"
datas = []
if tessdata.exists():
    datas.append((str(tessdata), "resources/tessdata"))
if layout_resources.exists():
    datas.append((str(layout_resources), "pymupdf/layout/resources"))

a = Analysis(
    ["sidecar_entry.py"],
    pathex=[str(root)],
    binaries=[],
    datas=datas,
    hiddenimports=[
        "pdf2docx",
        "docxcompose",
        "pymupdf",
        "pymupdf4llm",
        *collect_submodules("pymupdf.layout"),
    ],
)
pyz = PYZ(a.pure)
exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.datas,
    [],
    name="toolbox-converter",
    console=True,
    strip=False,
    upx=False,
)
