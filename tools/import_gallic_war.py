# SPDX-License-Identifier: MPL-2.0
"""Rebuild the offline Latin edition from the specific Perseus TEI in README.md."""
import hashlib
from pathlib import Path
import sys
from xml.etree import ElementTree

data = Path(sys.argv[1]).read_bytes()
blob = hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest()
if blob != "8313007609bcfe2e37ddc1296ff958fc8e1f779f":
    sys.exit("Different TEI revision. Check numbering and assign a new edition key first.")
root = ElementTree.fromstring(data)
edition = root.find(".//{*}body/{*}div")
rows = []
for book in edition.findall("{*}div"):
    for chapter in book.findall("{*}div"):
        for section in chapter.findall("{*}div"):
            address = ".".join(node.attrib["n"] for node in (book, chapter, section))
            p = section.find("{*}p")
            for gap in p.findall(".//{*}gap"):
                gap.text = "[…]"
            text = " ".join("".join(p.itertext()).split())
            assert text
            rows.append(f"{address}\t{text}\n")
assert len(rows) == 2150
(Path(__file__).resolve().parents[1] / "data/library/gallic-war.losbook/sections.tsv").write_bytes("".join(rows).encode("utf-8"))
