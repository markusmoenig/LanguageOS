# SPDX-License-Identifier: MPL-2.0
"""Source-pinned Library builds. Python 3.10+ and lxml. Run with --fetch once, then offline."""
import hashlib
import json
import subprocess
import sys
import unicodedata
from pathlib import Path

from lxml import etree, html

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / ".local"
SOURCES = json.loads(Path(__file__).with_name("classics-sources.json").read_text())
GREEK = "Ancient Greek"
PERSEUS = "Perseus Digital Library · Tufts University"
BYSA = "https://creativecommons.org/licenses/by-sa/4.0/"


def source(key):
    rec = SOURCES[key]
    path = CACHE / key
    if not path.exists() and "--fetch" in sys.argv:
        path.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["curl", "--retry", "2", "-fsSL", rec["url"], "-o", str(path)], check=True)
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != rec["sha256"]:
        raise ValueError(f"Source changed: {key}. Review before rebuilding.")
    return data


def page(key):
    return html.fromstring(source(key).decode("utf-8-sig"))


def xml(key):
    parser = etree.XMLParser(resolve_entities=False, load_dtd=False, no_network=True)
    tree = etree.fromstring(source(key), parser)
    for node in tree.iter():
        if isinstance(node.tag, str):
            node.tag = etree.QName(node).localname
    return tree


def clean(s):
    return unicodedata.normalize("NFC", " ".join(s.split()))


def flat(node):
    return clean("".join(node.itertext()))


def dump(path, obj):
    path.write_text(json.dumps(obj, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")


def package(name, *, provenance, **fields):
    path = ROOT / "data/library" / (name + ".losbook")
    path.mkdir(exist_ok=True)
    meta = dict(schema=1, version="1.0.0", dependencies=[], distribution="community",
                kind="book", format="sections", language=GREEK, license="CC BY-SA 4.0",
                rights_holder="Trustees of Tufts University", credit=PERSEUS)
    meta.update(fields)
    dump(path / "manifest.json", meta)
    readme = f"# {meta['title']}\n\n{meta['author']} · {meta['edition']}\n\n{meta['credit']}\n\n{meta['source']}\n\n{meta['license']}\n\n{provenance}\n"
    (path / "README.md").write_text(readme, encoding="utf-8")
    return path


def sections(path, rows):
    with (path / "sections.tsv").open("w", encoding="utf-8") as out:
        for addr, s in rows:
            assert s.strip() and not any(c in s for c in "\t\n\r"), (addr, s[:80])
            print(addr, s, sep="\t", file=out)


class SectionBook:
    def __init__(self):
        self.rows = []
        self.bold = []
        self.tables = []
        self.offset = 0

    def chapter(self, n):
        self.n, self.num = n, 0

    def row(self, line, strong=False):
        line = clean(line)
        assert line
        self.num += 1
        addr = f"1.{self.n}.{self.num}"
        self.rows.append((addr, line))
        end = self.offset + len(line.encode())
        if strong:
            self.bold.append([self.offset, end])
        self.offset = end + 2
        return addr

    def add_table(self, lines, weights=None):
        cols = max(len(v) for _, v in lines)
        if cols == 1:
            return [self.row(v[0], header) for header, v in lines]
        assert cols <= 12
        start = self.offset
        rows, addresses = [], []
        for header, values in lines:
            fields, p = [], self.offset
            for value in values:
                end = p + len(value.encode())
                fields.append([1, [[p, end]] if value else []])
                if value:
                    p = end + 1
            fields[-1][0] += cols - len(fields)
            addresses.append(self.row(" ".join(filter(None, values))))
            rows.append({"header" if header else "cells": fields})
        self.tables.append(dict(span=[start, self.offset - 2], weights=weights or [1]*cols, rows=rows))
        return addresses


if __name__ == "__main__":
    import import_white
    import import_antiquity
    import import_reference

    for module in (import_white, import_antiquity, import_reference):
        if len(sys.argv) == 1 or "--fetch" in sys.argv or module.__name__[7:] in sys.argv:
            module.build()
