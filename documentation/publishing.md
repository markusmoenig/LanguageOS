# Publishing texts, translations and reference tools

[Authoring guide](guide.md#write-and-translate) · [Resource format](book-packages.md) · [Work and edition identity](books-and-references.md)

## Library content policy

The Library accepts human-authored works only. Do not publish AI-generated content, including supplementary teaching material or inferred annotations. Identify the author, edition, source, license and distribution rights for each contribution. A public-domain source covers the original work. Review later editions, translations and supplementary material separately.

Use importers for transcription, indexing, typography and layout. Check lessons, tables, diagrams, vocabulary and exercises against the source. Record gaps and hold unverified material out of the release. A valid signature verifies the catalog’s origin and integrity. Editorial review establishes where the content came from.

## Available offline

A contributor can prepare an original book, a translation, a dictionary or a grammar using the same editor. Saving creates a local draft. The Library can open exported folders directly. Use **Share → Submit for review** to send a finished Community edition directly from the Desk or use the [contributor website](contributing.md). Editing and local export work offline.

A translation gets a new edition ID and shares a work ID with its original. Its source edition ID, translator, target language, license and version travel with it. The translator can publish one section and add others later. The source text stays in its own package. A reader with both resources can open them side by side. A reader who has only the translation can still read and cite it.

A dictionary can serve every relevant book on the Desk. It has its own identity, headword index, language metadata and rights. A grammar is a citable reference book. A translation of a grammar can be associated with it using the same work ID.

## Preparing a release

1. In **Rights**, choose the intended distribution. **Private** is the default. **Community** and **Commercial** indicate the intended channel. A separate license field records the terms.
2. Supply author, title, language, version, source, rights holder, attribution and license. Translations additionally need a named translator and the source license. Identify the exact source edition when known. Keep original authors, editors, translators and publishers in their own fields.
3. Inspect **Share**. For a local copy, choose **Export package**. The package contains all written passages, including work in progress. A partial translation omits blank passages and preserves its source references. A dictionary contains the full entry list. Private annotations, lookup history and Desk layout stay in the local session.
4. Confirm distribution rights and choose a destination. The editor writes a readable directory and checks that the reader can reopen it. Existing editions at the same destination are protected from replacement. Use a separate destination for a new build.

The checks establish that required fields are present. A reviewer must assess the contributor’s permission to distribute each component. The current export is suitable for a local review copy. Anyone with that folder can read its contents.

## Proposed online workflow

Keep the Desk useful without an account. Use **Library** for public resources and **Local** for downloads, imports and drafts. Add **My Publications** for contributors. The [LanguageOS architecture](architecture.md) describes the deployed services and future expansion.

| Record | Owner | Purpose |
| --- | --- | --- |
| Work and reference scheme | Catalog maintainers with contributor input | Associate editions and resolve passage references |
| Edition | Contributor or publisher | Identify the language, version family, credits and relationship to other resources |
| Release | Publisher and review service | Freeze the exact payload, revision, contributor record, attribution, license and coverage |
| Offer | Verified publisher | Set price, currency, territory, sales channel and included editions |
| Entitlement | Store or distribution service | Record which releases a reader may install or restore under the offer |
| Library copy | Reader | Keep reading positions, settings, notes and private drafts on the reader’s device |

### From a draft to a listing

1. The contributor chooses one release, inspects the full file list and sample passages, and explicitly submits a private review copy. Give the contributor control over the public display name. Keep contact details and permission documents separate from the public package.
2. The service associates the submission with an authenticated contributor. Check allowed files, sizes, format, stable IDs, references, credits and declared dependencies. Reject executable content and unexpected files. Detect ID conflicts and require ownership before updating a listing.
3. Review source permissions, any rights for reused components, attribution and sample coverage. A separately licensed source or dictionary stays outside the submission. For a commercial listing, verify the publisher and review the intended terms of sale, support, offline use and permitted excerpts.
4. Publish the approved immutable release and a searchable record. Show language, contributors, date, source, license, price if applicable, and whether the text is complete. Let readers report problems. Preserve a review trail for corrections and withdrawals.
5. Treat updates as separate releases. Keep a prior revision available for its existing annotations where permitted, and offer reviewed passage mappings for moving notes. A changed price or listing description leaves citations untouched.

### Example of a paid dictionary

A publisher submits a Latin–German dictionary. The publisher provides its indexed entries, source and target languages, attribution, license and a small approved sample. A future importer can support richer senses, morphology and cross-references alongside the current TSV adapter.

The catalog displays the sample. The reader purchases the relevant offer once. The distribution service verifies the transaction, records the entitlement and delivers the permitted release. The Desk installs it once. The user can open several independent dictionary windows, keep a result on a sticky note and look up a new word in any Latin reader. Offline lookup uses the installed index.

A full commercial release needs a delivery and offline-access design agreed with its publisher before accepting files. Define restoration, updates, refunds, quotation limits and how long offline access lasts. Keep the public catalog, sample and downloadable payload separate. A self-declared commercial flag cannot grant access. Never include paid entries in a shared Desk by default. A shared layout should identify the required resource and let recipients obtain it separately.

### Example of a community translation

A contributor releases only Caesar 1.1.3 in German. The catalog can show coverage of one section and associate it with the Latin edition. When a reader visits 1.1.1 the German reader indicates that there is no match. At 1.1.3 it follows the Latin automatically. A future release can extend coverage without changing the work ID or the original Latin package.
