# SPDX-License-Identifier: MPL-2.0
"""German teaching texts and tools. Run after import_greek.py."""
from io import BytesIO
import json
from pathlib import Path
import subprocess
import sys
import time
from zipfile import ZipFile

from lxml import html
from classics import BYSA, CACHE, ROOT, SOURCES, SectionBook, clean, dump, flat, package, sections, source, xml

SOURCES.update(json.loads(Path(__file__).with_name("german-sources.json").read_text()))
LATIN = "la"
WIKI = "https://de.wikibooks.org/wiki/Latein/"


def luther():
    names = ("Matthäus|Markus|Lukas|Johannes|Apostelgeschichte|Römer|1. Korinther|2. Korinther|"
             "Galater|Epheser|Philipper|Kolosser|1. Thessalonicher|2. Thessalonicher|1. Timotheus|"
             "2. Timotheus|Titus|Philemon|Hebräer|Jakobus|1. Petrus|2. Petrus|1. Johannes|2. Johannes|"
             "3. Johannes|Judas|Offenbarung").split("|")
    ids = ("MAT MAR LUK JOH ACT ROM 1CO 2CO GAL EPH PHI COL 1TH 2TH 1TI 2TI TIT PHM HEB JAM "
           "1PE 2PE 1JO 2JO 3JO JUD REV").split()
    data = ZipFile(BytesIO(source("luther.txt.zip"))).read("deu1912_vpl.txt").decode("utf-8-sig")
    greek = {line.split("\t")[0] for line in (ROOT/"data/library/nestle.losbook/sections.tsv").read_text().splitlines()}
    links = {"5.19.41": ["5.19.40"], "8.13.13": ["8.13.12"], "8.13.14": ["8.13.13"],
             "25.1.14": ["25.1.14", "25.1.15"], "27.13.1": ["27.12.18", "27.13.1"]}
    rows = []
    for line in data.splitlines():
        if line.split(" ")[0] not in ids:
            continue
        book, cv, body = line.split(" ", 2)
        a = str(ids.index(book)+1) + "." + cv.replace(":", ".")
        # Keep verses absent in Nestle under their own reference, without inventing a match.
        rows.append(dict(address=a, anchors=links.get(a, [a]), text=clean(body), stage="finished"))
    assert len(rows) == 7957 and {a for p in rows for a in p["anchors"]} & greek == greek - {"2.16.99"}
    folder = package("luther", id="bible.nt.luther1912", work="bible.nt", scheme="bible.book-chapter-verse",
                     title="Lutherbibel · Neues Testament", kind="translation", format="passages",
                     author="Verschiedene Autoren", study_language="grc", translation_language="de", translator="Martin Luther", edition="1912",
                     license="Public domain", rights_holder="None (public domain)", source_license="Public domain",
                     source="https://ebible.org/deu1912/", credit="Lutherbibel 1912 · eBible.org · Public domain",
                     aliases=["Deutsch", "Bible", "Bibel", *names],
                     parts=[dict(number=i, label=n, citation=n) for i,n in enumerate(names, 1)],
                     provenance="""New Testament from the eBible.org verse-per-line edition. Independent textual basis. The Desk links verses by number, grouping corresponding divisions in Acts 19, 2 Corinthians 13, 3 John and Revelation 12–13. The translation is not a translation of Nestle's edition.""")
    dump(folder/"passages.json", rows)


def freedict():
    doc = xml("ld.xml")
    folder = package("freedict.lat-deu", id="freedict.lat-deu", work="freedict.lat-deu", kind="dictionary",
                     title="Lateinisch-Deutsch · FreeDict", study_language=LATIN, explanation_language="de", author="Sebastian Humenda",
                     edition="FreeDict 1.0.3", format="entries", scheme="headword", citation="FreeDict",
                     source=SOURCES["ld.xml"]["url"], license="GPL-3.0-or-later", rights_holder="Sebastian Humenda",
                     credit="© 2009–2017 Sebastian Humenda · FreeDict · GPL-3.0-or-later",
                     provenance="""Adapted for LanguageOS in 2026. Converted the TEI to an editable UTF-8 headword file and a form index. The definitions, examples and forms are supplied by FreeDict. See https://github.com/freedict/fd-dictionaries/tree/master/lat-deu for the original project. The licence and upstream editable sources follow below.""")
    with (folder/"entries.tsv").open("w") as entries, (folder/"forms.tsv").open("w") as forms:
        for i, entry in enumerate(doc.iter('entry'), 1):
            head = flat(entry.find('form/orth'))
            details = flat(entry.find('gramGrp')) if entry.find('gramGrp') is not None else ""
            body = [flat(x) for x in entry.iter() if x.tag in ("quote", "note", "usg", "ref") and flat(x)]
            assert body
            print(head, clean(details + "  " + ", ".join(body)), file=entries, sep="\t")
            seen = {head.lower()}
            for variant in entry.findall("form/form"):
                word = flat(variant.find('orth'))
                if word.lower() not in seen:
                    note = variant.find('gramGrp')
                    print(word, i, flat(note) if note is not None and flat(note) else head, file=forms, sep="\t")
                    seen.add(word.lower())
    assert i == 5500
    with (folder/"README.md").open("a") as f:
        for k, title in [("ldgpl.txt","COPYING"),("ldwords.xml","words.xml"),("ld.xsl","words.xsl"),("ld-head.xml","lat-deu-header.tei")]:
            print("\n## "+title+"\n\n~~~~\n"+source(k).decode()+"\n~~~~",file=f)


def wiki(key):
    url = SOURCES[key]["url"]
    file = CACHE/key
    if not file.exists() and "--fetch" in sys.argv:
        time.sleep(6)
        subprocess.run(["curl","--fail","--location","--retry","2",url,"-o",str(file)],check=True)
    doc = html.fromstring(file.read_text())
    assert doc.xpath('//*[@id="t-permalink"]//a/@href')[0].split("oldid=")[-1] == url.split("oldid=")[-1]
    n = doc.xpath('//*[@id="mw-content-text"]')[0][0]
    for x in n.xpath('.//style|.//script|.//span[contains(@class,"mw-editsection")]|.//sup[contains(@class,"reference")]'):
        x.drop_tree()
    for br in n.xpath('.//br'):
        br.tail = ' ' + (br.tail or '')
    title = clean(doc.xpath('//*[@id="firstHeading"]')[0].text_content()).split('/')[-1].strip()
    return title, n


def blocks(x):
    if not isinstance(x.tag,str):
        return
    text = flat(x)
    if not text or text.startswith(("·Zurück", "· Zurück", "Weiter zur nächsten", "Zurück zu Lektion")):
        return
    if x.tag=="table" and not x.xpath('.//table'):
        rows = []
        for r in x.xpath("./tbody/tr|./thead/tr|./tr"):
            cells = [flat(c) for c in r.xpath('./td|./th')]
            if any(cells):
                rows.append((r.find('th') is not None, cells))
        if rows:
            yield rows
    elif x.tag in ('h1','h2','h3','h4','h5','h6','p','li','dd','dt','pre','blockquote'):
        yield (text, x.tag.startswith("h"))
    elif x.tag not in ('figure','img','meta','link','hr'):
        if not x.xpath('.//table|.//p|.//ul|.//ol|.//dl|.//section|.//h2|.//h3|.//pre'):
            yield (text, False)
        else:
            for child in x:
                yield from blocks(child)


def wikibooks():
    for prefix, count, title, name, path in [
        ("lek",40,"Latein · Anfängerkurs","anfang","_Anf%C3%A4ngerkurs/_Lektionen"),
        ("gram",55,"Latein · Grammatik","grammatik","_Grammatik")
    ]:
        refs, topics = [], []
        book = SectionBook()
        for i in range(count):
            key = f"{prefix}-{i + int(prefix == 'lek')}.html"
            url = SOURCES[key]["url"]
            heading, doc = wiki(key)
            content = list(blocks(doc))
            if prefix == "lek":
                book.chapter(i + 1)
                for block in content:
                    if isinstance(block, list):
                        book.add_table(block)
                    else:
                        book.row(*block)
            else:
                lines = []
                for block in content:
                    if isinstance(block, list):
                        lines.append("\n".join(" · ".join(c for c in row if c) for _,row in block))
                    else:
                        lines.append(block[0])
                body = "\n\n".join(lines)
                if not body:
                    continue
                topics.append(dict(label=str(i+1),title=heading,body=body))
            refs.append(f"- [{heading}]({url})")
        ident = "wikibooks.latein." + name
        course = prefix == "lek"
        folder = package(name, id=ident, work=ident, scheme=ident, author="Wikibooks-Autoren",
                         rights_holder="Wikibooks contributors", license="CC BY-SA 4.0",
                         title=title, study_language=LATIN, explanation_language="de", source=WIKI+path, edition="Wikibooks · Deutsch",
                         citation=title, kind="book" if course else "grammar", format="sections" if course else "topics",
                         aliases=["Deutsch","Wikibooks","Lateinkurs" if course else "Grammatik"],
                         parts=[dict(number=1,label="Lektion")] if course else None,
                         credit="Wikibooks · Deutschsprachige Wikibooks-Autoren · CC BY-SA 4.0",
                         provenance=f"""{BYSA}

Adaptation of the German Wikibooks text. Paragraphs, lists and tables have been reflowed. Navigation, images, some formatting and website controls are omitted. Local numbering identifies lessons and topics. The page history at each linked revision credits the contributors.

"""+"\n".join(refs))
        if course:
            sections(folder, book.rows)
            dump(folder/"styles.json",dict(schema=3,bold=book.bold,tables=book.tables))
            print(len(book.rows), "paragraphs", len(book.tables), "tables")
        else:
            dump(folder/"topics.json",topics)
            print(len(topics),"topics")


if __name__ == "__main__":
    luther()
    freedict()
    wikibooks()
