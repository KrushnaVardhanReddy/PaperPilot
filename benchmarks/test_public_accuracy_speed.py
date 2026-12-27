"""Unit tests for benchmarks/public_accuracy_speed.py."""

import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from benchmarks import public_accuracy_speed as bench


class TestTokenAndStructureScoring(unittest.TestCase):
    def test_exact_match_scores_one(self):
        gt = "# Title\n\nHello world.\n\n| A | B |\n|---|---|\n| 1 | 2 |\n"
        scores = bench.score_extraction(gt, gt)
        self.assertAlmostEqual(scores["token_precision"], 1.0)
        self.assertAlmostEqual(scores["token_recall"], 1.0)
        self.assertAlmostEqual(scores["token_f1"], 1.0)
        self.assertAlmostEqual(scores["heading_f1"], 1.0)
        self.assertAlmostEqual(scores["table_f1"], 1.0)

    def test_empty_prediction_scores_zero(self):
        gt = "# Title\n\nSome text here."
        scores = bench.score_extraction(gt, "")
        self.assertEqual(scores["token_precision"], 0.0)
        self.assertEqual(scores["token_recall"], 0.0)
        self.assertEqual(scores["token_f1"], 0.0)
        self.assertEqual(scores["heading_f1"], 0.0)

    def test_partial_overlap_precision_recall(self):
        gt = "alpha beta gamma"
        pred = "alpha beta delta epsilon"
        # overlap = {alpha, beta} (2), pred = 4, gt = 3
        scores = bench.score_extraction(gt, pred)
        self.assertAlmostEqual(scores["token_precision"], 2 / 4)
        self.assertAlmostEqual(scores["token_recall"], 2 / 3)
        expected_f1 = 2 * (0.5 * (2 / 3)) / (0.5 + (2 / 3))
        self.assertAlmostEqual(scores["token_f1"], expected_f1)

    def test_heading_and_table_extraction(self):
        md = "# Intro\n## Methods\n| Col1 | Col2 |\n|---|---|\n| v1 | v2 |\n"
        headings = bench.extract_headings(md)
        tables = bench.extract_table_cells(md)
        self.assertEqual(headings, ["intro", "methods"])
        self.assertEqual(tables, ["col1", "col2", "v1", "v2"])


class TestGroundTruthLoader(unittest.TestCase):
    def test_load_fixtures_from_directory(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "doc1.pdf").write_bytes(b"%PDF-1.4 fake")
            (root / "doc1.md").write_text("# Doc 1\nBody text.", encoding="utf-8")
            (root / "orphan.pdf").write_bytes(b"%PDF-1.4 no gt")

            fixtures = bench.load_fixtures(root)
            self.assertEqual(len(fixtures), 1)
            self.assertEqual(fixtures[0].name, "doc1")
            self.assertEqual(fixtures[0].ground_truth, "# Doc 1\nBody text.")


class TestGracefulCompetitorSkipping(unittest.TestCase):
    def test_missing_competitors_are_skipped_while_paperpilot_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "sample.pdf").write_bytes(b"%PDF-1.4 fake")
            (root / "sample.md").write_text("# Sample\nHello world.", encoding="utf-8")

            def fake_extract_paperpilot(pdf_path: Path) -> str:
                return "# Sample\nHello world."

            with mock.patch.dict(
                bench.TOOL_RUNNERS,
                {
                    "paperpilot": fake_extract_paperpilot,
                    "docling": mock.Mock(side_effect=ImportError("No module named 'docling'")),
                    "marker": mock.Mock(side_effect=ImportError("No module named 'marker'")),
                    "pymupdf4llm": mock.Mock(side_effect=ImportError("No module named 'pymupdf4llm'")),
                    "unstructured": mock.Mock(side_effect=ImportError("No module named 'unstructured'")),
                },
                clear=True,
            ):
                results = bench.run_benchmark(
                    fixtures=bench.load_fixtures(root),
                    tools=["paperpilot", "docling", "marker", "pymupdf4llm", "unstructured"],
                )

            by_tool = {r["tool"]: r for r in results["summary"]}
            self.assertEqual(by_tool["paperpilot"]["status"], "ok")
            self.assertAlmostEqual(by_tool["paperpilot"]["token_f1"], 1.0)
            for comp in ["docling", "marker", "pymupdf4llm", "unstructured"]:
                self.assertEqual(by_tool[comp]["status"], "skipped")
                self.assertIsNone(by_tool[comp]["token_f1"])

            md_table = bench.format_markdown_table(results["summary"])
            self.assertIn("| paperpilot |", md_table)
            self.assertIn("| docling | skipped |", md_table)

            # Ensure JSON serializable
            serialized = json.dumps(results)
            self.assertIn("paperpilot", serialized)


if __name__ == "__main__":
    unittest.main()
