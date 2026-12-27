# SPDX-License-Identifier: MPL-2.0
"""Layout index for the pinned transcription, before paragraph reflow.

Line numbers here are editorial references to pg18251.txt. Only source byte
ranges and presentation data are shipped to the reader.
"""
from itertools import combinations, groupby
from statistics import median
import re


class Transcription:
    def __init__(self, rows, offsets, lines):
        self.lines = lines
        self.source = "\n\n".join(rows.values()).encode()
        self.starts = set(offsets.values())
        self.words = {}
        pos = 0
        for i in range(32, len(lines)):
            words = []
            for token in re.finditer(r"\S+", lines[i]):
                value = token[0].replace("_", "").replace("#", "").encode()
                if not value:
                    continue
                while self.source[pos:pos+1] in (b"\n", b" "):
                    pos += 1
                assert self.source.startswith(value, pos), (i, token[0])
                words.append((token.start(), token.end(), pos, pos+len(value)))
                pos += len(value)
            if words:
                self.words[i] = words
        assert pos == len(self.source)

    def bounds(self, start, end):
        a, b = self.words[start][0][2], self.words[end][-1][-1]
        assert a in self.starts and (b+2 in self.starts or b == len(self.source)), (start,end)
        return [a,b]

    def part(self, n, a=0, b=None):
        # Source spaces inside a field are compacted by the edition importer.
        def offset(col):
            assert any(item[0]<=col<item[1] for item in self.words[n]), (n,col,self.lines[n])
            i, _, base, _ = next(item for item in self.words[n] if item[0] <= col < item[1])
            return base + len(self.lines[n][i:col].replace("_","").replace("#","").encode())
        line = self.lines[n]
        t = line[a:b].strip("_# ")
        assert t, (n, a, b)
        left = line.index(t,a)
        right = left+len(t)
        return [offset(left), offset(right-1)+len(t[-1].replace("_","").encode())]

    def find(self, n, value, occurrence=0):
        a = [m.start() for m in re.finditer(re.escape(value), self.lines[n])][occurrence]
        return self.part(n,a,a+len(value))


def figure(src, first, last, labels, lines, arrows=()):
    return dict(span=src.bounds(first,last),weights=[1],
                rows=[dict(cells=[[1, parts]]) for _,_,_,parts in labels],
                drawing=dict(labels=[row[:3] for row in labels], lines=lines, arrows=arrows))


def diagrams(src):
    f = src.find
    # Direction relative to a place. The first arrow leaves the near edge,
    # the second starts inside the box and the third goes down from it.
    for n in (4237,19505):
        yield figure(src,n-1 if n==4237 else n,n+7,
                     [(187,165,346,[f(n,"ā"),f(n,"or"),f(n,"ab")]),
                      (812,165,345,[f(n,"ē"),f(n,"or",1),f(n,"ex")]),
                      (500,480,240,[f(n+2,"Place")]),(605,815,150,[f(n+5,"dē")])],
                     [[360,100,640,100],[360,640,640,640],[360,100,360,640],[640,100,640,640]],
                     [[350,305,45,305],[505,305,955,305],[500,645,500,950]])
    for n in (6835,19514):
        labels=[(114,350,215,[f(n+1,"SPEAKER")])]
        arrows=[]
        for i,name in enumerate(("hic","iste","ille")):
            x=350+i*245
            labels.append((x,165,230,[f(n,name)]))
            arrows.append([x-118,350,x+108,350])
        for j in (2,3):
            parts=list(re.finditer(r"[^\s{}|][^{}|]*?(?= {2,}|[{}|]|$)",src.lines[n+j]))
            assert len(parts)==3
            for i,m in enumerate(parts):
                labels.append((350+245*i,550 if j==2 else 830,238,[src.part(n+j,*m.span())]))
        yield figure(src,n,n+3,labels,[],arrows)
    # The predicate branches into a verb and a direct object.
    yield figure(src,961,964,[
        (155,130,285,[f(961,"SUBJECT")]),(635,130,645,[f(961,"PREDICATE")]),
        (155,550,285,[f(963,"The boy")]),(450,550,248,[f(963,"hit")]),
        (790,550,396,[f(963,"the ball")]),(450,820,248,[f(964,"(verb)")]),
        (790,820,396,[f(964,"(direct object)")])],
        [[155,240,155,420],[635,240,635,315],[450,315,790,315],[450,315,450,420],[790,315,790,420]])
    # The review's nested braces encode a hierarchy, not punctuation.
    yield figure(src,14432,14444,[
        (500,55,900,[f(14436,"THE THIRD"),f(14437,"DECLENSION")]),
        (155,240,287,[f(14433,"GENDER"),f(14434,"ENDINGS")]),
        (510,240,340,[f(14438,"CASE"),f(14439,"TERMINATIONS")]),
        (850,240,278,[f(14444,"IRREGULAR NOUNS")]),
        (155,520,287,[f(14432,"Masculine"),f(14433,"Feminine"),f(14434,"Neuter")]),
        (470,495,305,[f(14436,"I. CONSONANT"),f(14437,"STEMS")]),
        (805,495,315,[f(14441,"II. _I_-STEMS")]),
        (470,810,305,[f(14436,"_a_. Masc. and fem."),f(14437,"_b_. Neuters")]),
        (805,810,315,[f(14441,"_a_. Masc. and fem."),f(14442,"_b_. Neuters")])],
        [[500,110,500,140],[155,140,850,140],[155,140,155,165],[510,140,510,165],[850,140,850,165],
         [155,310,155,375],[510,310,510,370],[470,370,805,370],[470,370,470,400],[805,370,805,400],
         [470,590,470,670],[805,590,805,670]])


def blocks(src):
    # The introduction and the alphabetical dictionaries are running prose.
    # The final transcription notes repeat both original diagrams.
    for _,items in groupby(range(550,14943),lambda i:bool(src.lines[i].strip())):
        block=list(items)
        a,b=block[0],block[-1]
        if not src.lines[a].strip() or a in (961,1153,1637,2153,3696,4235,6540,6835,6977,7064,7362,8185,14432):
            continue
        if src.lines[a].strip().startswith("* "):
            continue
        if any(re.search(r"\S  +\S|[{}|]",src.lines[n]) for n in block) or sum(
            bool(re.match(r"  _(?:Nom|Acc|Gen|Dat|Abl|Voc)\._ ",src.lines[n])) for n in block
        ) >= 2:
            yield a,b


def fields(src, n):
    # Retain original character columns until after the stops have been found.
    line = src.lines[n]
    label = re.match(r"\s*_(?:Nom|Acc|Gen|Dat|Abl|Voc|[123]\w* Pers)\._ ", line)
    if label:
        cut = label.end()-2
        line = line[:cut]+" "+line[cut+1:]
    if 2997 <= n <= 2999:
        # No padding between the English pronouns and the endings.
        spans = [(2,13), (14,30), (30,40), (40,47), (47,len(line))]
    elif 3009<=n<=3023 and label:
        spans = [(2,13), (14,46), (46,len(line))]
    else:
        spans = [m.span() for m in re.finditer(r"[^\s{}|][^{}|]*?(?= {2,}|[{}|]|$)", line)]
    return [(a, src.part(n,a,b)) for a,b in spans if line[a:b].strip("_ ")]


def grouped(src, start, end):
    # Each pronunciation example spans one or more lines. The example
    # column starts at character 36 even when the explanation wraps.
    if start in (584,610,628):
        rows = []
        for n in range(start,end+1):
            line = src.lines[n]
            if not line.strip():
                continue
            if line[2] != " ":
                pair = [[1,[]],[1,[]]]
                rows.append({"header" if n==start else "cells":pair})
            for col, (a,b) in enumerate(((0,36),(36,None))):
                if line[a:b].strip():
                    pair[col][1].append(src.part(n,a,b))
        return [3,2],rows

    if start in (2835,2848):
        rows = [dict(header=[[2,[src.part(start)]]])]
        for n in range(start+1,end+1):
            if src.lines[n].startswith("  _"):
                case, phrase = fields(src,n)
                rows.append(dict(cells=[[1,[case[1]]],[1,[phrase[1]]]]))
            else:
                rows[-1]["cells"][1][1].append(src.part(n))
        return [1,6],rows

    # Braces join alternatives to a shared expression. Read each branch
    # vertically so the common phrase remains beside the entire group.
    if start in (7937,8209,8213,8219,8223,8430,8437,9411,9415,9419,9437,9442,
                 9738,9743,9989,10001,7989,8158):
        cells = []
        for n in range(start,end+1):
            line = src.lines[n]
            cuts = [-1]+[m.start() for m in re.finditer("[{}]",line)]+[len(line)]
            if start in (7989,8158):
                cuts.insert(2,21)
            for i,(left,right) in enumerate(zip(cuts,cuts[1:])):
                if len(cells)<=i:
                    cells.append([1,[]])
                if line[left+1:right].strip():
                    cells[i][1].append(src.part(n,left+1,right))
        cells=[cell for cell in cells if cell[1]]
        return [1]*len(cells),[dict(cells=cells)]


def unboxed(src, start, end):
    records = []
    for n in range(start,end+1):
        cells = fields(src,n)
        if cells:
            records.append((cells, src.lines[n].isupper()))
    # Align short rows with the nearest ordered subset of the full rows'
    # tab stops. A heading may cover several of the columns below it.
    count = max(len(cells) for cells,_ in records)
    full = [cells for cells,_ in records if len(cells)==count]
    stops = [median(col for col,_ in items) for items in zip(*full)]
    weights = [1]*count
    rows = []
    for cells,heading in records:
        if len(cells)==1 and heading:
            indices = (0,)
        else:
            indices = min(combinations(range(count),len(cells)),
                          key=lambda idx: sum(abs(x-stops[i]) for (x,_),i in zip(cells,idx)))
        parts = []
        if indices[0]:
            parts.append([indices[0],[]])
        for (_,span),i,j in zip(cells,indices,indices[1:]+(count,)):
            parts.append([j-i,[span]])
            weights[i] = max(weights[i],len(src.source[slice(*span)].decode())//(j-i))
        rows.append({"header" if heading else "cells":parts})
    # No prose, accents, punctuation or forms may disappear in conversion.
    span = src.bounds(start,end)
    def compact(data):
        return re.sub(rb"[\s|{}]", b"", data)

    joined = b"".join(src.source[a:b] for cells,_ in records for _,(a,b) in cells)
    assert compact(joined)==compact(src.source[slice(*span)]), (start,end)
    custom = grouped(src,start,end)
    if custom:
        weights,rows = custom
    # The headings are centered over each pair of noun and ending columns.
    if start==1780:
        left,right=records[0][0]
        rows[0] = dict(header=[[3,[left[1]]],[1,[right[1]]]])
    if start==1945:
        left,right=records[0][0]
        rows[0] = dict(header=[[1,[]],[2,[left[1]]],[2,[right[1]]]])
    # In the perfect passive the participle is shared by three auxiliary
    # verbs. Each brace marks a column even where the participle is omitted.
    if 12649<=start<=13030 and count==6 and src.lines[end].count("{")==2:
        groups=[[] for _ in stops]
        for n in range(end-2,end+1):
            fields_in_row=fields(src,n)
            assert src.lines[n].count("{")==2
            for col,part in fields_in_row:
                index=min(range(count),key=lambda i: abs(stops[i]-col))
                groups[index].append(part)
        assert all(groups),start
        rows[-3:]=[dict(cells=[[1,g] for g in groups])]
    # Check the finished index, including reordered brace groups.
    fragments=sorted(part for row in rows for _,cell in next(iter(row.values())) for part in cell)
    assert compact(b"".join(src.source[a:b] for a,b in fragments))==compact(joined),start
    return dict(span=span,weights=weights,rows=rows)


def layouts(rows,offsets,lines):
    src = Transcription(rows,offsets,lines)
    yield from diagrams(src)
    groups = iter(blocks(src))
    previous = None
    last = 0
    for a,b in groups:
        if a in (584,610,628,3502,4739,8005,9729):
            following,end = next(groups)
            assert following==b+2,(a,b,following)
            b=end
        table=unboxed(src,a,b)
        # Measure singular and plural together. Retain the original ranges
        # inside the combined grid, including any intervening paragraph break.
        if (previous and lines[a].strip()=="PLURAL" and a==last+2
                and len(table["weights"])==len(previous["weights"])):
            previous["span"][1]=table["span"][1]
            previous["rows"].extend(table["rows"])
            previous["weights"]=list(map(max,previous["weights"],table["weights"]))
        else:
            if previous:
                yield previous
            previous=table
        last=b
    if previous:
        yield previous
