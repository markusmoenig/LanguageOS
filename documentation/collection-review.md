# Reviewing the expanded Library

[Library revision 15](https://languageos.org/library) added **40 of 55** candidates to the 43 existing releases. The 15 held candidates remain outside the public catalog. The review ZIP is the original working set. The signed [catalog](../data/catalog/catalog.json) and [edition directories](../data/library) contain the reviewed versions.

| Study language | Added | Held for further review |
| --- | --- | --- |
| Ancient Greek | Eight Plato dialogues with Fowler’s translations, Godley’s *Histories* translation and a German interlinear glossary | German readings lost linked sections. The French lexicon contains empty definitions, and the grammar needs source checks. |
| Latin | Two Cicero speeches, five English translations and a French glossary drawn from six lessons | The French textbook has conflicting forms and missing captions. The grammar extraction loses table structure and includes unfinished chapters. |
| Classical Armenian | Calfa dictionaries in English and French and a letter guide, for noncommercial use only | The four Gospels and Book I of the history need confirmation of rights to redistribute the underlying transcriptions. |
| Biblical Hebrew | Westminster Leningrad Codex, Strong’s dictionary and Gesenius §5 on the consonants | All three cleared. |
| Sanskrit | FreeDict Sanskrit–German dictionary with 105 source entries | The Gita has malformed vowel sequences. Whitney’s alphabet lost character images. A Wikibooks grammar section has an unresolved dispute. |
| Old English | Sweet’s *Anglo-Saxon Primer*, its separate glossary and *Bēowulf* | All three cleared. |
| Egyptian | *Sinuhe* and *Ipuwer* in transliteration, ORAEC lemmata and a Unicode sign index | Both hieroglyphic readings contain replacement characters upstream. The lexicon includes German and partial English. |

The review checked the pinned digital sources and attribution, with selective editorial reading and display checks. All 14 new translations cover the original references once and in order. Print order governs *Georgics* III, where the source has an out-of-sequence card number. The English lines 359–420 are grouped against Latin 295–348. The *Histories* reading omits XML place coordinates. *Pro Murena* retains the printed abbreviations without appending their expansions.

The [Perseus Greek](https://github.com/PerseusDL/canonical-greekLit) and [Latin](https://github.com/PerseusDL/canonical-latinLit) pairs use the edition’s divisions. The importer checks that each source anchor is covered exactly once and in order. Plato follows Stephanus pages. The *Histories* use whole chapters where the source section numbers disagree. The *Georgics* follow the English translator’s groups of lines. These checks establish coverage. They cannot establish translation accuracy.

The Armenian text comes from the source text fields of [CAVaL](https://github.com/UniversalDependencies/UD_Classical_Armenian-CAVaL). Sentence indices in this adaptation are local to each chapter. Translations, glosses, parsing and other treebank annotations are excluded. The [Calfa](https://github.com/calfa-co/lexical-databases) importer reads the two definition files only. It excludes the etymological dataset.

Other sources include [Open Scriptures](https://github.com/openscriptures/morphhb), [FreeDict](https://github.com/freedict/fd-dictionaries/tree/master/san-deu), [ORAEC](https://oraec.github.io/corpus/), [Sweet](https://www.gutenberg.org/ebooks/34316), [Bēowulf](https://www.gutenberg.org/ebooks/9701), Wikibooks and Wikisource. The [source inventory](../tools/expansion-sources.json) records the exact input checksums. The two existing Perseus originals use the [classics inventory](../tools/classics-sources.json).

## Rebuild the original private candidates

This recreates the pre-review extraction. Do not promote its output directly or use it to replace the corrected editions. Use Python 3.10 or later with lxml and a Rust toolchain. From the repository root run the following commands.

```sh
cargo build --locked --example catalog
python3 tools/expansion.py --fetch
tools/preview-collection.sh --check
```

Omit `--fetch` to work from previously downloaded sources. If a file changes, compare the new revision with the recorded edition and its permissions before updating a hash. A wiki may change even when the text is identical. The importer stops on mismatches.

The archive and tab-separated inventory are under `target/`. Every run of the preview script creates a separate directory in `.local/expansion/`. Run the printed review directory’s `open.command` to reopen those Desks. Running the script without `--check` also launches the desktop app. The preview includes the project’s existing books so that linked translations can open their originals. The [Desk list](../tools/preview-desks.json) is used by the review test only. Published course layouts belong inside each book.

## Before release

Check the transcription, omissions and formatting against the credited edition. Check every source’s permission, contributor history, attribution and share-alike obligations. Establish human authorship for mutable collaborative texts and verify third-party rights separately. Keep unresolved items outside the Library. Do not fill gaps with generated text or study notes. Use the [review workflow](contributing.md) for community submissions. Public release requires explicit approval of the editions under review.
