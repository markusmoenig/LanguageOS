# Greek and Latin editions

## Choose your reading language

Open **Library → Books**. The two menus below the category tabs answer different questions.

- **Study** selects the language of the original or the subject of a course.
- **Read in** selects a translation or the teaching language of a course. The same menu becomes **Definitions** in Dictionaries and **Explanations** in Grammars and Scripts.
- **Any** clears that choice. The two filters stay with this particular Library window. Changing the interface language is independent.

[![The Library with German selected, showing the Luther translation beneath the Greek original and the German Latin course](library-german.png)](library-german.png)

### Try Latin with German explanations

1. Set **Study** to **Latin** and **Read in** to **German**. Install **Latein · Anfängerkurs**.
2. Choose **Dictionaries**. Install **Lateinisch-Deutsch · FreeDict**. In **Grammars**, install **Latein · Grammatik**. You can also reach them under the course’s recommended references.
3. Open **Local → Books → Latein · Anfängerkurs → Study**. In the first reading, select *forum*. Look for *Marktplatz* in the entry. Enter *amare* in the dictionary to see the source entry for *amo*.
4. To compare a second dictionary, set **Definitions** to **English** and install Lewis. In the dictionary window, use the menu beside the title to change editions. The current query stays in place. The picker shows the language pair. When you have tools in different languages for the same subject, the window title shows the pair too.

The [German course](https://de.wikibooks.org/wiki/Latein/_Anf%C3%A4ngerkurs/_Lektionen) contains all 40 lessons, with 94 tables. It is a reader with independent references. The [German grammar](https://de.wikibooks.org/wiki/Latein/_Grammatik) indexes 55 Wikibooks pages. Some topics are short outlines. Lists and grammar tables are reflowed, and website navigation and illustrations are omitted. Both packages credit contributors by revision and link to page histories under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

[Sebastian Humenda’s FreeDict edition](https://github.com/freedict/fd-dictionaries/tree/master/lat-deu) supplies 5,500 headword entries and 6,773 additional form records. The package includes the GPL-3.0-or-later licence and upstream sources. The form index covers only forms supplied in the TEI.

### Choose a translation

Set **Study** to **Ancient Greek**, then choose **German** or **English**. Under **Greek New Testament**, install the [Lutherbibel 1912](https://ebible.org/deu1912/) or the Berean Standard Bible. Clear **Read in** to see both. Install the Greek text as well. In **Local**, select the original, choose John 1 and follow the link to the desired translation. See [verse numbering](ancient-greek.md).

### Study with White

Search for **The First Greek Book** and install the course. Open **Local → Books → The First Greek Book → Study**. The course opens a Desk with the alphabet, the text, a notebook and study tools according to the space available. You can open other tools from **Study**. Turn a page or change lessons. The alphabet stays on its chart while the lesson tools follow the reader.

[![White’s Lesson 76 with the Greek passage and a quotation in the Notebook](white-watchword.png)](white-watchword.png)

The edition follows [Jeff Rydberg-Cox’s UMKC tutorial](https://daedalus.umkc.edu/FirstGreekBook/), a [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/) adaptation of [White’s 1896 textbook](https://archive.org/details/firstgreekbook00whituoft). It includes 80 lessons, the morphology appendix and general vocabulary. Its index links 1,391 vocabulary entries to the book. Interactive web drills and some exercises from the print edition are absent. References use local paragraph numbers.

## Reading editions

The two [Exocortex readers](https://github.com/exocortex-ancientgreek/exocortex-greek-readers) are W. H. D. Rouse’s *A Greek Boy at Home* and Charles M. Moss’s *A First Greek Reader*. They contain the reading texts with reflowed paragraphs. Their [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/) transcriptions may contain OCR errors.

The [Perseus Digital Library](https://www.perseus.tufts.edu/) provides the [Greek](https://github.com/PerseusDL/canonical-greekLit) and [Latin](https://github.com/PerseusDL/canonical-latinLit) TEI editions. The individual package credits identify the editor, translator, licence and source file. These conversions are offered to Perseus under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

| Original | English parallel edition | Correspondence |
| --- | --- | --- |
| Xenophon, *Anabasis* | Carleton L. Brownson | Numbered sections |
| Plato, *Apology* and *Crito* | Harold North Fowler | Shared pages and paragraphs |
| Homer, *Iliad* and *Odyssey* | A. T. Murray | Verse groups |
| Vergil, *Aeneid* | Theodore C. Williams | Verse groups |
| Vergil, *Eclogues* | James Rhoades | Speeches or whole poems |

Also available are Herodotus’s *Histories*, Caesar’s *De bello civili*, Cicero’s *In Catilinam*, Sallust’s *Catilinae coniuratio*, Catullus’s *Carmina*, Horace’s *Odes*, Ovid’s *Metamorphoses* and Vergil’s *Georgics*.

Reading texts omit the critical apparatus and editorial notes. Parallel scrolling uses the source divisions, without word-level alignment. Ordinal line and paragraph positions can differ from print citations where sources omit, subdivide or transpose lines. For critical citation, check the linked edition. In *Odyssey* 23, the English group beginning at 49 starts beside the next extant Greek line.

## Independent references

- [Smyth, A Greek Grammar for Colleges](https://github.com/alpheios-project/grammar-smyth) has 3,261 numbered sections including dialect supplements. Search by number or phrase. The Alpheios and Perseus edition is CC BY-NC-SA 3.0 US.
- [Liddell and Scott, An Intermediate Greek-English Lexicon](https://github.com/blinskey/middle-liddell) supplies 36,489 indexed entries. Greek Beta Code is converted to Unicode. The package preserves the Perseus availability statement, including the noncommercial condition. One headword without a definition is omitted.
- [Lewis, An Elementary Latin Dictionary](https://github.com/PerseusDL/lexica) supplies 17,582 entries in the Perseus CC BY-SA 4.0 edition. Try *amō* with or without the macron.

These are headword dictionaries. A miss on an inflected word may require looking up its lemma. Keep the digital editions’ individual reuse conditions with them, including any noncommercial restrictions.

## Build and check

Use Python 3.10 or newer with lxml and curl. Run from the repository root with the Nestle package present.

```sh
python3 tools/classics.py --fetch
python3 tools/import_german.py --fetch
cargo test --locked
```

[Classical source hashes](../tools/classics-sources.json) and [German source hashes and Wikibooks revision links](../tools/german-sources.json) identify the inputs. Downloads go to `.local/`. Omit `--fetch` to build offline from those files. The importers do not generate definitions, translations or lesson prose. Review source changes and the rendered material before [publishing](deployment.md).
