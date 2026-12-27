# SPDX-License-Identifier: MPL-2.0
"""Index the static readings in Jeff Rydberg-Cox's teaching edition of White."""
import re
from collections import defaultdict
import unicodedata

from classics import SectionBook
from classics import GREEK, clean, dump, flat, package, page, sections

SITE = "https://daedalus.umkc.edu/FirstGreekBook/"
SCAN = "https://archive.org/details/firstgreekbook00whituoft"


def layout(width, height, gap, *columns):
    def pane(name, weight):
        widget = name if name in ("reader", "notebook") else dict(tool=name)
        return dict(widget=widget, weight=weight)
    return dict(min_width=width, min_height=height, gap=gap, columns=[
        dict(weight=w, rows=[pane(*row) for row in rows]) for w, *rows in columns])


def desk():
    return dict(name="White · Greek", notebook="The First Greek Book", start="1.1.1", layouts=[
        layout(1140, 670, 14, (39, ("reader", 66), ("notebook", 34)),
               (32, ("dictionary", 37), ("grammar", 63)), (29, ("script", 1))),
        layout(1140, 610, 12, (39, ("reader", 1)), (32, ("dictionary", 41), ("grammar", 59)),
               (29, ("script", 1))),
        layout(860, 610, 12, (54, ("reader", 1)), (46, ("script", 65), ("dictionary", 35)))])


def content(key):
    return page(key).get_element_by_id("content")


def cells(table):
    for tr in table.xpath("./tr|./thead/tr|./tbody/tr|./tfoot/tr"):
        fields = tr.xpath("./td|./th")
        values = [flat(cell) for cell in fields]
        if any(values):
            yield bool(tr.find("th") is not None), values


def lookup_key(head):
    text = head.lstrip("†‡* ").split(",")[0].split("(")[0].strip()
    return re.sub(r"^(?:ὁ|ἡ|τό|τὸ|τά|τὰ|οἱ|αἱ) ", "", text).strip(" .;")


def normalized(key):
    return "".join(c for c in unicodedata.normalize("NFD", key.lower()) if not unicodedata.combining(c) and c != "-")


class Book(SectionBook):
    def __init__(self):
        super().__init__()
        self.topics = defaultdict(list)
        self.entries = []
        self.listings = {}

    def topic(self, role, title, rows, label=None):
        if rows:
            self.topics[role].append(dict(label=label or f"§ {self.n}", title=title, rows=rows))

    def lesson(self, n, doc):
        self.chapter(n)
        title = flat(doc.find("h1")).replace("Dipthongs", "Diphthongs")
        role = "grammar"
        groups = defaultdict(list)
        # The transcription has several unclosed table tags. Nested tables
        # and their following headings are siblings in the printed edition.
        for x in doc.xpath("./*|.//table/table|.//table/p|.//table/h1|.//table/h2"):
            if x.tag not in ("h1", "h2", "h3", "p", "ol", "ul", "table", "blockquote", "pre"):
                continue
            s = flat(x)
            if not s:
                continue
            if re.match(r"REVIEW AND PRACTICE", s, re.I):
                break
            if n == 1 and s.startswith("1. The Greek Alphabet"):
                s = "1. The Greek Alphabet has twenty-four letters."  # White, p. 1
            if x.tag == "h1":
                self.row(s.replace("Dipthongs", "Diphthongs"), True)
                continue
            if n <= 80 and x.tag == "h2":
                if "VOCABULARY" in s.upper():
                    role = "vocabulary"
                elif re.search(r"READ ALOUD|PRONUNCIATION PRACTICE|READING LESSON|EXERCISE", s, re.I):
                    role = "exercises"
            if x.tag == "table":
                lines = list(cells(x))
                if not lines:
                    continue
                if n == 1 and not self.tables:
                    # The printed chart on p. 1 separates the two forms of sigma.
                    # Keep the stated pronunciation examples for gamma and upsilon.
                    assert len(lines) == 25 and lines[18][1][0] == "Σ, σ, ς"
                    lines[3][1][1] = "go or sing (10)"
                    lines[20][1][1] = "French u, German ü"
                    addresses = self.add_table(lines, [23, 46, 31])
                    self.topic("script", "The Greek Alphabet", addresses, "Α–Ω")
                elif role == "vocabulary" and all(len(v) == 2 and all(v) for _, v in lines):
                    for _, (head, meaning) in lines:
                        start = self.offset
                        addr = self.row(head + " " + meaning)
                        split = start + len(head.encode())
                        self.bold.append([start, split])
                        key = lookup_key(head)
                        if key:
                            self.listings.setdefault(normalized(key), dict(keys=[key], listed=addr,
                                                     span=[start, split, self.offset-2]))
                        groups[role].append(addr)
                    continue
                else:
                    weights = [4, 6] if role == "vocabulary" and max(len(v) for _, v in lines) == 2 else None
                    addresses = self.add_table(lines, weights)
            elif x.tag in ("ol", "ul"):
                addresses = [self.row(flat(li)) for li in x.findall("li") if flat(li)]
            else:
                if s == "Dipthongs":
                    s = "Diphthongs"
                addresses = [self.row(s, x.tag.startswith("h") or x.get("class") == "strong")]
            groups[role].extend(addresses)
        for kind, addresses in groups.items():
            self.topic(kind, re.sub(r"^LESSON [0-9IVXL]+[.:]?\s*", "", title, flags=re.I) or title,
                       addresses, f"Lesson {n}" if n <= 80 else "Appendix")
        if n == 2:
            self.topic("script", title, groups["grammar"], "2")

    def glossary(self):
        self.chapter(82)
        doc = content("jww-vocab.html")
        self.row(flat(doc.find("h1")), True)
        for table in doc.findall("table"):
            for header, values in cells(table):
                if header:
                    self.row(" ".join(values), True)
                    continue
                # An empty definition for ἁλώσομαι stays visible in the Reader.
                if values == ["ἁλώσομαι,", ""]:
                    self.row(values[0])
                    continue
                assert len(values) == 2 and all(values), values
                head, meaning = values
                start = self.offset
                self.row(head + " " + meaning)
                split = start + len(head.encode())
                self.bold.append([start, split])
                key = lookup_key(head)
                assert key, head
                rec = dict(keys=[key], span=[start, split, self.offset-2])
                match = self.listings.pop(normalized(key), None)
                if match:
                    rec["listed"] = match["listed"]
                    if key != match["keys"][0]:
                        rec["keys"].extend(match["keys"])
                self.entries.append(rec)
        self.entries = sorted([*self.listings.values(), *self.entries], key=lambda e: e["span"][0])

    def save(self):
        title = "The First Greek Book"
        path = package("white", id="white.first.umkc", work="white.first", title=title,
                       version="1.0.2", study_language=GREEK, explanation_language="en",
                       author="John Williams White", editor="Jeff Rydberg-Cox", scheme="white.lesson.paragraph",
                       edition="1896 · UMKC digital tutorial", citation="White", parts=[dict(number=1, label="Lesson")],
                       aliases=["Ancient Greek", "Classical Greek", "Attic", "Xenophon", "Anabasis", "starter", "beginner"],
                       credit="Jeff Rydberg-Cox · University of Missouri–Kansas City · CC BY-NC-SA 4.0",
                       license="CC BY-NC-SA 4.0", rights_holder="Jeff Rydberg-Cox · UMKC", source=SITE,
                       provenance=f"""Teaching edition based on [White’s 1896 book]({SCAN}). [Acknowledgments]({SITE}acknowledgments.html).
The 80 lessons, morphology appendix and general vocabulary follow the static UMKC text. Interactive drills, site navigation and scripts are excluded. This digital adaptation differs from the printed book, including its treatment of English-to-Greek exercises. Paragraph numbers are local to this edition. The tables have been reflowed and the alphabet examples checked against p. 1.

[Attribution–NonCommercial–ShareAlike 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)""")
        resources = [dict(role="dictionary", study_language=GREEK, explanation_language="en", title="White · Greek–English",
                          entries=self.entries, follow_lesson=False)]
        for role, name in (("script", "Alphabet"), ("grammar", "Grammar"), ("vocabulary", "Vocabulary"),
                           ("exercises", "Exercises")):
            resources.append(dict(role=role, title="White · "+name, follow_lesson=role != "script",
                                  topics=self.topics[role]))
        sections(path, self.rows)
        dump(path / "styles.json", dict(schema=3, bold=self.bold, tables=self.tables))
        dump(path / "publication.json", dict(schema=3, lessons=1, word_joiners="‑-", desk=desk(), resources=resources))
        print("White", len(self.entries), len(self.tables), {k:len(v) for k,v in self.topics.items()})


def build():
    book = Book()
    for n in range(1,81):
        book.lesson(n, content(f"classics/white-{n}.html"))
    book.lesson(81, content("jww-app.html"))
    book.glossary()
    book.save()


if __name__ == "__main__":
    build()
