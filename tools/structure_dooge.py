# SPDX-License-Identifier: MPL-2.0
"""Build a source index for the pinned 1911 Latin for Beginners transcription."""
import bisect
import json
import re
import unicodedata


def key(word):
    return "".join(c for c in unicodedata.normalize("NFD", word.lower())
                   if c.isalpha() or c == " ").replace("j", "i")


def vocabulary(lines, rows, offsets, part, start, end, lessons):
    # Indentation distinguishes a continuation (including bold examples) from
    # a new headword. Reconcile each entry against the actual Reader bytes.
    raw = lines[start:end]
    starts = [i for i, line in enumerate(raw)
              if re.match(r"^\(?«|^_garland_|^[A-Z]$", line)]
    first = offsets[f"6.{part}.1"]
    text = "\n\n".join(line for addr, line in rows.items() if addr.startswith(f"6.{part}."))
    flat = text.replace("\n\n", " ")
    encoded = flat.encode()
    breaks = [m.start() for m in re.finditer(b"\n\n", text.encode())]
    # The compacted separator is one byte shorter for each preceding paragraph.
    breaks = [n - i for i, n in enumerate(breaks)]
    def original(n):
        return first + n + bisect.bisect_left(breaks, n)
    items = []
    cursor = 0
    for i, stop in zip(starts, starts[1:] + [len(raw)]):
        if len(raw[i]) == 1:
            continue
        entry = " ".join(" ".join(raw[i:stop]).replace("_", "").replace("#", "").split())
        loc = encoded.index(entry.encode(), cursor)
        cursor = loc + len(entry.encode())
        head = re.match(r"^\(?«([^»]+)»\)?(?: or «([^»]+)»)?", entry)
        word = head[1] if head else "garland"
        split = head.end() if head else len(word)
        keys = [word.split(",")[0].split(" (")[0].strip()]
        if head and head[2]:
            keys.append(head[2])
        if word == "a, an":
            keys.append("an")
        # The paired forms printed in §§26–34, and the copula in the
        # Lesson IV word list. These are lookup keys, never new definitions.
        if part == 2:
            forms = {
                "amo": ["amat", "amant"], "laboro": ["laborat", "laborant"],
                "nuntio": ["nuntiat", "nuntiant"], "porto": ["portat", "portant"],
                "pugno": ["pugnat", "pugnant"], "sum": ["est", "sunt"],
            }
            lemma = key(keys[0])
            keys.extend(forms.get(lemma, []))
            if lessons.get(lemma, "").startswith("3.2.") and lemma.endswith("a"):
                keys.extend(lemma + s for s in ("e", "m", "rum", "s"))

        keys = list(dict.fromkeys(keys))
        item = dict(keys=keys, span=[original(loc), original(loc+len(entry[:split].encode())),
                                    original(cursor)])
        if part == 2 and key(keys[0]) in lessons:
            item["listed"] = lessons[key(keys[0])]
        assert head or entry.startswith("garland,")
        assert text.encode()[item["span"][0]-first:item["span"][2]-first].decode().replace("\n\n", " ") == entry
        items.append(item)
    assert len(items) > 700
    return items


def typography(rows):
    """Interpret this transcription's conventions once, at import time."""
    opening, closing = "«".encode(), "»".encode()
    bold = []
    depth = pos = 0
    for address, row in rows.items():
        data = row.encode()
        for match in re.finditer(opening + b"|" + closing, data):
            at = pos + match.start()
            if match.group() == opening:
                if not depth:
                    start = at + len(opening)
                depth += 1
            elif depth:
                depth -= 1
                if not depth:
                    bold.append([start, at])
            else:
                # Stray closers in the source, with no preceding opener.
                assert address in ("3.33.23", "5.3.838")
        if address == "3.74.19":
            # The two-column dialogue continues with a new opener on the next row.
            assert depth == 1
            bold.append([start, pos + len(data)])
            depth = 0
        pos += len(data) + 2
    assert not depth
    return dict(schema=3, markers=["«", "»"], bold=bold)


def build(root, lines):
    rows = dict(line.split("\t", 1) for line in (root / "sections.tsv").read_text().splitlines())

    offsets = {}
    pos = 0
    for addr, text in rows.items():
        offsets[addr] = pos
        pos += len(text.encode()) + 2
    from dooge_tables import tables
    styles = typography(rows)
    styles["tables"] = tables(rows, offsets, lines)
    (root / "styles.json").write_text(json.dumps(styles, separators=(",", ":"))+"\n")
    grammar, commentary, exercises, vocabulary_lists = [], [], [], []
    listed = {}
    for lesson in range(1, 80):
        addresses = [a for a in rows if a.startswith(f"3.{lesson}.")]
        heading = "Lesson " + rows[addresses[0]].split()[1]
        notes, practice, words = [], [], []
        note = False
        sections = []
        for i, a in enumerate(addresses):
            text = rows[a]
            if note or text.startswith("[Footnote "):
                notes.append(a)
                note = not text.endswith("]")
            if m := re.match(r"«(\d+)\.»\s*(.*)", text):
                sections.append((i, int(m[1]), m[2]))
        assert not note and sections
        if lesson == 2:
            words = addresses[10:23] + [addresses[33]]
        elif "[Special Vocabulary]" in [rows[a] for a in addresses]:
            words = [a for a in addresses[2:sections[0][0]]
                     if a not in notes and not rows[a].startswith("[")]
        for a in words:
            text = rows[a]
            m = re.match(r"«?([a-zA-ZāēīōūĀĒĪŌŪ´-]+)»?,", text)
            if m:
                listed.setdefault(key(m[1]), a)
        for (i, number, title), stop in zip(sections, [s[0] for s in sections[1:]] + [len(addresses)]):
            body = [a for a in addresses[i:stop] if a not in notes and not rows[a].startswith("[Illustration")]
            if re.match("EXERCISE|DIALOGUE|CONVERSATION", title) or number in (22, 193, 200, 240):
                practice.extend(body)
            if re.match("EXERCISE|DIALOGUE|CONVERSATION", title):
                continue
            m = re.match(r"(?:RULE\. )?«([^»]+)»", title)
            name = m[1].rstrip(".") if m else " ".join(title.split()[:8]) + "…"
            grammar.append(dict(label=f"§{number}", title=name or heading, rows=body))
        for items, content, title in [(commentary, notes, "Footnotes"), (exercises, practice, "Practice"),
                                      (vocabulary_lists, words, "Vocabulary")]:
            if content:
                items.append(dict(label=heading, title=f"{heading} · {title}", rows=content))
    assert len(exercises) == 79
    for lemma in ["amo", "laboro", "nuntio", "porto", "pugno"]:
        listed[lemma] = "3.2.34"
    listed["sum"] = "3.4.12"
    assert "«est»" in rows[listed["sum"]]
    def guide(role, title, items):
        return dict(role=role, title="D’Ooge · " + title, topics=items)
    resources = [
        dict(role="dictionary", title="D’Ooge · Latin–English", study_language="la", explanation_language="en",
             entries=vocabulary(lines, rows, offsets, 2, 15960, 18076, listed)),
        dict(role="reverse", title="D’Ooge · English–Latin", study_language="en", explanation_language="la",
             entries=vocabulary(lines, rows, offsets, 3, 18076, 18976, {})),
        guide("grammar", "Grammar", grammar), guide("exercises", "Exercises", exercises),
        guide("commentary", "Footnotes", commentary), guide("vocabulary", "Lesson words", vocabulary_lists)]
    print([(r["role"], len(r.get("entries", r.get("topics")))) for r in resources])
    for item in resources:
        item["follow_lesson"] = "topics" in item

    def column(weight, *panes):
        return dict(weight=weight, rows=[
            dict(widget=name if name in ("reader", "notebook") else {"tool": name}, weight=size)
            for name, size in panes])

    reading = column(38, ("reader", 64), ("notebook", 36))
    study = column(31, ("dictionary", 34), ("grammar", 66))
    practice = column(31, ("exercises", 66), ("commentary", 34))
    desk = dict(name="Latin for Beginners", start="3.1.1", notebook="Latin for Beginners", layouts=[
        dict(min_width=1501, min_height=690, gap=24, columns=[reading, study, practice]),
        dict(min_width=1160, min_height=660, gap=14, columns=[reading, study, practice]),
        dict(min_width=0, min_height=660, gap=14, columns=[reading, study]),
        dict(min_width=0, min_height=0, gap=14, columns=[column(32, ("reader", 1)), study]),
    ])
    spec = dict(schema=3, lessons=3, word_joiners="-´", desk=desk, resources=resources)
    (root / "publication.json").write_text(json.dumps(spec, ensure_ascii=False, indent=1)+"\n")
