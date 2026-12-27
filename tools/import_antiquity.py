# SPDX-License-Identifier: MPL-2.0
"""Reflow source editions. Align translations exclusively on source divisions."""
import re
from itertools import groupby

from classics import BYSA, GREEK, PERSEUS, SOURCES, clean, dump, flat, package, page, sections, xml


def reader(key, title, author, count):
    doc = page(key + ".html")
    blocks = doc.xpath('//section[@class="blk"]')
    assert sum(len(b.xpath('.//span[@class="t"]')) for b in blocks) == count
    work = key + ".reader"
    path = package(key, title=title, author=author, work=work, id=work + ".exocortex",
                   citation=key.title(), scheme="reader.section.paragraph",
                   edition="Reading texts · Exocortex Ancient Greek Readers", aliases=["Greek reader", "starter"],
                   parts=[dict(number=1, label="Reading")],
                   source=SOURCES[key + ".html"]["url"], rights_holder="Exocortex",
                   credit="Exocortex · Ancient Greek Readers · CC BY-NC 4.0", license="CC BY-NC 4.0",
                   provenance="""https://creativecommons.org/licenses/by-nc/4.0/
https://github.com/exocortex-ancientgreek/exocortex-greek-readers

Greek reading texts only. Printed lines have been reflowed into paragraphs. Section and paragraph numbers refer to this adaptation. The transcription may contain OCR errors.""")
    rows, bold = [], []
    pos = 0
    for i, block in enumerate(blocks, 1):
        parts = []
        if block.find('h2') is not None:
            heading = flat(block.find('h2'))
            parts.append(heading)
            bold.append([pos, pos + len(heading.encode())])
        parts.extend(flat(x) for x in block.xpath('./p[@class="sub"]'))
        buf = ""
        for item in block.xpath('.//span[@class="t"]'):
            line = flat(item)
            buf = buf[:-1] + line if buf.endswith(("-", "‐")) else clean(buf + " " + line)
            if len(buf) > 180 and buf.endswith((".", ";", "!", "»", "·", "’")) or len(buf) > 510 and not buf.endswith("-"):
                parts.append(buf)
                buf = ""
        if buf:
            parts.append(buf)
        for j, text in enumerate(parts, 1):
            rows.append((f"1.{i}.{j}", text))
            pos += len(text.encode()) + 2
    sections(path, rows)
    dump(path / "styles.json", dict(schema=3, bold=bold, tables=[]))


def render(x):
    tag = x.tag
    if not isinstance(tag, str) or tag in ("note", "rdg", "fw"):
        return ""
    if tag == "gap":
        return " […] "
    if tag == "choice":
        return render(x[0])
    s = (x.text or "") + "".join(render(c) + (c.tail or "") for c in x)
    if tag == "del":
        return "[" + s + "]"
    if tag in ("p", "l", "said", "label", "head", "speaker", "lb", "sp"):
        return " " + s + " "
    return s


def text(x):
    return clean(render(x)) or "…"


def number(x):
    return int(re.match(r'\d+', x.get('n'))[0])


def prose(key, body):
    for leaf in body.xpath('.//div[not(div)]'):
        parent = leaf.getparent()
        if key == 'catiline':
            # In the source, chapter 54 begins inside a paragraph of chapter 53.
            chapter = number(leaf)
            for p in leaf:
                if p.tag not in ("head", "p"):
                    continue
                buf = p.text or ""
                for child in p:
                    if child.get('unit') == "chapter":
                        if clean(buf):
                            yield (1, chapter), clean(buf)
                        chapter = number(child)
                        buf = ""
                    buf += render(child) + (child.tail or "")
                if clean(buf):
                    yield (1, chapter), clean(buf)
        elif key == 'catullus':
            for i, line in enumerate(leaf.iter("l")):
                # Keep 14a and 68a with their numbered poems and display the suffix.
                n = leaf.get('n')
                prefix = n + "  " if i == 0 and n.endswith('a') else ""
                yield (1, number(leaf)), prefix + text(line)
        elif key in ('xen', 'civil', 'herodotus'):
            book = number(parent.getparent())
            chapter, section = number(parent), number(leaf)
            # Use local ordinals for subdivided chapters in the Histories.
            if key == 'herodotus':
                yield (book, chapter), text(leaf)
            else:
                yield (book, chapter, section), text(leaf)
        elif key == 'catilinam':
            yield (1, number(parent), number(leaf)), text(leaf)
        else:
            for p in leaf:
                if p.tag in ("head", "p"):
                    yield (1, number(leaf)), text(p)


def addr(nums):
    return ".".join(map(str, nums))


def prose_rows(key, body):
    rows = []
    for prefix, values in groupby(prose(key, body), key=lambda pair: pair[0]):
        for i, (_, s) in enumerate(values, 1):
            rows.append((prefix if len(prefix) == 3 else (*prefix, i), s))
    # Anabasis has a transposed run of section numbers in both source files.
    return [(addr(a), s) for a, s in sorted(rows)]


def cards(key, leaf):
    if key == "eclogues":
        return leaf.findall("sp") or [leaf]
    return leaf.findall("div")


def verse(key, body, translation):
    rows, passages = [], []
    books = body.xpath('.//div[not(div)]')
    english = translation.xpath('./div/div') if translation is not None else [None] * len(books)
    for leaf, translated in zip(books, english, strict=True):
        prefix = (number(leaf.getparent()) if key == 'horace' else 1, number(leaf))
        lines = list(leaf.iter("l"))
        starts = {}
        if translated is not None:
            assert number(leaf) == number(translated)
            if key == 'eclogues':
                groups = cards(key, leaf) if number(leaf) not in (7, 8) else [leaf]
                for sp, en in zip(groups, cards(key, translated) if len(groups) > 1 else [translated], strict=True):
                    starts[next(sp.iter("l"))] = en
            else:
                for card in cards(key, translated):
                    # Odyssey 23 omits 49 in the Greek. Start at the next surviving line.
                    line = next(l for l in lines if number(l) >= number(card))
                    assert line not in starts
                    starts[line] = card
            assert lines[0] in starts
        for i, line in enumerate(lines, 1):
            ref = addr((*prefix, i))
            speaker = line.getparent().find("speaker")
            label = text(speaker) + "  " if speaker is not None and line is next(line.getparent().iter("l")) else ""
            rows.append((ref, label + text(line)))
            if line in starts:
                passages.append(dict(address=ref, anchors=[], text=text(starts[line]), stage="finished"))
            if translated is not None:
                passages[-1]["anchors"].append(ref)
    return rows, passages


def edition(key, title, author, citation, editor, year, unit, en=None):
    src = SOURCES[key + ".xml"]["url"]
    ident = src.split("/")[-1][:-4]
    work = ident.rsplit(".", 1)[0]
    body = xml(key + ".xml").find(".//body")
    translation = xml(en[0]+".xml").find(".//body") if en else None
    poetry = key in ("ody", "iliad", "aeneid", "eclogues", "georgics", "metamorphoses", "horace")
    passages = []
    if poetry:
        rows, passages = verse(key, body, translation)
    else:
        rows = prose_rows(key, body)
        if translation is not None:
            trans = prose_rows(key, translation)
            assert [a for a, _ in rows] == [a for a, _ in trans]
            passages = [dict(address=a, anchors=[a], text=s, stage="finished") for a, s in trans]
    parts = sorted({int(a.split('.')[0]) for a, _ in rows})
    assert rows and len(set(a for a, _ in rows)) == len(rows)
    provenance = f"""{PERSEUS} · http://www.perseus.tufts.edu/
{BYSA}

Adapted from the cited TEI edition for the LanguageOS Reader. Editorial notes and variant readings are omitted. The text is reflowed and the final reference component identifies a section or ordinal within this edition. Verse addresses count consecutive transmitted lines in source order, including bracketed lines. They can differ from printed line numbers. Translations follow shared source divisions, which can span several lines. The resulting files are freely offered to Perseus under the same terms."""
    shared = dict(work=work, title=title, author=author, citation=citation, scheme="classics.division.passage" if len(parts) == 1 else "classics.book.division.passage",
                  parts=[dict(number=p, label=unit if len(parts)==1 else str(p)) for p in parts],
                  credit=PERSEUS + " · CC BY-SA 4.0", provenance=provenance)
    path = package(key, id=ident, editor=editor, edition=f"{editor}, {year}", source=src,
                   study_language=GREEK if ident.startswith("tlg") else "la", **shared)
    sections(path, rows)
    if en:
        f, translator, year = en
        source = SOURCES[f+".xml"]["url"]
        path = package(f, id=source.split("/")[-1][:-4], kind="translation", format="passages",
                       study_language=GREEK if ident.startswith("tlg") else "la", translation_language="en", source=source, translated_from=ident, translator=translator,
                       edition=f"{translator}, {year}", source_license="CC BY-SA 4.0", **shared)
        assert [a for p in passages for a in p["anchors"]] == [a for a, _ in rows]
        dump(path / "passages.json", passages)
    print(key, len(rows), len(passages))


def build():
    reader("rouse", "A Greek Boy at Home", "W. H. D. Rouse", 4067)
    reader("moss", "A First Greek Reader", "Charles M. Moss", 2060)
    edition("xen", "Anabasis", "Xenophon", "Xen. An.", "E. C. Marchant", "1904", "Book",
            ("anabasisEN", "Carleton L. Brownson", "1921–22"))
    for k, title, cite in [("apology", "Apology", "Plat. Ap."), ("crito", "Crito", "Plat. Cri.")]:
        edition(k, title, "Plato", cite, "John Burnet", "1905", "Page", (k+"EN", "Harold North Fowler", "1914"))
    edition("ody", "Odyssey", "Homer", "Hom. Od.", "A. T. Murray", "1919", "Book",
            ("odysseyEN", "A. T. Murray", "1919"))
    edition("iliad", "Iliad", "Homer", "Hom. Il.", "D. B. Monro and T. W. Allen", "1908–20", "Book",
            ("iliadEN", "A. T. Murray", "1924–25"))
    edition("herodotus", "Histories", "Herodotus", "Hdt.", "A. D. Godley", "1920–25", "Book")
    edition("civil", "De bello civili", "Julius Caesar", "Caes. Civ.", "Renatus du Pontet", "1901", "Book")
    edition("catilinam", "In Catilinam", "Marcus Tullius Cicero", "Cic. Catil.", "A. C. Clark", "1908", "Speech")
    edition("catullus", "Carmina", "Catullus", "Catull.", "Elmer Truesdell Merrill", "1893", "Poem")
    edition("catiline", "Catilinae coniuratio", "Sallust", "Sall. Cat.", "Axel W. Ahlberg", "1919", "Chapter")
    edition("georgics", "Georgics", "Vergil", "Verg. G.", "J. B. Greenough", "1881", "Book")
    edition("eclogues", "Eclogues", "Vergil", "Verg. Ecl.", "J. B. Greenough", "1881", "Poem",
            ("ecloguesEN", "James Rhoades", "1921"))
    edition("aeneid", "Aeneid", "Vergil", "Verg. A.", "J. B. Greenough", "1881", "Book",
            ("aeneidEN", "Theodore C. Williams", "1910"))
    edition("metamorphoses", "Metamorphoses", "Ovid", "Ov. Met.", "Hugo Magnus", "1892", "Book")
    edition("horace", "Odes", "Horace", "Hor. Carm.", "Paul Shorey and Gordon Laing", "1919", "Book")


if __name__ == "__main__":
    build()
