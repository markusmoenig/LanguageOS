# De bello Gallico · Latin

Julius Caesar (I–VII) and Aulus Hirtius (VIII), edited by T. Rice Holmes, Oxford, Clarendon Press, 1914. [Perseus Digital Library](https://github.com/PerseusDL/canonical-latinLit/blob/master/data/phi0448/phi001/phi0448.phi001.perseus-lat2.xml), Trustees of Tufts University. Gregory Crane, principal. Prepared under the supervision of Lisa Cerrato, William Merrill and David Smith with National Endowment for the Humanities support.

The [source TEI](https://raw.githubusercontent.com/PerseusDL/canonical-latinLit/master/data/phi0448/phi001/phi0448.phi001.perseus-lat2.xml) and the LanguageOS adaptation in [sections.tsv](sections.tsv) are licensed under [Creative Commons Attribution-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/). The Perseus [repository](https://github.com/PerseusDL/canonical-latinLit) requests that modifications be offered back. No endorsement is implied.

The edition is `urn:cts:latinLit:phi0448.phi001.perseus-lat2`, Git blob `8313007609bcfe2e37ddc1296ff958fc8e1f779f`. Each line stores one source address followed by a tab and the normalized text of that section. The import removes layout, headings and markup, keeps the text inside additions and sic tags, collapses whitespace and represents the final lost text as […]. All 2,150 sections are preserved. The preface is 8.0. The source numbering jumps from 6.24.4 to 6.24.6 and from 7.58.3 to 7.58.5.

Run `python3 tools/import_gallic_war.py path/to/phi0448.phi001.perseus-lat2.xml` from the project root to rebuild from that exact source. The application reads the installed data offline. Keep the current normalized byte sequence stable for annotations. Use a distinct manifest id for a separately distributed edition.
