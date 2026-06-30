import unittest

from toolbox_converter.converter import PageRun, group_page_runs, is_probably_digital
from toolbox_converter.document import merge_ocr_lines


class ConverterHelperTests(unittest.TestCase):
    def test_digital_page_detection(self):
        self.assertTrue(is_probably_digital("A normal paragraph with enough selectable text."))
        self.assertTrue(is_probably_digital("这是一段包含足够可提取字符的中文测试文字，用来判断页面类型。"))
        self.assertFalse(is_probably_digital(" "))
        self.assertFalse(is_probably_digital("\ufffd" * 30))

    def test_groups_contiguous_page_types(self):
        self.assertEqual(
            group_page_runs(["digital", "digital", "ocr", "ocr", "digital"]),
            [
                PageRun("digital", 0, 2),
                PageRun("ocr", 2, 4),
                PageRun("digital", 4, 5),
            ],
        )

    def test_merges_chinese_without_artificial_spaces(self):
        self.assertEqual(merge_ocr_lines(["第一行", "第二行"]), "第一行第二行")
        self.assertEqual(merge_ocr_lines(["inter-", "national"]), "international")
        self.assertEqual(merge_ocr_lines(["hello", "world"]), "hello world")


if __name__ == "__main__":
    unittest.main()
