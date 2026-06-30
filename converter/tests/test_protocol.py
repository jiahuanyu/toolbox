import json
import unittest
from pathlib import Path

from toolbox_converter.protocol import ConversionRequest, ProtocolError, parse_line


class ProtocolTests(unittest.TestCase):
    def test_parses_complete_request(self):
        request = parse_line(json.dumps({
            "protocolVersion": 1,
            "jobId": "job-1",
            "operation": "pdf-to-word",
            "inputPath": "input.pdf",
            "outputPath": "output.docx",
            "overwrite": True,
            "ocrMode": "auto",
            "ocrLanguages": ["chi_sim", "eng"],
        }))
        self.assertIsInstance(request, ConversionRequest)
        self.assertEqual(request.input_path, Path("input.pdf"))
        self.assertEqual(request.ocr_languages, ("chi_sim", "eng"))

    def test_rejects_unknown_language(self):
        with self.assertRaises(ProtocolError):
            parse_line(json.dumps({
                "protocolVersion": 1,
                "jobId": "job-1",
                "operation": "pdf-to-word",
                "inputPath": "input.pdf",
                "outputPath": "output.docx",
                "ocrLanguages": ["unknown"],
            }))

    def test_parses_markdown_options(self):
        request = parse_line(json.dumps({
            "protocolVersion": 1,
            "jobId": "markdown-job",
            "operation": "pdf-to-markdown",
            "inputPath": "input.pdf",
            "outputPath": "output.md",
            "ocrLanguages": ["eng"],
            "embedImages": True,
        }))
        self.assertEqual(request.operation, "pdf-to-markdown")
        self.assertTrue(request.embed_images)

    def test_rejects_unknown_operation(self):
        with self.assertRaises(ProtocolError):
            parse_line(json.dumps({
                "protocolVersion": 1,
                "jobId": "job-1",
                "operation": "pdf-to-html",
                "inputPath": "input.pdf",
                "outputPath": "output.html",
            }))

    def test_rejects_unknown_protocol(self):
        with self.assertRaises(ProtocolError):
            parse_line(json.dumps({
                "protocolVersion": 2,
                "jobId": "job-1",
                "operation": "pdf-to-word",
                "inputPath": "input.pdf",
                "outputPath": "output.docx",
            }))


if __name__ == "__main__":
    unittest.main()
