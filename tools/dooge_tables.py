# SPDX-License-Identifier: MPL-2.0
"""Index the boxed tables in the pinned D’Ooge transcription.

Each cell is a list of UTF-8 source fragments. Reading down a printed
column joins fragments that are far apart in the plain-text file.
"""
import re


def tables(rows, offsets, lines):
    result = []

    def grid(address, first, last, weights):
        source = rows[address]
        pos = 0
        base = offsets[address]
        data = {}
        for n in range(first, last + 1):
            line = " ".join(lines[n].replace("_", "").split())
            assert source.startswith(line, pos), (address, n, line)
            fields = []
            for m in re.finditer(r"[^|+]+", line):
                text = m[0].strip()
                if not text or set(text) == {"-"}:
                    fields.append([])
                    continue
                at = pos + m.start() + len(m[0]) - len(m[0].lstrip())
                text = text.removesuffix("--")
                start = base + len(source[:at].encode())
                fields.append([[start, start + len(text.encode())]])
            data[n] = fields
            pos += len(line) + 1
        assert pos == len(source) + 1
        layout = []
        result.append(dict(span=[base, base + len(source.encode())], weights=weights, rows=layout))

        def cell(column, start, end=None):
            return [part for i in range(start, (end or start) + 1) for part in data[i][column]]

        def row(start, end, columns, header=False):
            cells = [cell(j, start, end) for j in columns]
            layout.append({"header" if header else "cells": cells})
        return layout, row, cell

    layout, row, cell = grid("3.3.18", 1153, 1182, [15, 27, 29, 29])
    layout.append(dict(band=["English cases", "Latin cases"]))
    row(1155, 1157, range(1, 5), True)
    for name, start in [("Singular", 1159), ("Plural", 1171)]:
        layout.append(dict(band=[name]))
        for n in range(start, start + 11, 4):
            row(n, n + 2, range(1, 5))

    layout, row, cell = grid("3.7.18", 1637, 1675, [14, 25, 26, 35])
    row(1638, 1639, range(4), True)
    for name, start, end in [("Singular", 1643, 1659), ("Plural", 1663, 1674)]:
        layout.append(dict(band=[name]))
        starts = [n for n in range(start, end + 1) if cell(0, n)]
        assert len(starts) == 5
        for a, b in zip(starts, starts[1:] + [end + 1]):
            row(a, b - 1, range(4))

    layout, row, cell = grid("3.63.16", 8185, 8200, [35, 34, 31])
    layout.append(dict(band=["Dependent verbs in the subjunctive"]))
    layout.append(dict(header=[cell(1, 8186, 8188), cell(2, 8188, 8189), cell(3, 8188)]))
    for name, start in [("Primary", 8191), ("Secondary", 8196)]:
        layout.append(dict(band=[name]))
        row(start, start + 2, range(1, 4))
    from dooge_layout import layouts
    for table in result:
        for row in table["rows"]:
            for key in ("header","cells"):
                if key in row:
                    row[key] = [[1, field] for field in row[key]]
    result.extend(layouts(rows, offsets, lines))
    return sorted(result,key=lambda table:table["span"][0])
