# SPDX-License-Identifier: MPL-2.0
"""Convert the 1918 grammar, including the indexes and notes, into offline topics."""
from html.parser import HTMLParser
from pathlib import Path
import json
import re
import sys

class Text(HTMLParser):
    def __init__(self):
        super().__init__()
        self.out = []
    def handle_data(self, data):
        self.out.append(data)
    def handle_starttag(self, tag, attrs):
        attr = dict(attrs)
        if tag == 'a' and re.fullmatch(r'sect\d+A?', attr.get('name','')):
            self.out.append('\n§§' + attr['name'][4:] + ' ')
        if tag in ('p','h1','h2','h3','h4','h5','tr','br','li','div','pre'):
            self.out.append('\n')
        if tag == 'img':
            self.out.append('[' + attr['alt'] + ']')
        if tag == 'td':
            self.out.append(' | ')
    def handle_endtag(self, tag):
        if tag in ('p','h1','h2','h3','h4','h5','tr','li','div','pre'):
            self.out.append('\n')

html = Path(sys.argv[1]).read_text(encoding='latin1').replace('\n', ' ')
html = html[html.index('<h1>NEW LATIN'):html.index('End of the Project Gutenberg EBook')]
parser = Text()
parser.feed(html)
lines = [' '.join(s.split()).strip(' |') for s in ''.join(parser.out).splitlines()]
sections = []
def start(ref, heading):
    sections.append(dict(label=ref, title=heading, body=[]))
start('Preface','New Latin Grammar')
for line in filter(None, lines):
    if line.startswith('§§'):
        num, text = line[2:].split(' ',1)
        previous = sections[-1]['body']
        heading = []
        while len(previous)>1 and previous[-1].isupper() and len(previous[-1]) < 100:
            heading.insert(0,previous.pop())
        if heading:
            title = heading[-1].rstrip('.').title()
        else:
            title = re.sub(r'^\d+[.]\s*(?:\d+[.] )?', '', text)
            title = re.split(r'[.—:;]', title, 1)[0].strip()
            if len(title) > 65:
                title = title[:65].rsplit(' ',1)[0]+'…'
        start('§ '+num, title or 'Section '+num)
        sections[-1]['body'].extend(heading)
        line = text
    elif line == 'TABLE OF CONTENTS.':
        start('Contents','Table of contents')
    elif line == 'INTRODUCTION.':
        start('Introduction','The Latin language')
    elif line.startswith('INDEX OF THE SOURCES'):
        start('Sources','Illustrative examples')
    elif line.startswith('INDEX TO THE PRINCIPAL PARTS'):
        start('Verbs','Index of principal parts')
    elif line in ('GENERAL INDEX.', 'FOOTNOTES'):
        start(line.rstrip('.').title(),line.rstrip('.').title())
    sections[-1]['body'].append(line)
for s in sections:
    s['body']='\n'.join(s['body'])
assert [s['label'] for s in sections if s['label'].startswith('§')] == [
    '§ '+str(n) for n in [*range(1,223),'222A',*range(223,376)]]
assert all(s['body'] for s in sections)
out=Path('data/library/bennett.losbook/topics.json')
out.write_text(json.dumps(sections,ensure_ascii=False,indent=2)+'\n',encoding='utf8')
print(len(sections),'topics',sum(len(s['body']) for s in sections),'characters')
