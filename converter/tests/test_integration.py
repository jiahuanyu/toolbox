import os
import tempfile
import unittest
from pathlib import Path

ENGINE_TESTS = os.environ.get("RUN_ENGINE_TESTS") == "1"


@unittest.skipUnless(ENGINE_TESTS, "set RUN_ENGINE_TESTS=1 to run the engine smoke test")
class EngineIntegrationTests(unittest.TestCase):
    def test_digital_pdf_to_markdown(self):
        import pymupdf

        from toolbox_converter.converter import convert
        from toolbox_converter.protocol import ConversionRequest

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            pdf_path = root / "markdown.pdf"
            output_path = root / "markdown.md"
            pdf = pymupdf.open()
            page = pdf.new_page()
            page.insert_text((72, 72), "Toolbox Markdown conversion smoke test.")
            pdf.save(pdf_path)
            pdf.close()

            result = convert(ConversionRequest(
                protocol_version=1,
                job_id="markdown-integration",
                operation="pdf-to-markdown",
                input_path=pdf_path,
                output_path=output_path,
                overwrite=False,
                ocr_mode="never",
                ocr_languages=("eng",),
                embed_images=False,
            ))

            self.assertEqual(result["pages"], 1)
            self.assertIn(
                "Toolbox Markdown conversion",
                output_path.read_text(encoding="utf-8"),
            )

    def test_digital_pdf_to_docx(self):
        import pymupdf
        from docx import Document

        from toolbox_converter.converter import convert
        from toolbox_converter.protocol import ConversionRequest

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            pdf_path = root / "digital.pdf"
            output_path = root / "digital.docx"
            pdf = pymupdf.open()
            page = pdf.new_page()
            page.insert_text(
                (72, 72),
                "Toolbox digital PDF conversion smoke test with selectable text.",
            )
            pdf.save(pdf_path)
            pdf.close()

            result = convert(ConversionRequest(
                protocol_version=1,
                job_id="integration",
                operation="pdf-to-word",
                input_path=pdf_path,
                output_path=output_path,
                overwrite=False,
                ocr_mode="auto",
                ocr_languages=("eng",),
            ))

            self.assertEqual(result["pages"], 1)
            self.assertTrue(output_path.is_file())
            text = "\n".join(p.text for p in Document(output_path).paragraphs)
            self.assertIn("Toolbox digital PDF conversion", text)

    def test_scanned_pdf_to_editable_docx(self):
        import pymupdf
        from docx import Document

        from toolbox_converter.converter import convert
        from toolbox_converter.protocol import ConversionRequest

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            pdf_path = root / "scan.pdf"
            output_path = root / "scan.docx"

            source = pymupdf.open()
            page = source.new_page(width=595, height=842)
            page.insert_text(
                (72, 150),
                "Toolbox OCR scan test",
                fontsize=24,
            )
            pixmap = page.get_pixmap(dpi=300, alpha=False)
            image = pixmap.tobytes("png")
            source.close()

            scan = pymupdf.open()
            scan_page = scan.new_page(width=595, height=842)
            scan_page.insert_image(scan_page.rect, stream=image)
            scan.save(pdf_path)
            scan.close()

            result = convert(ConversionRequest(
                protocol_version=1,
                job_id="ocr-integration",
                operation="pdf-to-word",
                input_path=pdf_path,
                output_path=output_path,
                overwrite=False,
                ocr_mode="always",
                ocr_languages=("eng",),
            ))

            self.assertEqual(result["ocrPages"], 1)
            text = "\n".join(p.text for p in Document(output_path).paragraphs)
            self.assertIn("Toolbox OCR scan test", text)

    def test_mixed_pdf_preserves_page_order(self):
        import pymupdf
        from docx import Document

        from toolbox_converter.converter import convert
        from toolbox_converter.protocol import ConversionRequest

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            pdf_path = root / "mixed.pdf"
            output_path = root / "mixed.docx"

            source = pymupdf.open()
            digital = source.new_page(width=595, height=842)
            digital.insert_text(
                (72, 120),
                "First digital page with enough selectable text for classification.",
                fontsize=16,
            )

            image_source = pymupdf.open()
            image_page = image_source.new_page(width=595, height=842)
            image_page.insert_text((72, 160), "Second scanned page", fontsize=24)
            image = image_page.get_pixmap(dpi=300, alpha=False).tobytes("png")
            image_source.close()

            scanned = source.new_page(width=595, height=842)
            scanned.insert_image(scanned.rect, stream=image)
            source.save(pdf_path)
            source.close()

            result = convert(ConversionRequest(
                protocol_version=1,
                job_id="mixed-integration",
                operation="pdf-to-word",
                input_path=pdf_path,
                output_path=output_path,
                overwrite=False,
                ocr_mode="auto",
                ocr_languages=("eng",),
            ))

            self.assertEqual(result["pages"], 2)
            self.assertEqual(result["ocrPages"], 1)
            text = "\n".join(p.text for p in Document(output_path).paragraphs)
            self.assertLess(text.index("First digital page"), text.index("Second scanned page"))


if __name__ == "__main__":
    unittest.main()
