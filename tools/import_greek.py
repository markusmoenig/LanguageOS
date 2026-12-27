# SPDX-License-Identifier: MPL-2.0
"""Build the Greek reading set offline from three checksum-pinned editions."""
import csv
import hashlib
import itertools
import json
from collections import defaultdict
from pathlib import Path
import re
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
NESTLE = "https://github.com/biblicalhumanities/Nestle1904/tree/713f28a3b7d4d66132f5aa809fa223fe79762e5d/morph"
DODSON = "https://github.com/biblicalhumanities/Dodson-Greek-Lexicon"
BSB = "https://bereanbible.com/bsb.txt"
GREEK = "grc"

CREDIT = ("Nestle 1904 · Diego Renato dos Santos · Morphology by Ulrik Sandborg-Petersen "
          "after Maurice Robinson (CC0)")
LEXICON = "Jeffrey Dodson · conversion by Ulrik Sandborg-Petersen (public domain)"
BOOKS = ("Matt Mark Luke John Acts Rom 1Cor 2Cor Gal Eph Phil Col 1Thess 2Thess "
         "1Tim 2Tim Titus Phlm Heb Jas 1Pet 2Pet 1John 2John 3John Jude Rev").split()


def source(name, digest):
    data = (ROOT / ".local" / name).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"Unexpected source edition: {name}")
    return data.decode("utf-8-sig").splitlines()


def write(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def package(name, **fields):
    folder = ROOT / "data/library" / (name + ".losbook")
    folder.mkdir(exist_ok=True)
    meta = dict(schema=2, version="1.0.1", distribution="community", dependencies=[],
                license="Public domain", rights_holder="None (public domain)")
    write(folder / "manifest.json", {**meta, **fields})
    return folder


def editions(words, english):
    start = next(i for i, s in enumerate(english) if s.startswith("Matthew 1:1\t"))
    en = [line.split("\t", 1) for line in english[start:] if "\t" in line]
    names = list(dict.fromkeys(ref.rsplit(" ", 1)[0] for ref, _ in en))
    assert len(names) == len(BOOKS)
    shared = dict(work="bible.nt", scheme="bible.book-chapter-verse",
                  author="Various authors", aliases=["Bible", "Koine", "New Testament", *names],
                  parts=[dict(number=n, label=name, citation=name) for n, name in enumerate(names, 1)])
    greek = package("nestle", **shared, id="bible.nt.nestle1904", kind="book", format="sections",
                    study_language=GREEK, title="Greek New Testament", editor="Eberhard Nestle",
                    edition="Nestle 1904", source=NESTLE, credit=CREDIT,
                    description="All 27 books in Koine Greek. Pair with the Berean Standard Bible and Dodson’s lexicon.")
    verses = {}
    for ref, group in itertools.groupby(words, key=lambda r: r[0]):
        name, cv = ref.split()
        address = str(BOOKS.index(name) + 1) + "." + cv.replace(":", ".")
        assert address not in verses
        verses[address] = " ".join(r[1] for r in group)
    (greek / "sections.tsv").write_text("".join(f"{a}\t{s}\n" for a, s in verses.items()), encoding="utf-8")
    bsb = package("berean", **shared, id="bible.nt.bsb", kind="translation", format="passages",
                  source_license="Public domain",
                  title="Berean Standard Bible", study_language=GREEK, translation_language="en", translator="Berean Bible Translation Committee",
                  source=BSB, credit="Berean Standard Bible · public domain dedication, 2023",
                  description="New Testament. Companion English edition with its own textual basis and versification.")
    # Keep both editions' addresses. Map only the places where verse divisions differ.
    links = {"5.19.41": ["5.19.40"], "8.13.13": ["8.13.12"], "8.13.14": ["8.13.13"],
             "25.1.14": ["25.1.14", "25.1.15"], "27.12.17": ["27.12.17", "27.12.18"]}
    passages = []
    for ref, text in en:
        if not text.strip():
            continue
        name, cv = ref.rsplit(" ", 1)
        addr = str(names.index(name) + 1) + "." + cv.replace(":", ".")
        passages.append(dict(address=addr, anchors=links.get(addr, [addr]), text=text, stage="finished"))
    targets = {a for p in passages for a in p["anchors"]}
    assert targets == set(verses) - {"2.16.99", "4.5.4"}, (targets ^ set(verses))
    write(bsb / "passages.json", passages)
    print(len(verses), "Greek verses,", len(passages), "English verses")


POS = dict(N="noun", A="adjective", T="article", P="personal pronoun", R="relative pronoun",
           C="reciprocal pronoun", D="demonstrative pronoun", K="correlative pronoun",
           I="interrogative pronoun", X="indefinite pronoun", Q="correlative or interrogative pronoun",
           F="reflexive pronoun", S="possessive pronoun", ADV="adverb", CONJ="conjunction",
           COND="conditional particle", PRT="particle", PREP="preposition", INJ="interjection",
           HEB="Hebrew", ARAM="Aramaic", V="verb")
CASE = dict(N="nominative", V="vocative", G="genitive", D="dative", A="accusative")
NUMBER = dict(S="singular", P="plural")
GENDER = dict(M="masculine", F="feminine", N="neuter")
PERSON = {"1": "first person", "2": "second person", "3": "third person"}
TENSE = dict(P="present", I="imperfect", F="future", A="aorist", R="perfect", L="pluperfect")
VOICE = dict(A="active", M="middle", P="passive", E="middle or passive", D="middle deponent",
             O="passive deponent", N="middle or passive deponent")
MOOD = dict(I="indicative", S="subjunctive", O="optative", M="imperative", N="infinitive", P="participle")
SPECIAL = dict(PRI="indeclinable proper name", NUI="indeclinable numeral",
               LI="indeclinable letter", OI="indeclinable noun")


def parse(code):
    """Expand Robinson form tags, without inferring a sense or a syntactic role."""
    pos, *rest = code.replace("V-APS2P", "V-APS-2P").split("-")
    parts = [POS[pos]]
    if pos == "V":
        v = rest.pop(0)
        t, voice, mood = v[-3:]
        parts += [("second " if v.startswith("2") else "") + TENSE[t], VOICE[voice], MOOD[mood]]
    if rest and pos in "NATPRCDKIXQFSV" and rest[0] != "ATT":
        spec = rest.pop(0)
        if spec in SPECIAL:
            return SPECIAL[spec]
        if spec[0] in PERSON:
            parts.append(PERSON[spec[0]])
            spec = spec[1:]
            if pos == "S":
                parts.append(NUMBER[spec[0]] + " possessor,")
                spec = spec[1:]
        if spec[0] in CASE:
            parts.append(CASE[spec[0]])
            spec = spec[1:]
        parts.append(NUMBER[spec[0]])
        if len(spec) > 1:
            parts.append(GENDER[spec[1:]])
    suffix = dict(ATT="Attic", C="contracted" if pos == "V" else "comparative",
                  S="superlative", I="interrogative", N="negative", K="crasis", P="particle attached")
    return " ".join(parts + [suffix[s] for s in rest])


def token(row):
    return re.sub(r"^\W+|\W+$", "", row[1]), (row[5], int(row[4].split("&")[0]))


def dictionary(words, definitions):
    folder = package("dodson", id="dodson.nt", work="dodson", scheme="headword", kind="dictionary",
                     format="entries", title="Dodson · Greek–English", study_language=GREEK, explanation_language="en",
                     author="Jeffrey Dodson", aliases=["Koine", "New Testament", "morphology"],
                     source=DODSON, credit=LEXICON + " · " + CREDIT,
                     description="Dodson definitions for Nestle 1904 lemmas. Look up inflected forms with or without accents. Analyses show possibilities across this edition.")
    forms = defaultdict(set)
    for r in words:
        form, key = token(r)
        assert form, r
        for code in r[3].split("@@"):
            forms[key, form.lower()].add(parse(code))
    keys = sorted({key for key, _ in forms})
    ids = {key: i for i, key in enumerate(keys, 1)}
    with (folder / "entries.tsv").open("w", encoding="utf-8") as out:
        for lemma, num in keys:
            print(lemma, definitions.get(num, "No Dodson gloss for this entry.") + f" · G{num}", sep="\t", file=out)
    with (folder / "forms.tsv").open("w", encoding="utf-8") as out:
        for (key, word), analyses in sorted(forms.items()):
            print(word, ids[key], " / ".join(sorted(analyses)), sep="\t", file=out)
    (folder / "README.md").write_text(f"{LEXICON}\n{DODSON}\n\n{CREDIT}\n{NESTLE}\n", encoding="utf-8")
    print(len(keys), "headwords,", len(forms), "form links")


def main():
    raw = source("nest.csv", "3beee6abb6302f691110fe0fc949fc195593b999cf2d0e463c9b573c1bb67150")
    words = [unicodedata.normalize("NFC", s).split("\t") for s in raw[1:]]
    english = source("bsb-en.txt", "2ac3af1de52d4e68261cba91d85c320b7eadc6560e830d99e591767b8ff5ca96")
    dodson = source("dod.csv", "46951bf82c40ed35caa8557db190a828b744e305e9619d9451ea5690a90d7101")
    definitions = {int(r[0]): r[4] or r[3] for r in csv.reader(dodson[1:], delimiter="\t")}
    editions(words, english)
    dictionary(words, definitions)


if __name__ == "__main__":
    main()
