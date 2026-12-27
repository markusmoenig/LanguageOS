# SPDX-License-Identifier: MPL-2.0
"""Produce independent, searchable references from TEI. Never infer definitions."""
import html
import re

from lxml import etree
from classics import BYSA, GREEK, PERSEUS, SOURCES, clean, dump, flat, package, xml

LETTERS = dict(zip('abgdezhqiklmncoprstufxyw', 'αβγδεζηθικλμνξοπρστυφχψω', strict=True))
MARKS = dict(zip(")(+/\\=|_^", "\u0313\u0314\u0308\u0301\u0300\u0342\u0345\u0304\u0306", strict=True))
TOKEN = re.compile(r"(\*[)(+/\\=|_^]*|)([a-z])([)(+/\\=|_^]*)")
ENTITIES = {"ymacr": "ȳ", "acutemacr": "¯́", "cj": "Ↄ"}


def beta(s):
    def letter(m):
        upper, c, suffix = m.groups()
        base = LETTERS.get(c, c)
        if c == 's' and not re.match("[a-z]", s[m.end():m.end()+1]):
            base = "ς"
        if upper:
            base = base.upper()
        return base + "".join(MARKS[x] for x in upper[1:] + suffix)
    return TOKEN.sub(letter, s)


def render(x, skip=None):
    if x is skip:
        return ""
    if isinstance(x, etree._Entity):
        return ENTITIES.get(x.name) or html.entities.html5[x.name + ";"]
    if not isinstance(x.tag, str):
        return ""
    convert = beta if x.get('lang') == 'greek' else str
    val = convert(x.text or "") + "".join(render(c, skip) + convert(c.tail or "") for c in x)
    if x.tag == 'sense':
        n = x.get('n', '0')
        return " " + (n + ". " if n != '0' else "") + val + " "
    if x.tag in ("note", "etym", "gramGrp", "form", "orth", "itype"):
        return " " + val + " "
    return val


def dictionary(key, title, author, year, ident, citation, funding):
    greek = key == 'mid'
    lang = GREEK if greek else "la"
    doc = xml(key + ".xml")
    rights = "CC BY-SA 3.0 US · noncommercial use only per XML" if greek else "CC BY-SA 4.0"
    url = "https://creativecommons.org/licenses/by-sa/3.0/us/" if greek else BYSA
    notice = etree.tostring(doc.find('.//availability'), encoding='unicode', with_tail=False)
    path = package(key, id=ident, work=ident, scheme="headword", kind="dictionary", format="entries",
                   title=title, author=author, edition=year, study_language=lang, explanation_language="en", citation=citation,
                   source=SOURCES[key+".xml"]["url"], license=rights,
                   credit=f"{PERSEUS} · {funding} · {rights}",
                   provenance=f"""{url}
http://www.perseus.tufts.edu/

The TEI entries are presented in source order with Greek converted from Beta Code, expanded character entities, normalized spacing and searchable headwords. No inferred meanings or paradigms. This conversion is offered to the Perseus Digital Library on the same terms.

{notice}""")
    count = 0
    with (path / "entries.tsv").open("w", encoding="utf-8") as out:
        for x in doc.iter('entry'):
            orth = x.find('form/orth')
            head = clean(render(orth))
            definition = clean(render(x, orth))
            if not greek or head[-1:].isdigit():
                lemma = re.sub(r'\d+$', '', head if greek else x.get("key"))
                if lemma and lemma != head:
                    definition = clean(head + "  " + definition)
                    head = lemma
            if not definition:
                # Some headwords have no independent body in the XML.
                continue
            assert head
            print(head, definition, sep="\t", file=out)
            count += 1
    print(key, count)


def grammar():
    doc = xml("smyth.xml")
    ident = "smyth.colleges"
    path = package("smyth", id=ident, work=ident, scheme="smyth.section", kind="grammar", format="topics",
                   title="A Greek Grammar for Colleges", author="Herbert Weir Smyth", edition="Alpheios · Perseus",
                   citation="Smyth", source=SOURCES["smyth.xml"]["url"], study_language=GREEK, explanation_language="en",
                   credit=PERSEUS+" · Alpheios · CC BY-NC-SA 3.0 US", license="CC BY-NC-SA 3.0 US",
                   provenance="""https://creativecommons.org/licenses/by-nc-sa/3.0/us/
https://github.com/alpheios-project/grammar-smyth

The numbered sections of Smyth, with dialect supplements. The nearest printed heading is used for browsing. Tables are reflowed a row at a time. The conversion is freely offered to Perseus on the same terms.""")
    topics = []
    for x in doc.iter():
        if x.get("type") != "smythp":
            continue
        heading = next((flat(h) for a in x.iterancestors() for h in a.findall('head') if flat(h)), None)
        for row in x.iter("row"):
            cells = [flat(c) for c in row.findall("cell")]
            for cell in row.findall("cell"):
                row.remove(cell)
            row.text = "\n" + " · ".join(c for c in cells if c) + "\n"
        body = "\n\n".join("\n".join(clean(line) for line in "".join(p.itertext()).split("\n") if clean(line))
                           if p.find('.//row') is not None or p.tag=='table' else flat(p)
                           for p in x if isinstance(p.tag, str) and flat(p))
        topics.append(dict(label="§"+x.get('n'), title=heading or flat(doc.find('.//titleStmt/title')), body=body))
    assert len(topics) == 3261 and all(t["body"] for t in topics)
    dump(path / "topics.json", topics)


def build():
    grammar()
    dictionary("lewis", "An Elementary Latin Dictionary", "Charlton T. Lewis", "1890",
               "lewis.elementary", "Lewis", "A gift in the name of Carol F. Ross")
    dictionary("mid", "An Intermediate Greek-English Lexicon", "H. G. Liddell and R. Scott", "1889",
               "liddell.scott.intermediate", "Liddell & Scott", "The Annenberg CPB/Project · B. Linskey edition")


if __name__ == "__main__":
    build()
