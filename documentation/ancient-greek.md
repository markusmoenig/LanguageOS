# Ancient Greek on the Desk

For classical Greek, [start with White, Rouse or Moss](classics.md). The alphabet chart is part of White’s study Desk. Smyth and Liddell and Scott can be installed separately.

## Read John in parallel

1. Install **Greek New Testament** in **Library → Books**. Its details also link to **Dodson · Greek–English**, available under **Dictionaries**.
2. Install the English **Berean Standard Bible** from the Greek book’s translation entry.
3. In **Local → Books**, open the Greek edition, select **John** and chapter **1**, then choose the English edition for parallel reading. Open the dictionary from **Study** or **Local → Dictionaries** and resize the readers to leave room for it.
4. Select **ἀρχῇ**. Dodson supplies the definition for **ἀρχή**. The inflected form is dative singular feminine. Look back at **ἐν** and compare **ἐν αὐτῷ** in verse 4.

[![John 1 in Greek and English with a lookup for ἀρχῇ](john.png)](john.png)

The dictionary also accepts Greek without diacritics. Try **αρχη**. An unmarked search can return several forms. A marked search preserves breathings and iota subscripts, treats a contextual grave like an acute and accepts equivalent Unicode sequences. The index lists possible analyses recorded across the text. It does not select a meaning or decide the syntax of a sentence.

## Editions and numbering

Both editions share the work ID `bible.nt` and the scheme `bible.book-chapter-verse`. The first component in `4.1.1` identifies John. Readers show **1:1** beside the text and a selection cites **John 1:1**. Copies retain the edition ID and text positions.

The [Greek edition](../data/library/nestle.losbook/manifest.json) preserves 7,943 source addresses across all 27 books. The [English edition](../data/library/berean.losbook/manifest.json) has 7,941 nonempty verses and its own textual basis. The translation carries the correspondence in its passage anchors. For two linked readers the start of each matched group lines up even when line lengths differ.

| Greek | English |
| --- | --- |
| Mark 16:99 (the source’s shorter ending) and John 5:4 | No corresponding text |
| Acts 19:40 | Acts 19:40–41 |
| 2 Corinthians 13:12 | 2 Corinthians 13:12–13 |
| 2 Corinthians 13:13 | 2 Corinthians 13:14 |
| 3 John 1:14–15 | 3 John 1:14 |
| Revelation 12:17–18 | Revelation 12:17 |

All other links use the shared verse number. This is verse-level correspondence, without word-level alignment. The two editions can differ within a verse.

## Read the German translation

Select **Study → Ancient Greek** and **Read in → German** in the Library. The [Lutherbibel 1912](https://ebible.org/deu1912/) appears under the original. The package includes all 7,957 New Testament verses. Select **Any** to see both translation choices. The German edition retains verses without a counterpart in Nestle, groups Acts 19, 2 Corinthians 13 and 3 John as above and puts the end of Revelation 12 beside the start of German Revelation 13. See [the import instructions](classics.md#build-and-check).

## Sources and rebuild

- [Nestle 1904](https://github.com/biblicalhumanities/Nestle1904/tree/713f28a3b7d4d66132f5aa809fa223fe79762e5d/morph) supplies the Greek text and the morphological data. Eberhard Nestle edited the text. Diego Renato dos Santos transcribed it. Ulrik Sandborg-Petersen supplied lemmas, Strong’s numbers and analyses drawing on Maurice Robinson’s work. The repository dedicates this material under CC0.
- [Jeffrey Dodson’s Greek Lexicon](https://github.com/biblicalhumanities/Dodson-Greek-Lexicon) supplies public-domain definitions, converted by Ulrik Sandborg-Petersen. The importer joins the primary Strong’s number to the Nestle lemma and expands the source form tags. The package contains 5,429 lemma and number pairs and 18,705 form links. Where no gloss matches, the entry says so.
- [Berean Standard Bible](https://berean.bible/terms.htm) supplies the English New Testament. The Berean Bible Translation Committee dedicated the text to the public domain in 2023.
- [Gentium Plus](https://software.sil.org/gentium/greek/) is bundled in regular and bold under the [SIL Open Font License](../data/fonts/gentium/OFL.txt). Swash measures and shapes the Greek runs.

From the repository root, download the three source files and run the offline importer. It checks each SHA-256 digest before use. If a source changes, review the edition before updating its digest.

```sh
mkdir -p .local
curl -fL https://raw.githubusercontent.com/biblicalhumanities/Nestle1904/713f28a3b7d4d66132f5aa809fa223fe79762e5d/morph/Nestle1904.csv -o .local/nest.csv
curl -fL https://raw.githubusercontent.com/biblicalhumanities/Dodson-Greek-Lexicon/master/dodson.csv -o .local/dod.csv
curl -fL https://bereanbible.com/bsb.txt -o .local/bsb-en.txt
python3 tools/import_greek.py
cargo test --locked --lib greek_
```

The [importer](../tools/import_greek.py) produces three independent packages. Rebuilding local folders does not publish anything. See [deployment](deployment.md#publishing-a-library-revision) for the release process.
