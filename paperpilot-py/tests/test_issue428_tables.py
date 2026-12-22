import json
from pathlib import Path

import paperpilot

FIXTURE_DIR = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "issue428"


def _extract(filename: str, pages: str, include_bbox: bool = True) -> dict:
    data = (FIXTURE_DIR / filename).read_bytes()
    return json.loads(paperpilot.extract_tables(data, pages=pages, include_bbox=include_bbox))


def test_2201_09044_p10_split_unsquish_and_tight_bbox():
    res = _extract("2201.09044.pdf", pages="9-10", include_bbox=True)
    p10_tables = [t for t in res["tables"] if t["page"] == 10]
    assert len(p10_tables) == 2, f"Expected Tables 5 and 6 split on p10, got {len(p10_tables)}"

    t5, t6 = p10_tables[0], p10_tables[1]

    # Tight bbox & bbox_citation
    for t in (t5, t6):
        assert t["bbox"] != [0.0, 0.0, 612.0, 792.0]
        assert t["bbox_citation"] is not None
        assert t["bbox_citation"]["w"] > 0 and t["bbox_citation"]["h"] > 0

    # No caption row leaked into data
    for t in (t5, t6):
        for row in t["data"]:
            joined = " ".join(row).lower()
            assert not joined.startswith("table 6:"), f"Caption row leaked into data: {row}"

    # Unsquished numeric cells
    assert t5["cols"] == 10
    assert t5["headers"] == ["", "Acc/BA", "F1", "J", "κ", "1−CE", "GM1", "CC", "CCmacro", "SBA"]
    assert t5["data"][0][:3] == ["Efficientnet", "86.46", "86.30"]

    assert t6["cols"] == 11
    assert t6["headers"] == ["", "Acc", "BA", "F1", "J", "κ", "CE", "GM1", "CC", "CCmacro", "SBA"]
    assert t6["data"][0][0] == "Flair+ELMo"
    assert t6["data"][0][1:] == ["1"] * 10


def test_2109_15103_p7_stitched_and_tight_bbox():
    res = _extract("2109.15103.pdf", pages="7", include_bbox=True)
    assert res["total_tables"] == 1, f"Expected Table 1 stitched on p7, got {res['total_tables']}"

    t1 = res["tables"][0]
    assert t1["cols"] == 13
    assert t1["bbox"] != [0.0, 0.0, 612.0, 792.0]
    assert t1["bbox_citation"] is not None
    assert t1["bbox_citation"]["w"] > 0 and t1["bbox_citation"]["h"] > 0

    # 'activity' must be preserved as a data row (not dropped or promoted to header)
    row_labels = [r[0] for r in t1["data"]]
    assert "activity" in row_labels
    assert "fashion" in row_labels
    assert "wine" in row_labels
