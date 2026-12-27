# The War in Gaul · English

Julius Caesar, Books I–VII, with the continuation and preface by Aulus Hirtius, Book VIII. Translation by W. A. McDevitte, credited as W. A. MacDevitt on the title page of Everyman’s Library no. 702. This edition first appeared in 1915.

[Source record and rights statement](https://www.gutenberg.org/ebooks/10657) · [UTF-8 transcription](https://www.gutenberg.org/cache/epub/10657/pg10657.txt) · [Parallel reading](../../../documentation/parallel.png)

The source catalog identifies the translation as public domain in the USA. The transcription was prepared by Stan Goodman, Ted Garvin, Carol David and the Distributed Proofreaders team. This independent reading package extracts the complete *War in Gaul* from the collected volume. It excludes the separate Civil War, the introductory essay and the general index.

## Passage boundaries

Each of the 403 chapters and the Book VIII preface has its own English address. This package works on its own. The [Holmes edition](../gallic-war.losbook/README.md) supplies comparison references for parallel reading. The Latin edition used by the translator is unspecified.

The separate [alignment map](alignment.tsv) links 2,150 Latin sections to 2,148 English spans. For example, 1.1.2 covers two English sentences, while 1.1.3 and 1.1.4 share a sentence. Two pairs share a single span because McDevitte rearranges the census figures in 1.29.2–3 and the description of tower construction in 7.22.4–5. The blue labels are estimates for navigation. Only some boundaries have been checked by hand. English quotations retain their chapter citations.

The [importer](../../../tools/import_gallic_war_english.py) removes typography markers, joins wrapped lines and renders the census in I.29 as an inline list. It preserves the prose and bracketed words. It recognizes the inline heading VI.10, assigns the second II.26 heading to II.27, and restores the chapter boundaries at VII.89 and VIII.46 where the transcription runs the prose together. The transition after VIII.48 remains with that chapter, corresponding to Latin 8.48.10–11.

To regenerate from the pinned October 2024 transcription, run the following from the project root.

```sh
python3 tools/import_gallic_war_english.py /path/to/pg10657.txt
python3 tools/align_gallic_war.py
```

The importer checks the source checksum, Roman numerals and complete ordered coverage of the Latin references. Reading the installed files needs no network connection.

The [offline aligner](../../../tools/align_gallic_war.py) uses punctuation, relative length, names and rough gloss matches from the local Whitaker’s WORDS dictionary. Run `python3 tools/align_gallic_war.py --review` to list candidate boundaries with the most ambiguous first. To correct a boundary, add its Latin address and a unique English opening phrase from that chapter to `STARTS`. Use `None` to group a section with its predecessor. Rerun the aligner without `--review` to update just the map.
