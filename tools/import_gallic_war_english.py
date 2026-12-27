# SPDX-License-Identifier: MPL-2.0
"""Build the English reading text from the plain UTF-8 file of ebook 10657."""

from collections import defaultdict
from hashlib import sha256
import json
from pathlib import Path
import re
import sys

LIBRARY = Path(__file__).resolve().parents[1] / "data/library"
SOURCE_HASH = "7e1a58776d28d7385752c4be7931f80ad385d6aad28309f56e28f4bcd38f4789"
BOOKS = ("I", "II", "III", "IV", "V", "VI", "VII", "VIII")
COUNTS = (54, 35, 29, 38, 58, 44, 90, 55)


def roman(n):
    return ("", "X", "XX", "XXX", "XL", "L", "LX", "LXX", "LXXX", "XC")[n // 10] + BOOKS_ONES[n % 10]


BOOKS_ONES = ("", *BOOKS, "IX")


def chapters(raw):
    if sha256(raw).hexdigest() != SOURCE_HASH:
        raise ValueError("Different transcription. Review headings and assign a new version.")
    text = raw.decode().replace("\r\n", "\n")
    war = text.rsplit("\nTHE WAR IN GAUL\n", 1)[1].split("\nTHE CIVIL WAR\n", 1)[0]
    war = re.sub(r"(?m)^ +(?:\* +){4}\*$", "", war)
    # Turn the census table in I.29 into a list on a single line.
    war = re.sub(r"(?m)^ +-------$", "", war)
    war = re.sub(r"(?m)^(Of the _.*[0-9])$", r"\1 ·", war)
    war = re.sub(r"(?m)^(The sum of all amounted to +368,000)$", r"\1.", war)
    war = " ".join(war.replace("_", "").split())
    books = re.split(r"\bBOOK ([IVX]+) ", war)
    assert not books[0] and tuple(books[1::2]) == BOOKS
    for b, body in enumerate(books[2::2], 1):
        if b == 8:
            prefix = "CONTINUATION OF CAESAR'S GALLIC WAR ASCRIBED TO AULUS HIRTIUS PREFACE "
            assert body.startswith(prefix)
            body = body[len(prefix):]
        # Two headings are absent. The translated sentences themselves are present.
        for book, heading, start in (
            (7, "LXXXIX", "Vercingetorix, having convened a council the following day,"),
            (8, "XLVI", "Caesar, being informed of this, and perceiving that he had met with good success"),
        ):
            if book == b:
                assert body.count(start) == 1
                body = body.replace(start, heading + ".--" + start)
        chunks = re.split(r"\b([IVXLC]+)\.-{1,2}", body)
        if b == 8:
            assert chunks[0].startswith("Prevailed on") and chunks[0].strip().endswith("Farewell.")
            yield "8.0", chunks[0].strip()
        else:
            assert not chunks[0]
        assert len(chunks) == 1 + 2 * COUNTS[b - 1]
        for c, (label, prose) in enumerate(zip(chunks[1::2], chunks[2::2]), 1):
            # The second XXVI in Book II is XXVII. VI.10 is headed inline.
            expected = "XXVI" if (b, c) == (2, 27) else roman(c)
            assert label == expected and prose.strip(), (b, c, label)
            yield f"{b}.{c}", prose.strip()


def main(path):
    anchors = defaultdict(list)
    latin = LIBRARY / "gallic-war.losbook/sections.tsv"
    for line in latin.read_text(encoding="utf-8").splitlines():
        ref = line.split("\t", 1)[0]
        anchors[ref.rsplit(".", 1)[0]].append(ref)
    rows = [
        dict(address=key, anchors=anchors[key], text=text, stage="finished")
        for key, text in chapters(path.read_bytes())
    ]
    assert len(rows) == len(anchors) == 404
    assert [row["address"] for row in rows] == list(anchors)
    assert all(row["anchors"] for row in rows)
    assert sum(len(row["anchors"]) for row in rows) == 2150
    output = LIBRARY / "gallic-war.mcdevitte.losbook/passages.json"
    output.write_text(json.dumps(rows, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
