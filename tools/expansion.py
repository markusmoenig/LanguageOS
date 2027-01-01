# SPDX-License-Identifier: MPL-2.0
"""Build private, source-pinned review packages. Never signs or publishes."""
from collections import defaultdict
import hashlib
import html as entities
import json
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZIP_DEFLATED

from lxml import etree, html
from classics import ROOT, SectionBook, clean, flat, PERSEUS
from classics import xml as original_xml
from import_antiquity import render, verse, prose_rows, number

CACHE = ROOT / ".local/expansion"
LOCK = json.loads(Path(__file__).with_name("expansion-sources.json").read_text())
BYSA = "CC BY-SA 4.0"
PD = "Public domain"
USED = set()
REPORT = []


def source(key):
    rec = LOCK[key]
    path = CACHE / key
    if not path.exists() and "--fetch" in sys.argv:
        path.parent.mkdir(exist_ok=True, parents=True)
        subprocess.run(["curl", "-fsSL", "--retry", "2", rec["url"], "-o", path], check=True)
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != rec["sha256"]:
        raise ValueError("Review source changes before importing " + key)
    USED.add(key)
    return data.decode("utf-8-sig")


def page(key):
    return html.fromstring(source(key))


def xml(key):
    root = etree.fromstring(source(key).encode(), etree.XMLParser(resolve_entities=False, no_network=True))
    for t in root.iter():
        if isinstance(t.tag, str):
            t.tag = etree.QName(t).localname
    return root


def metadata(key, title, author, lang, sources, holder, license, **extra):
    return dict(schema=2, id=key, version="1.0.0", work=key, distribution="community",
                kind="book", format="sections", scheme="division.paragraph", dependencies=[],
                title=title, author=author, study_language=lang, rights_holder=holder,
                license=license, source=LOCK[sources[0]]["url"], credit=f"{author} · {holder} · {license}") | extra


def encode(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")) + "\n"


def emit(m, keys, content, note, **files):
    assert content and all(k in USED for k in keys)
    name = m["id"]
    path = OUT / (name + ".losbook")
    path.mkdir()
    links = "\n".join(LOCK[k]["url"] + "  \nSHA-256 " + LOCK[k]["sha256"] for k in keys)
    cc = re.fullmatch(r"CC (BY[\w-]*) 4.0", m["license"])
    if cc:
        links += "\nhttps://creativecommons.org/licenses/" + cc[1].lower() + "/4.0/"
    files.update({"manifest.json": encode(m), "README.md":
        "# " + m["title"] + "\n\n" + m["credit"] + "\n\n" + note + "\n\n" + links + "\n"})
    if m["format"] in ("sections", "entries"):
        assert all(a and b.strip() and not set("\n\r\t").intersection(a+b) for a, b in content)
        files[m["format"]+".tsv"] = "".join(a+"\t"+b+"\n" for a,b in content)
    else:
        files[m["format"]+".json"] = encode(content)
    for k,v in files.items():
        (path/k).write_text(v)
    REPORT.append((name, m["study_language"], m["kind"], m["title"], len(content)))


def reference(m, keys, entries, note, kind="dictionary"):
    if kind == "dictionary":
        m.update(kind=kind, format="entries", scheme="headword")
    else:
        m.update(kind=kind, format="topics", scheme="topic")
        entries = [dict(label=str(i), title=t, body=b) for i,(t,b) in enumerate(entries,1)]
    emit(m, keys, entries, note)


def sections(key):
    body = xml(key).find(".//body")
    groups = defaultdict(list)
    for div in body.xpath('.//div[not(div)]'):
        n = div.get("n")
        if n == "argument":
            continue
        parent = div.getparent()
        book = int(parent.get("n")) if parent.get("subtype") in ("book", "speech") else 1
        address = f"{book}.{int(n)}"
        parts = [clean(render(n)) for n in div if n.tag in ("p","head")]
        assert clean(" ".join(parts)) == clean(render(div)), (key, address)
        groups[address].extend(x for x in parts if x)
    return groups


def classics():
    def meta(key, title, author):
        ident = LOCK[key]["url"].split("/")[-1][:-4]
        return metadata(ident, title, author, "grc" if key.startswith("tlg") else "la",
                        [key], "Trustees of Tufts University", BYSA, work=ident.split(".perseus")[0],
                        credit=PERSEUS+" · "+BYSA, scheme="classics.division.passage")
    note = ("Perseus Digital Library · http://www.perseus.tufts.edu/\n"
            "TEI reflowed by source divisions. Editorial notes, introductory arguments and "
            "variant readings omitted. Parallel passages follow common division numbers.")
    for key in ("readmeGR","readmeLA"):
        assert "ShareAlike" in source(key)
    for stem in [f"tlg0059_{i:03}" for i in (1,4,5,6,7,8,9,10)] + [
            "phi0474_014","phi0474_015","phi0448_002","phi0474_013"]:
        en = stem+"eng2"
        greek = stem.startswith("tlg")
        rights = "readmeGR" if greek else "readmeLA"
        translated = sections(en)
        header = xml(en).find(".//titleStmt")
        translator = flat(header.find("editor"))
        existing = {"phi0448_002":"civil","phi0474_013":"catilinam"}.get(stem)
        if existing:
            path = ROOT/"data/library"/(existing+".losbook")
            m = json.loads((path/"manifest.json").read_text())
            rows = [line.split("\t") for line in (path/"sections.tsv").read_text().splitlines()]
        else:
            key = stem+("grc1" if stem.endswith("001") else "grc2" if greek else "lat2")
            h = xml(key).find(".//titleStmt")
            m = meta(key, flat(header.find("title") if greek else h.find("title")), flat(h.find("author")))
            m.update(editor=flat(h.find("editor")), parts=[dict(number=1,label="Page" if greek else "Section")])
            rows = [(a+"."+str(i),p) for a,parts in sections(key).items() for i,p in enumerate(parts,1)]
            emit(m, [key,rights], rows, note)
        anchors = defaultdict(list)
        for a,_ in rows:
            anchors[a.split(".",1)[1] if existing=="catilinam" else ".".join(a.split(".")[:2])].append(a)
        assert list(anchors)==list(translated), (stem, set(anchors)^set(translated))
        passages = [dict(address=aa[0],anchors=aa,text=" ".join(translated[a]),stage="finished")
                    for a,aa in anchors.items()]
        assert all(p["text"] for p in passages)
        eng = meta(en, m["title"], m["author"])
        eng.update({k:m[k] for k in ("work","scheme","parts","citation") if k in m})
        eng.update(kind="translation", format="passages", translated_from=m["id"],
                   translator=translator, translation_language="en", source_license=m["license"])
        emit(eng,[en,rights],passages,note)

    for original,en in [("georgics","phi0690_002eng2"), ("herodotus","tlg0016_001eng2")]:
        path = ROOT/"data/library"/(original+".losbook")
        m = json.loads((path/"manifest.json").read_text())
        base = original_xml(original+".xml").find(".//body")
        translated = xml(en)
        body = translated.find(".//body")
        if original=="georgics":
            rows,passages = verse(original,base,body)
            rights = "readmeLA"
        else:
            rows = prose_rows(original,base)
            rights = "readmeGR"
            passages = []
            # Compare source paths, including the lettered subdivisions. Only
            # use finer anchors when the TEI section numbers agree throughout.
            def group(doc):
                result = defaultdict(list)
                for leaf in doc.xpath('.//div[not(div)]'):
                    parent = leaf.getparent()
                    result[number(parent.getparent()),number(parent)].append((parent.get("n"),leaf.get("n"),leaf))
                return result
            src, dest = group(base), group(body)
            assert list(src)==list(dest)
            for (b,c), sections_src in src.items():
                sections_en = dest[b,c]
                anchors = [f"{b}.{c}.{i+1}" for i in range(len(sections_src))]
                parts = [clean(render(t)) for _,_,t in sections_en]
                if [t[:2] for t in sections_src]==[t[:2] for t in sections_en]:
                    passages.extend(dict(address=a,anchors=[a],text=t,stage="finished")
                                    for a,t in zip(anchors,parts,strict=True))
                else:
                    passages.append(dict(address=anchors[0],anchors=anchors,text=" ".join(parts),stage="finished"))
        assert rows==[tuple(l.split("\t")) for l in (path/"sections.tsv").read_text().splitlines()]
        assert [a for p in passages for a in p["anchors"]]==[a for a,_ in rows]
        assert all(p["text"] and p["text"]!="…" for p in passages)
        eng = meta(en,m["title"],m["author"])
        eng.update({k:m[k] for k in ("work","scheme","parts","citation") if k in m})
        eng.update(kind="translation",format="passages",translated_from=m["id"],
                   translator=flat(translated.find(".//titleStmt/editor")),translation_language="en",
                   source_license=m["license"])
        emit(eng,[en,rights],passages,note+"\nOriginal: "+m["source"])



def armenian():
    for k, lang, title in [
            ("cfen","en","Calfa · Armenian–English"),
            ("cffr","fr","Calfa · Arménien–français")]:
        keys = [k,"calread"]
        entries, letters = [], []
        for r in source(k).splitlines()[1:]:
            fields = [clean(entities.unescape(re.sub(r"<[^>]*>", " ", v))) for v in r.split("\t")]
            letter = re.match(r"<letter>(.*?)</letter>", r)
            head = letter[1] if letter else fields[0]
            gloss = " ".join(v for v in fields[int(not letter):] if v)
            entries.append((head,gloss))
            if letter:
                letters.append((head,gloss))
        assert len(letters)==38
        note = ("Calfa Team, digitised and manually proofread. Includes Classical and later Armenian. "
                "TSV fields reflowed, markup removed. Etymological project excluded.\n\n"
                + source("calread").split("#### Main Lexicons")[1].split("#### Additional Resources")[0])
        m = metadata("calfa.xcl."+lang,title,"Calfa Team","xcl",keys,"Calfa Team","CC BY-NC 4.0",
                     explanation_language=lang)
        reference(m,keys,entries,note)
        if lang=="en":
            m = dict(m,id="calfa.letters",work="calfa.letters",title=title+" · Letter entries")
            reference(m,keys,letters,note,"script")
    keys = ["armtrain","armdev","armtest","xclread","xcllic"]
    source("xclread")
    source("xcllic")
    chapters = defaultdict(list)
    for k in keys[:3]:
        data = source(k)
        records = re.findall(r"^# sent_id = (.+)\n# text = (.+)$",data,re.M)
        assert len(records)==data.count("# sent_id = ")
        for sid,s in records:
            book,n = re.match(r"^(.+)_(\d+)[.:]",sid).groups()
            chapters[("MX.Hist_I" if book=="06Khor1" else book,int(n))].append(clean(s))
    for b,t in zip(["MATT","MARK","LUKE","JOHN","MX.Hist_I"],
                   ["Matthew","Mark","Luke","John","History of the Armenians · Book I"]):
        hist = b=="MX.Hist_I"
        m = metadata("caval."+b.lower(), t if hist else "Gospel of "+t,
                     "Movses Khorenatsi" if hist else "Classical Armenian Gospels", "xcl",keys,
                     "Petr Kocharov and Lilit Kharatyan · CAVaL","CC BY-NC-SA 4.0",scheme="chapter.sentence")
        rows = [(f"1.{n}.{i}",s) for book,n in sorted(chapters) if book==b
                for i,s in enumerate(chapters[book,n],1)]
        emit(m,keys,rows,("Arak29" if hist else "Künzle · PROIEL")+
             " via UD Classical Armenian CAVaL. Only the source text field, ordered by chapter. "
             "Local sentence numbers are not verse numbers. All linguistic annotations excluded.")


def egyptian():
    source("oraec")
    for stem,title,author in [("sin","Sinuhe","Frank Feder"),("ipu","Admonitions of Ipuwer","Roland Enmarch")]:
        keys = [stem+"md",stem+"text","oraec"]
        signs = source(keys[0]).split("## Text")[1].strip().splitlines()
        trans = page(keys[1]).xpath('//p[@class="edition"]')
        assert len(signs)==len(trans) and author in source(keys[0])
        for suffix,lines in [("hieroglyphs",[clean(l.removesuffix("<br>")) for l in signs]),
                             ("transliteration",[flat(n) for n in trans])]:
            m = metadata("oraec."+stem+"."+suffix,title+" · "+suffix,author,"egy",keys,"ORAEC · AES",BYSA)
            emit(m,keys,[(f"1.1.{i}",s) for i,s in enumerate(lines,1) if s],
                 "ORAEC edition. Unicode conversion and transliteration are separate resources. Line order retained. Empty lines omitted without renumbering.")
    keys = ["egylex","oraec"]
    items = [flat(t) for t in page("egylex").xpath('//p[@class="entry_list"]/a')]
    entries = [tuple(s.split(', "',1)) for s in items if ', "' in s]
    assert len(entries)==len(items)
    m = metadata("oraec.lexicon","ORAEC · Egyptian lemmata (German and English)","ORAEC","egy",keys,
                 "ORAEC",BYSA,explanation_language="de")
    reference(m,keys,[(h,'"'+g) for h,g in entries],"Corpus-wide list across periods. Original bilingual glosses retained.")
    keys = ["signlist","signlicense"]
    groups = defaultdict(list)
    for row in source("signlist").splitlines():
        code,name = row.split(";")[:2]
        if match := re.fullmatch(r"EGYPTIAN HIEROGLYPH ([A-Z]+)\d+[A-Z]?",name):
            groups[match[1]].append(chr(int(code,16))+"  "+name+"  U+"+code)
    m = metadata("unicode.egy","Egyptian Hieroglyphs · Unicode 16.0","Unicode, Inc.","egy",keys,
                 "Unicode, Inc.","Unicode License v3",explanation_language="en")
    reference(m,keys,[(t,"\n".join(v)) for t,v in groups.items()],source("signlicense"),"script")


def hebrew():
    books = ("Gen Exod Lev Num Deut Josh Judg 1Sam 2Sam 1Kgs 2Kgs Isa Jer Ezek Hos Joel Amos Obad "
             "Jonah Mic Nah Hab Zeph Hag Zech Mal Ps Prov Job Song Ruth Lam Eccl Esth Dan Ezra Neh "
             "1Chr 2Chr").split()
    keys = ["hb"+b+".xml" for b in books]+["hbo"]
    assert "CC BY 4.0" in source("hbo")
    rows = []
    for i,book in enumerate(books,1):
        for verse in xml(keys[i-1]).xpath("//verse"):
            b,c,v = verse.get("osisID").split(".")
            assert b==book
            s = ""
            for n in verse:
                if n.tag=="w":
                    s += ("" if s.endswith("־") else " ")+flat(n).replace("/","")
                elif n.tag=="seg":
                    t = flat(n)
                    s += (" " if t in ("פ","ס","׀") else "")+t
                else:
                    assert n.tag=="note" or not isinstance(n.tag,str), n.tag
            rows.append((f"{i}.{c}.{v}",clean(s)))
    m = metadata("wlc.oshb","Hebrew Bible · Westminster Leningrad Codex","Various authors","hbo",keys,
                 "Open Scriptures Hebrew Bible","CC BY 4.0",scheme="bible.book-chapter-verse",
                 parts=[dict(number=i,label=b) for i,b in enumerate(books,1)])
    emit(m,keys,rows,"WLC via OSHB. Primary Hebrew and Aramaic readings. Morphology, word dividers "
         "inside words, notes and alternate readings omitted. Book identifiers follow the source filenames.")
    keys = ["osdict","osrights"]
    source("osrights")
    entries = []
    for entry in xml("osdict").xpath("//entry"):
        head = flat(entry.find("w"))
        parts = [flat(n) for n in entry if isinstance(n.tag,str) and n.tag!="w"]
        entries.append((head,clean(" ".join([entry.get("id"),*parts]))))
    m = metadata("strong.oshb","Strong’s Hebrew and Aramaic Dictionary","James Strong","hbo",keys,
                 "Open Scriptures Hebrew Lexicon","CC BY 4.0",explanation_language="en")
    reference(m,keys,entries,"Entries in source order. Strong numbers, source, meaning and usage reflowed.")


def sanskrit():
    keys = ["bgita","bglic"]
    license = source("bglic")
    m = metadata("gita.sanskrit","Bhagavad Gita","Traditional","sa",keys,
                 "gita/gita contributors","Unlicense",scheme="chapter.verse")
    verses = json.loads(source(keys[0]))
    assert len(verses)==701
    emit(m,keys,[(f"1.{v['chapter_number']}.{v['verse_number']}",clean(v["text"])) for v in verses],
         "Sanskrit verse text only. Source numbering retained. Verse lines reflowed.\n\n"+license)
    keys = ["sanDE","freg"]
    doc = xml("sanDE")
    entries = []
    for e in doc.xpath("//entry"):
        head = flat(e.find("form/orth"))
        gloss = " ".join(flat(n) for n in e if n.tag!="form" and isinstance(n.tag,str))
        entries.append((head,clean(gloss)))
    m = metadata("freedict.san.deu",flat(doc.find(".//titleStmt/title")),"FreeDict contributors",
                 "sa",keys,"FreeDict contributors","GPL-2.0-or-later",explanation_language="de")
    reference(m,keys,entries,"TEI reflowed to TSV. Original source and licence follow.\n\n"+
              source("freg")+"\n\n"+source("sanDE"))


def table_rows(table):
    # Keep spanning headings once. Retain empty slots under vertical spans.
    pending = {}
    lines = []
    for tr in table.xpath('./tr|./thead/tr|./tbody/tr|./tfoot/tr'):
        cells = tr.xpath('./th|./td')
        values = []
        for cell in cells:
            while pending.get(len(values),0)>0:
                values.append("")
            w = max(1,int(cell.get("colspan") or 1))
            for j in range(w):
                pending[len(values)] = int(cell.get("rowspan") or 1)
                values.append(flat(cell) if j==0 else "")
        pending = {i:n-1 for i,n in pending.items() if n>1}
        if any(values):
            lines.append((all(c.tag=="th" for c in cells),values))
    return lines


class Course(SectionBook):
    def __init__(self):
        super().__init__()
        self.topics = defaultdict(list)
        self.entries = []
        self.n = 0

    def begin(self,title):
        self.chapter(self.n+1)
        self.row(title,True)

    def block(self,node):
        if node.tag=="table":
            lines = table_rows(node)
            if not lines:
                return []
            if max(len(cells) for _,cells in lines)<=12:
                return self.add_table(lines)
            return [self.row(" ".join(filter(None,cells)),header) for header,cells in lines]
        return [self.row(flat(node),node.tag.startswith("h"))]

    def topic(self,role,title,refs):
        if refs:
            self.topics[role].append(dict(label=str(len(self.topics[role])+1),title=title,rows=refs))

    def finish(self,m,keys,note):
        resources = [dict(role=r,title=m["author"]+" · "+r.capitalize(),follow_lesson=r!="script",topics=t)
                     for r,t in self.topics.items()]
        if self.entries:
            resources.insert(0,dict(role="dictionary",title=m["author"]+" · Glossary",follow_lesson=False,
                             study_language=m["study_language"],explanation_language=m["explanation_language"],
                             entries=self.entries))
        assert resources
        def layout(cols):
            return dict(min_width=0,min_height=0,gap=10,columns=[
                dict(weight=4 if "reader" in col else 3,rows=[
                    dict(widget=w if w in ("reader","notebook") else dict(tool=w),weight=3 if w=="reader" else 2)
                    for w in col]) for col in cols])
        tools = [r["role"] for r in resources]
        desk = dict(name=m["title"],notebook=m["title"],start=self.rows[0][0],
                    layouts=[layout([["reader","notebook"],tools[:2]]+([tools[2:4]] if len(tools)>2 else [])),
                             layout([["reader"],tools[:1]])])
        m.update(scheme="lesson.paragraph",parts=[dict(number=1,label="Section")])
        emit(m,keys,self.rows,note,**{
            "styles.json":encode(dict(schema=3,bold=self.bold,tables=self.tables)),
            "publication.json":encode(dict(schema=3,lessons=1,desk=desk,word_joiners="",resources=resources))})


def old_english():
    keys = ["beowulf"]
    doc = page("beowulf")
    rows = []
    for i,div in enumerate(doc.xpath('//div[@class="fitt"]'),1):
        for n in div.xpath('.//div[@class="line"]'):
            rows.append((f"1.{i}.{len(rows)+1}",flat(n)))
    assert len(rows)==3184 and rows[0][1].startswith("Hwæt!")
    m = metadata("beowulf.harrison","Bēowulf","Anonymous","ang",keys,"None (public domain)",PD,
                 editor="James A. Harrison and Robert Sharp",scheme="fitt.line")
    emit(m,keys,rows,"Harrison and Sharp edition. Poem only. Source line order and fitt divisions retained.")
    keys = ["sweet"]
    doc = page("sweet")
    for n in doc.xpath('//*[@class="pagenum" or @class="linenum"]'):
        n.drop_tree()
    book = Course()
    mode = title = ""
    refs, glossary = [],[]
    for n in doc.xpath('//h2|//h3|//p[not(ancestor::table)]|//table[not(ancestor::table)]'):
        t = flat(n)
        if not t:
            continue
        if not mode and t!="GRAMMAR.":
            continue
        if t=="THE END.":
            break
        if n.tag in ("h2","h3") or t=="GLOSSARY.":
            if mode in ("grammar","commentary"):
                book.topic(mode,title,refs)
            mode = {"GRAMMAR.":"grammar","TEXTS.":"texts","NOTES.":"commentary",
                    "GLOSSARY.":"glossary"}.get(t,mode)
            title,refs = t,[]
            book.begin(t)
        elif mode=="glossary" and n.find("b") is not None and t.startswith(head:=flat(n.find("b"))) and t[len(head):].strip(", "):
            start = book.offset
            address = book.row(t)
            split = start+len(head.encode())
            book.bold.append([start,split])
            book.entries.append(dict(keys=[head],span=[start,split,book.offset-2],listed=address))
            glossary.append((head,t[len(head):].lstrip(", ")))
        else:
            refs.extend(book.block(n))
    assert len(glossary)>500
    m = metadata("sweet.primer","Anglo-Saxon Primer","Henry Sweet","ang",keys,"None (public domain)",PD,
                 edition="Oxford · 1905",explanation_language="en")
    note = "Grammar, texts, notes and glossary extracted from the 1905 edition. Pagination removed. Tables reflowed."
    book.finish(m,keys,note)
    reference(dict(m,id="sweet.glossary",work="sweet.glossary",title="Anglo-Saxon Primer · Glossary"),keys,
              glossary,"Glossary entries with printed bold headwords only.")


def article(key):
    doc = page(key)
    root = doc.xpath('//*[contains(concat(" ", normalize-space(@class), " "), " mw-parser-output ")]')[0]
    for n in root.xpath('.//style|.//script|.//sup[contains(@class,"reference")]|'
                        './/*[contains(@class,"mw-editsection") or contains(@class,"pagenum") or '
                        'contains(@class,"mw-cite-backlink") or @class="toc"]'):
        n.drop_tree()
    for br in root.xpath('.//br'):
        br.tail = "\n"+(br.tail or "")
    return root


def attribution(keys):
    links = []
    for k in keys:
        rev = re.search(r'"wgRevisionId":(\d+)',source(k))[1]
        url = LOCK[k]["url"]
        links.append(url+"?oldid="+rev+"\n"+url+"?action=history")
    return ("Selected sections reflowed from the credited revisions. Navigation, media and links omitted. "
            "Tables converted to rows. Contributor histories and revisions:\n\n"+"\n".join(links))


def visible(root):
    for n in root.xpath('.//p|.//li|.//dd|.//dt|.//table|.//h2|.//h3|.//h4'):
        if any(a.tag in ("li","table","dd","dt") for a in n.iterancestors() if a is not root):
            continue
        text = flat(n).replace("\u200b","").strip()
        if not text or text.startswith(("Dieses Buch steht","Fußnoten Zum","Layout 2","Méthode latine","http")):
            continue
        yield n


def texts(n):
    if n.tag=="table":
        return ["   ".join(v for v in cells if v) for _,cells in table_rows(n)]
    return [flat(n)]


def primers():
    for k,key,title,name,language in [
            ("ss1","whitney.alphabet","Sanskrit Grammar · Chapter I. Alphabet","William Dwight Whitney","sa"),
            ("ges5","gesenius.letters","Gesenius’ Hebrew Grammar · §5. The Consonants",
             "Wilhelm Gesenius · Emil Kautzsch · A. E. Cowley","hbo")]:
        doc = article(k)
        m = metadata(key,title,name,language,[k],"Wikisource contributors",BYSA,explanation_language="en")
        lines = [s for n in visible(doc) for s in texts(n)]
        reference(m,[k],[(title,"\n\n".join(lines))],attribution([k]),"script")

    for lang,target,keys,title in [
            ("la","fr",["fr"+str(i) for i in range(1,11)],"Latin · Notions préliminaires et leçons 1–9"),
            ("sa","en",["sa1","sa2","sa3","sa4"],"Sanskrit · Basic grammar, nouns, verbs and sandhi"),
            ("grc","de",["dede1","gd4","gd5"],"Altgriechisch · Griechische Schrift und Lektionen")]:
        m = metadata("wikibooks."+lang+"."+target,title,"Wikibooks",lang,keys,
                     "Wikibooks contributors",BYSA,explanation_language=target)
        book = Course()
        for k in keys:
            heading = flat(page(k).find(".//title")).split(" — ")[0].split(" – ")[0].split(" - Wikibooks")[0]
            book.begin(heading)
            role = "script" if k=="dede1" else "grammar" if lang in ("sa","la") else "commentary"
            refs = []
            for n in visible(article(k)):
                if n.tag=="h2":
                    book.topic(role,heading,refs)
                    heading,refs = flat(n),[]
                    if heading in ("Links","Morphologie","Weblinks","Siehe auch"):
                        break
                    if heading in ("Vocabulaire","Vocabulaire de la leçon"):
                        role="vocabulary"
                    if heading.startswith("Exercice"):
                        role="exercises"
                    if heading=="Grammatik":
                        role="grammar"
                    if heading=="Übersetzung":
                        role="commentary"
                    book.row(heading,True)
                else:
                    refs.extend(book.block(n))
            book.topic(role,heading,refs)
        book.finish(m,keys,attribution(keys))


def bilingual():
    keys = ["gd2","gd3"]
    entries = []
    for k in keys:
        doc = article(k)
        group = doc.xpath('//*[contains(@data-mw,"Interlinear starten")]')[0].get("about")
        for pair in doc.xpath('.//div[@about=$g and count(div)=2]',g=group):
            word,gloss = map(flat,pair.xpath('./div'))
            if word and gloss and re.search("[\u0370-\u03ff\u1f00-\u1fff]",word):
                entries.append((word.strip(".,·;!?"),gloss))
    m = metadata("wikibooks.grc.de.gloss","Altgriechisch · Interlinearglossen","Wikibooks","grc",keys,
                 "Wikibooks contributors",BYSA,explanation_language="de")
    reference(m,keys,entries,"Contextual word pairs from two printed interlinear exercises. "
              "No lemmatisation. Outer punctuation stripped from keys.\n"+attribution(keys))
    keys = ["fr23","fr2","fr3","fr4","fr5","fr7","fr9","fr10"]
    entries = []
    for k in keys:
        section = ""
        for n in article(k).xpath('.//h2|.//h3|.//li[not(.//li)]'):
            text = flat(n)
            if n.tag in ("h2","h3"):
                if n.tag=="h2" or k=="fr3":
                    section = text
                continue
            if not (k=="fr23" and section in ("A","B","C") or
                    section in ("Vocabulaire","Mots invariables","Quelques noms de la première déclinaison")):
                continue
            head,sep,gloss = text.partition(" : ")
            if sep and head and gloss:
                entries.append((re.split("[, (]",head)[0],text))
    m = metadata("wikibooks.la.fr.gloss","Latin · Vocabulaire (extraits)","Wikilivres","la",keys,
                 "Wikibooks contributors",BYSA,explanation_language="fr")
    reference(m,keys,entries,attribution(keys))
    keys = ["fr"+str(i) for i in range(13,23)]
    m = metadata("wikibooks.la.fr.grammar","Latin · Morphologie et syntaxe","Wikilivres","la",keys,
                 "Wikibooks contributors",BYSA,explanation_language="fr")
    topics = []
    for k in keys:
        heading = flat(page(k).find(".//title")).split(" — ")[0]
        lines = []
        for n in visible(article(k)):
            if n.tag=="h2" and flat(n) in ("Morphologie","Navigation","Voir aussi"):
                break
            lines.extend(texts(n))
        if lines:
            topics.append((heading,"\n\n".join(lines)))
    reference(m,keys,topics,attribution(keys),"grammar")

    # The printable volume wraps later chapters in a layout table.
    doc = article("grfr")
    keys = ["grfr"]
    entries,topics = [],[]
    title = None
    lines = []
    for n in doc.xpath(".//h1|.//p|.//li|.//table|.//h2|.//h3"):
        if n.tag=="h1":
            if title and lines:
                topics.append((title,"\n".join(lines)))
            title,lines = flat(n),[]
            if title=="Pour aller plus loin":
                break
            continue
        if title=="Lexique" and n.tag=="p":
            for line in "".join(n.itertext()).splitlines():
                head,sep,meaning = clean(line).partition(" : ")
                if sep and meaning and re.match("[\u0370-\u03ff\u1f00-\u1fff]",head):
                    entries.append((re.split(r"[, (]",head)[0],clean(line)))
        if title not in ("Déclinaisons","La syntaxe en grec ancien","Verbes","Les temps","L'adjectif","La possession"):
            continue
        if n.xpath('.//h1') or any(a.tag=="table" and not a.xpath(".//h1") for a in n.iterancestors("table")):
            continue
        if flat(n) and not re.fullmatch(r"\d+/\d+",flat(n)):
            lines.extend(texts(n))
    assert len(entries)>1000
    for kind,name,items in [("grammar","Grammaire",topics),("dictionary","Lexique",entries)]:
        m = metadata("wikibooks.grc.fr."+kind,"Grec ancien · "+name+" (extraits)","Wikilivres","grc",keys,
                     "Wikibooks contributors",BYSA,explanation_language="fr")
        reference(m,keys,items,attribution(keys),kind)


def build():
    global OUT
    CACHE.mkdir(exist_ok=True,parents=True)
    with TemporaryDirectory(dir=CACHE) as tmp:
        OUT = Path(tmp)
        for fn in (classics,armenian,hebrew,sanskrit,egyptian,old_english,primers,bilingual):
            fn()
        assert USED==set(LOCK),set(LOCK)-USED
        checker = ROOT/"target/debug/examples/catalog"
        for path in sorted(OUT.glob("*.losbook")):
            result = subprocess.run([checker,"check",path],capture_output=True,text=True)
            if result.returncode:
                raise ValueError(path.name+" "+result.stderr)
        # Check translation coverage against the actual locally installed originals.
        books = {}
        for root in (ROOT/"data/library",OUT):
            for folder in root.glob("*.losbook"):
                manifest = json.loads((folder/"manifest.json").read_text())
                ident = manifest["id"]
                assert ident not in books, ident
                books[ident] = folder
        for folder in OUT.glob("*.losbook"):
            manifest = json.loads((folder/"manifest.json").read_text())
            if manifest["kind"]!="translation":
                continue
            parent = books[manifest["translated_from"]]
            base = json.loads((parent/"manifest.json").read_text())
            assert all(manifest[k]==base[k] for k in ("work","scheme","study_language"))
            anchors = [a.split("\t")[0] for a in (parent/"sections.tsv").read_text().splitlines()]
            parallel = json.loads((folder/"passages.json").read_text())
            assert [a for p in parallel for a in p["anchors"]]==anchors
            assert all(p["address"]==p["anchors"][0] for p in parallel)
        # Keep unsigned review packages outside installed books and the signed catalog.
        dest = ROOT/"target/languageos-review.zip"
        with ZipFile(dest,"w",ZIP_DEFLATED) as z:
            for p in sorted(OUT.glob("*/*")):
                z.write(p,p.relative_to(OUT))
            inventory = "id\tlanguage\tkind\ttitle\trows\n"+"".join("\t".join(map(str,r))+"\n" for r in REPORT)
            dest.with_name("languageos-inventory.tsv").write_text(inventory)
            z.writestr("inventory.tsv",inventory)
        print(len(REPORT),"review packages checked:",dest)


if __name__=="__main__":
    if not __debug__:
        sys.exit("Source checks require Python assertions")
    build()
