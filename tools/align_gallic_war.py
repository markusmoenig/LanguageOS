# SPDX-License-Identifier: MPL-2.0
"""Suggest passage boundaries in McDevitte without rewriting either edition.

This is a one-time, offline editorial tool. Run with --review to inspect the
least certain splits first. No dictionary or aligner is needed at read time.
"""
import argparse
from collections import defaultdict
from functools import lru_cache
from itertools import accumulate
import json
from math import inf
from pathlib import Path
import re
from zlib import crc32

DATA = Path(__file__).resolve().parents[1] / "data"
EN = DATA / "library/gallic-war.mcdevitte.losbook"
LAT = DATA / "library/gallic-war.losbook/sections.tsv"


def stem(s):
    return re.sub(r"(?:ing|ed|es|s|ly)$", "", s.lower()) if len(s) > 4 else s.lower()


def glossary():
    # Conservative content-word hints from the same local WORDS records as the Desk.
    entries = defaultdict(set)
    for line in (DATA / "words/DICTLINE.GEN").read_text().splitlines():
        if len(line) < 111 or line[110] == "|" or line[106] not in "ABCDX":
            continue
        meanings = {stem(w) for w in re.findall(r"[a-zA-Z]{4,}", line[110:])}
        for s in line[:76].lower().split():
            if len(s) >= 3 and s != "zzz":
                entries[s].update(meanings)
    return entries


WORDS = glossary()


@lru_cache(None)
def gloss(word):
    root = word.lower().replace("j", "i")
    if root.endswith("que"):
        root = root[:-3]
    for n in range(len(root), max(2, len(root) - 6), -1):
        if root[:n] in WORDS:
            return WORDS[root[:n]]
    return set()


def evidence(sections, words):
    hints = []
    for line in sections:
        latin = re.findall(r"[a-zA-Z]+", line)
        names = {word[:4].lower() for word in latin if len(word) >= 5 and word.istitle()}
        glosses = set().union(*(gloss(word) for word in latin))
        hints.append((names, glosses))
    ignored = set("that this their they there were have from which those when with into then said than being been them what these after upon such some would should himself".split())
    weights = [[] for _ in sections]
    for token in words:
        token = token.strip('".,;:!?[]()')
        values = []
        for names, meanings in hints:
            if len(token) < 4 or token.lower() in ignored:
                values.append(0)
            elif token.istitle() and token[:4].lower() in names:
                values.append(2.8)
            else:
                values.append(1.15 if stem(token) in meanings else 0)
        count = sum(value > 0 for value in values)
        for out, value in zip(weights, values):
            out.append(value / max(count, 1))
    return [list(accumulate(ws, initial=0)) for ws in weights]


def mark(token):
    last = token.rstrip('"]’)')
    if re.fullmatch(r"(?:[A-Z]|e\.g|i\.e|viz)\.", last):
        return 0
    if last.endswith((".", "?", "!")):
        return 3
    if last.endswith((";", ":")):
        return 2
    return 1 if last.endswith((",", "--")) else 0


def align(lines, words):
    # All paths partition the complete English chapter, in order.
    # Reward matching punctuation and lexical evidence. Compare character
    # counts within a chapter, allowing wider variation for short phrases.
    n, m = len(lines), len(words)
    lengths = [len(line) for line in lines]
    x = list(accumulate((len(w) + 1 for w in words), initial=0))
    ratio = x[-1] / sum(lengths)
    scores = evidence(lines, words)
    ends = [mark(word) for word in words]
    costs = [(6, 1, .4, 0), (6, 0, .2, .8), (7, 1.5, 0, .45), (9, 4, 1.9, 0)]
    # Cost of placing each section end after a given word.
    edges = []
    for i, line in enumerate(lines):
        size = lengths[i] * ratio
        spread = 2.5 * size ** .5 + .035 * size
        row = defaultdict(list)
        boundary = costs[mark(line)]
        for b in ([m] if i == n - 1 else range(i + 1, m - (n - i - 1) + 1)):
            penalty = boundary[ends[b - 1]]
            if b < m and not ends[b - 1] and words[b].lower() in ("and", "but", "that", "for", "or", "who", "when", "as", "which", "to"):
                penalty -= 2
            for a in range(b - 1, i - 1, -1):
                diff = (x[b] - x[a] - size) / spread
                if diff > 7:
                    break
                if diff < -6 or (i == 0 and a):
                    continue
                cost = .5 * diff * diff + penalty - (scores[i][b] - scores[i][a])
                row[a].append((b, cost))
        edges.append(row)
    # Best prefix and suffix at each candidate boundary. The difference
    # to the runner-up ranks places to review, not a probability.
    prefix = [{0: 0}]
    for row in edges:
        next_cost = {}
        for a, total in prefix[-1].items():
            for b, cost in row.get(a, ()):
                next_cost[b] = min(next_cost.get(b, inf), total + cost)
        prefix.append(next_cost)
    assert m in prefix[-1]
    suffix = {m: 0}
    result = []
    for i in reversed(range(n)):
        row = edges[i]
        suffix = {a: min(cost + suffix.get(b, inf) for b, cost in options)
                  for a, options in row.items()}
        choices = sorted((cost + suffix.get(a, inf), a) for a, cost in prefix[i].items())
        best, start = choices[0]
        gap = choices[1][0] - best if len(choices) > 1 else inf
        result.append((start, gap))
    return result[::-1]


# Explicit editorial corrections. A missing start shares the previous
# passage where McDevitte has rearranged parts of consecutive sections.
STARTS = {
    "1.12.6": "Thus, whether by chance",
    "1.18.2": "he inquires from him when alone",
    "1.25.4": "so that many, after",
    "1.29.3": None,  # McDevitte gives the total before the fighting strength.
    "1.48.6": "By these [foot]",
    "2.4.8": "who are reckoned the most warlike",
    "2.8.4": "and at the extremities",
    "2.11.5": "the van, because",
    "3.4.3": "But they were over-matched",
    "3.18.5": "which, when they heard",
    "3.21.2": "and a great number of them being slain",
    "3.25.2": "the horse, having gone round",
    "4.10.5": "(of whom there are some",
    "4.12.6": "When at length he fell",
    "4.20.2": "and even if the time",
    "4.27.6": "a part of whom they gave",
    "5.7.3": "because the north wind",
    "5.8.2": "he himself, with five",
    "5.8.6": "but, as Caesar afterwards",
    "5.26.2": "who, though they had met",
    "5.29.2": "as the Carnutes would",
    "5.53.7": "and were not more than eight",
    "6.2.2": "they try those more remote",
    "6.12.4": "that they brought over",
    "6.12.7": "saw that they enjoyed",
    "6.13.6": "if any one, either",
    "6.15.2": "And those of them",
    "6.17.2": "respecting these deities",
    "6.36.2": "who called his tolerance",
    "7.22.5": None,  # The tower construction is translated in a different order.
    "7.31.2": "by whose subtle pleading",
    "7.31.3": "should be provided with arms",
    "7.31.4": "At the same time, that his diminished",
    "7.38.4": "what has taken place",
    "7.49.2": "that if he should see",
    "7.54.3": "in what a state",
    "7.78.4": "weeping, they begged",
    "8.6.3": "he again draws the eleventh",
    "8.9.4": "The one of whom",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--review", action="store_true")
    args = parser.parse_args()
    latin = dict(line.split("\t", 1) for line in LAT.read_text().splitlines())
    rows = json.loads((EN / "passages.json").read_text())
    findings, output = [], []
    assert set(STARTS) <= latin.keys()
    for chapter in rows:
        keys, text = chapter["anchors"], chapter["text"]
        words = text.split(" ")
        lines = [latin[key] for key in keys]
        starts = align(lines, words)
        for i, key in enumerate(keys):
            if key not in STARTS:
                continue
            phrase = STARTS[key]
            if phrase is None:
                starts[i] = starts[i - 1]
            else:
                assert text.count(phrase) == 1, (key, phrase)
                pos = text.index(phrase)
                assert text[pos - 1] == " ", key
                starts[i] = text[:pos].count(" "), inf
        assert starts[0][0] == 0
        for i in range(1, len(starts)):
            if STARTS.get(keys[i], "") is not None:
                assert starts[i][0] > starts[i - 1][0], keys[i]
        offsets = list(accumulate((len(w.encode()) + 1 for w in words), initial=0))
        for i, (at, gap) in enumerate(starts):
            if i:
                findings.append((gap, keys[i], mark(words[at - 1]), " ".join(lines[i].split()[:5]),
                                 " ".join(words[max(0, at-3):at]) + " | " + " ".join(words[at:at+7])))
        checksum = crc32("\0".join([*keys, text]).encode())
        output.append("\t".join([chapter["address"], "%08x" % checksum] +
                                [str(offsets[at]) for at, _ in starts]))
    if args.review:
        for gap, key, punc, la, en in sorted(findings):
            print(f"{gap:.1f}\t{key}\t{punc}\t{la}\t{en}")
    else:
        (EN / "alignment.tsv").write_text("\n".join(output) + "\n")


if __name__ == "__main__":
    main()
