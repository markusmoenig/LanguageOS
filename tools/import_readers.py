# SPDX-License-Identifier: MPL-2.0
"""Build four unabridged text editions from pinned UTF-8 transcriptions.
Run from the repository root. Line numbers are 1-based in the pinned files.
"""
from hashlib import sha256
import json
from pathlib import Path
import re
from urllib.request import urlopen

HASHES = {
    18251: "09697d0ee38ef370b3e6eff6e1a4313438e2a62e98a92c4862b5ca723a5fd0a3",
    8997: "41909a2f3c2476cf60df0632da43a9cd14c9164cad9fa891aaaf3096ac8b4f49",
    33311: "b8edcfc5bb6b614fb6b31f870be2192649ee5d474007a77d5511955b1931b15f",
    25861: "8dec264bdabac019b44ba354f7dfa5b0bc0e954b4c484478a7ad57950a0ecd05",
}


def source(n):
    file = Path(f".local/pg{n}.txt")
    if not file.exists():
        file.parent.mkdir(exist_ok=True)
        url = f"https://www.gutenberg.org/cache/epub/{n}/pg{n}.txt"
        file.write_bytes(urlopen(url, timeout=60).read())
    text = file.read_text(encoding="utf8")
    if sha256(text.encode()).hexdigest() != HASHES[n]:
        raise ValueError(f"Review changed transcription {n} before importing")
    return [""] + text.split("*** END OF")[0].split("End of Project Gutenberg")[0].splitlines()


def clean(line, n):
    # Plain-text editions use several different encodings for vowel length.
    if n in (8997, 33311):
        marks = "áéíóúýÁÉÍÓÚÝ" if n == 8997 else "âêîôûŷÂÊÎÔÛŶ"
        line = line.translate(str.maketrans(marks, "āēīōūȳĀĒĪŌŪȲ"))
    if n == 25861:
        for code, forms in [("-", "āēīōūȳ"), (")", "ăĕĭŏŭy̆"), (")-", "āēīōūȳ")]:
            for v, letter in zip("aeiouy", list(forms[:5]) + [forms[5:]]):
                line = line.replace(f"[{code}{v}]", letter).replace(f"[{code}{v.upper()}]", letter.upper())
    return " ".join(line.replace("_", "").replace("#", "").split())


def edition(n, lines, slug, title, author, editor, publisher, credit, description, tags, groups):
    parts, starts = [], []
    for part, (label, sections) in enumerate(groups, 1):
        parts.append(dict(number=part, label=label))
        for chapter, start in sections:
            starts.append((start, f"{part}.{chapter}"))
    assert starts == sorted(starts)
    rows = []
    for (start, address), (stop, _) in zip(starts, starts[1:] + [(len(lines), "")]):
        block = "\n".join(lines[start:stop]).strip()
        # Reflow prose. Keep compact lists, dialogue turns, columns and dictionary entries distinct.
        paragraphs = []
        for p in re.split(r"\n\s*\n", block):
            fragments = p.splitlines()
            if len(fragments) > 1 and (sum(len(f.strip()) < 54 for f in fragments) > len(fragments) / 2
                                      or (n == 8997 and start >= 3713)):
                paragraphs.extend(fragments)
            else:
                paragraphs.append(p)
        cleaned = [s for p in paragraphs if (s := clean(p, n))]
        assert cleaned and clean(block, n) == " ".join(cleaned), (start, address)
        rows.extend(f"{address}.{i}\t{s}\n" for i, s in enumerate(cleaned, 1))
    assert "gutenberg" not in "".join(rows).lower()
    root = Path(f"data/library/{slug}.losbook")
    root.mkdir(exist_ok=True)
    meta = dict(schema=2, id=f"{slug}.text.{n}", work=slug, scheme=f"{slug}.parts",
                version="1.4.2" if n == 18251 else "1.0.1", dependencies=[],
                study_language="la", explanation_language="en" if n == 18251 else None, title=title,
                author=author, publisher=publisher, edition=("Course · " if n == 18251 else "Text edition · ") + tags[0],
                format="sections", kind="book", aliases=["starter", "Latin reader"] + tags,
                credit=f"Transcribed by {credit} and the Online Distributed Proofreading Team · eBook {n}",
                license="Public domain in the USA", rights_holder="Public domain (US)",
                distribution="community", source=f"https://www.gutenberg.org/ebooks/{n}",
                description=description, citation=title.split(":")[0], parts=parts)
    if editor:
        meta["editor"] = editor
    if not publisher:
        del meta["publisher"]
    (root / "manifest.json").write_text(json.dumps(meta, ensure_ascii=False, indent=2)+"\n")
    (root / "sections.tsv").write_text("".join(rows))
    emphasis = "styles.json identifies the bold passages and transcription marks" if n == 18251 else "emphasis markers are removed"
    table_note = (
        "The Reader and Grammar share the tables and diagrams indexed in styles.json. "
        "Select a form in a declension or a label in the diagrams in §§179 and 290 to look it up."
        if n == 18251 else "Tables and diagrams remain linear text."
    )
    (root / "README.md").write_text(f"""# {title}

{description}

[Source transcription]({meta['source']}) · {meta['credit']}. {meta['license']}. Check local terms outside the US.

Text only. Includes the front matter, reading text and back matter of this edition. The distribution wrapper and production credits are outside the reading text. Printed page layout and illustrations are not reproduced. Paragraphs reflow, {emphasis} and historical vowel-length encodings in Latin are normalized. {table_note} Editorial references to printed pages retain their original numbering.

The three-part Desk addresses identify the part, chapter and paragraph of this import. See the part names in the chapter chooser. Rebuild with tools/import_readers.py from the pinned transcription.
""")
    if n == 18251:
        from structure_dooge import build
        build(root, lines)
        with (root / "README.md").open("a") as info:
            info.write("\nThe study index in publication.json specifies the opening passage, Desk layouts, notebook title, word joiners and lesson links into this text. Both dictionaries, the grammar, exercises, footnotes and lesson lists share its credits. Lookup keys include spelling variants and early lesson forms. The listed lesson is a vocabulary reference, not a claim about a word’s earliest appearance.\n")
    print(title, len(starts), "chapters,", len(rows), "passages")


def numbered(t, start, stop, pattern, count, offset=1):
    found = [i for i in range(start, stop) if re.match(pattern, t[i])]
    assert len(found) == count, found
    return list(enumerate(found, offset))


def one(line):
    return [(1, line)]


t = source(18251)
edition(18251, t, "dooge.latin", "Latin for Beginners", "Benjamin L. D’Ooge", None,
        "Ginn and Company", "Louise Hope, Dave Maddock",
        "Choose Study for a Desk with 79 Latin lessons, both dictionaries, grammar, footnotes, exercises and a Notebook. Read the complete text including readings and appendices.",
        ["Beginner", "first lessons", "exercises", "1911", "course", "structured publication"],
        [("Intro", [(1,32),(2,439)]), ("Sounds", one(550)),
         ("Lessons", numbered(t,918,10204,r"^LESSON [IVXL]+$",79)),
         ("Reading", [(1,10204)] + numbered(t,10311,11790,r"^L[IVX]+\.",24,53)),
         ("Appendix", [(1,11790),(2,13464),(3,13684)]),
         ("Words", [(1,14943),(2,15960),(3,18076)]), ("Index", one(18976))])

t = source(8997)
groups = [("Intro", [(1,46),(2,293)])]
for name, start, stop in [("Perseus",323,472),("Hercules",472,1112),
                                   ("Argonauts",1112,1507),("Ulysses",1507,1884)]:
    heads = [i for i in range(start,stop) if re.match(r"^(\d+|II)\. _", t[i])]
    first = int(t[heads[0]].split(".")[0])
    nums = [int(t[i].split(".")[0].replace("II","11")) for i in heads]
    assert nums == list(range(first, first + len(nums)))
    groups.append((name, [(0,start)] + list(zip(nums,heads))))
assert [num for _, entries in groups[1:] for num, _ in entries if num] == list(range(1,101))
edition(8997,t,"ritchie.fabulae","Fabulae Faciles: A First Latin Reader","Francis Ritchie",
        "John Copeland Kirtland, Jr.", None, "Karl Hagen, Tapio Riikonen",
        "Start with Perseus 1, The Ark. All 100 graded sections across four myths, with the editor’s notes and vocabulary.",
        ["Easy stories", "beginner", "mythology", "Perseus", "Hercules"],
        groups + [("Notes", [(1,1884),(2,2130),(3,2952),(4,3416)]), ("Words",one(3713))])

t = source(25861)
edition(25861,t,"gellius.stories","Stories from Aulus Gellius","Aulus Gellius","G. H. Nall",
        "Macmillan and Co.", "Louise Hope, Anna Tuinman, Ted Garvin",
        "Open Stories 1 for Vergil and his poems. Forty short adaptations with English introductions, notes, exercises and two vocabularies.",
        ["Short stories", "1888", "Noctes Atticae", "intermediate"],
        [("Intro",[(1,74),(2,151)]),("Stories", [(0,215)] + numbered(t,218,1098,r"^[IVXL]+\.",40)),
         ("Notes",one(1098)),("Exercises",one(3030)),("Words",[(1,3921),(2,7572)]),("Index",one(9168))])

t = source(33311)
entries = [i for i in range(1000,9733) if "[[stripped text]]" in t[i]]
assert len(entries)==30
entries = [i if t[i].startswith("#") else i-1 for i in entries]
edition(33311,t,"lhomond.viri","Selections from Viri Romae","C. F. L’Homond",
        "Robert Arrowsmith and Charles Knapp","American Book Company","Louise Hope, Juliet Sutherland",
        "Open Lives 1 for Romulus and Remus. All 30 selections in this school edition, including the plain and annotated readings, exercises, vocabulary and references.",
        ["Roman history", "biography", "intermediate", "Romulus"],
        [("Intro", [(1,88),(2,290),(3,418),(4,492)]),("Lives",list(enumerate(entries,1))),
         ("Words",one(9733)),("References",one(19329))])
