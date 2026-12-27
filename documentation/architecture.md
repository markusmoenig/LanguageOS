# LanguageOS architecture

**Decision** — Use Neon Postgres and Neon Auth for the managed Library, Cloudflare Workers for the API, and Cloudflare R2 for package storage and catalog delivery. The website and review console use Workers Static Assets. GitHub Actions runs [checks and on-demand desktop builds](deployment.md#github-actions). Portable builds check the [signed desktop feed](deployment.md#public-desktop-downloads) on languageos.org.

**Status** — The Desk uses a [signed catalog](book-packages.md#building-a-catalog), compressed resources, local search, manual updates and recovery. The [deployed Worker](deployment.md) publishes approved snapshots from Neon in Singapore and serves the catalog and books from private R2 storage. Readers need no account. The [contributor portal](contributing.md) uses verified Neon Auth accounts, private uploads and editorial review. The diagram below shows the longer-term design, including direct R2 delivery and automated desktop releases.

[Product concept](concept.md) · [Package format](book-packages.md) · [Books and references](books-and-references.md) · [Publishing and rights](publishing.md)

## What happens when someone opens the Library?

A reader can install Caesar in Latin and English, disconnect, and continue reading both editions with a local dictionary. Selecting a word, writing a note or adjusting the English section boundary makes no network request. A newly published translation appears when the reader next refreshes the catalog. It requires no new desktop build if the installed reader supports its format.

The application and its contents have independent release cycles. The public catalog is a downloadable snapshot. The online database handles editorial work. Each reader owns their local library and Desk.

```text
Application releases

  GitHub Actions ──► reviewed ZIPs + signed update feed ──► desktop updater
                              │
                              └──► website downloads

Library publishing

  Contributor ──► private upload ──► validation ──► admin review
                         │                │              │
                     private R2           └─────┬────────┘
                                        Workers API
                                             │
                                    Neon Postgres + Auth
                                             │ approval
                                             ▼
                                  release publisher
                                             │
                                             ▼
                               public R2 + custom domain
                                  │                  │
                           catalog snapshots    package archives
                                  │                  │
                                  ▼                  ▼
  Rust Desk ◄────────── local search index + installed resources
      │
      └──► private notes, corrections, drafts and arrangements
```

## Application distribution

Keep the cross-platform application and the online Library in the same repository initially. Build and deploy them independently.

- **Desktop.** The Rust core owns text, references, the Library, Desk interactions and rendering. The default desktop host uses winit and wgpu on macOS, Windows and Linux. Keep network checks, downloads, validation and indexing off the rendering thread.
- **Apple.** The [iPad development host](../apple/DeskApp.swift) passes a Metal layer and input to the [Rust bridge](../src/ipad.rs). The static library builds without the desktop host and uses the same renderer, signed catalog and package loader. Each distribution channel owns its application updates.
- **Releases.** GitHub Actions produces four portable ZIPs. The maintainer checks and signs the release index locally. The website build and the desktop updater verify that index. The website Worker serves the index and redirects versioned downloads to GitHub Releases. A portable build checks in the background, asks before downloading and replaces its executable on a clean exit. It retains one backup.
- **Trust.** The Desk pins a dedicated Ed25519 public key, accepts only a higher stable version and checks the ZIP size and SHA-256 digest before extracting the expected executable. Library keys cannot authorize software updates. The feed currently has one key and no expiry or key rotation. A stale feed can delay an update. The [macOS workflow](deployment.md#mac-signing) signs and notarizes the Mac builds. Sparkle checks the universal application against its own signed feed, independently of the portable binaries.

## Service responsibilities

| Component | Responsibility |
| --- | --- |
| [Neon Postgres](https://neon.com/docs/serverless/serverless-driver) | Authoritative catalog records, contributor ownership, moderation, release history and pending publication jobs |
| [Neon Auth](https://neon.com/docs/auth/overview) | Contributor and reviewer sign-in and sessions. LanguageOS assigns roles and language scopes |
| [Cloudflare Workers](https://developers.cloudflare.com/workers/) | Verify sessions, enforce permissions, issue upload grants, record review decisions and coordinate publication |
| Private R2 storage | Incoming submissions, frozen review copies and restricted materials. Keep rights evidence separate from distributable files |
| [Public R2 storage](https://developers.cloudflare.com/r2/buckets/public-buckets/) | Approved public archives, previews and catalog snapshots, served through a cacheable custom domain |
| [Workers Static Assets](https://developers.cloudflare.com/workers/static-assets/) | Project website, contributor portal and admin console. All privileged actions go through the API |
| Local Desk | Installed resources, cached catalog, search, annotations, highlights, drafts, alignment moves, lookup history and window state |

Only the backend holds database credentials and storage keys. The desktop knows the LanguageOS catalog format, package format and API. Keeping provider-specific code on the server lets us move the catalog or storage later.

## Catalog and identity

A language is a way to browse the collection. The same resource can appear in many places. A Latin–German dictionary appears under both languages, and a reader comparing three Bible editions can install each independently. Language and script identifiers stay separate from translated display names and the Desk's interface language.

| Record | What it identifies |
| --- | --- |
| Language and script | Names, aliases, writing systems and supported capabilities. Resource links indicate original, translation, headword or definition language |
| Work and reference scheme | A work shared across editions, its citation systems and any reviewed mappings between systems |
| Resource or edition | Stable ID, kind, owner, credits, languages, source relationships and dependencies |
| Release | Immutable release ID, version, archive digest, size, format requirements, coverage, license, attribution and reading-text revision where applicable |
| Submission and review | Private candidate, contributor, evidence, validation report, decision, reviewer, timestamps and reason |
| Catalog snapshot | A numbered set of public listings pointing to specific approved releases |
| Offer and entitlement, later | A publisher's terms and a reader's right to install or restore a purchase |

Use the existing manifest fields `work`, `id`, `scheme` and `version` for their documented purposes. Keep online ownership, review history and storage locations outside the installed manifest. A release can change the alignment map while the reading text stays identical. Preserve the distinction between the archive digest and the text revision used by notes and exact citations.

Start with books, translations, dictionaries and grammars. Extend the catalog to cover script charts, morphology data, interface translations, alignment maps and prepared Desk layouts. Authors can propose a language or script during submission. New rendering or analysis capabilities may require a future app release. Ordinary texts require no generated annotations.

## Browse, install and update

Each movable browser has independent history. New browsers open on **Library → Books**. Books, dictionaries and grammars have separate lists in every destination. A translation appears under its original work when both are available.

| Destination | Reader action |
| --- | --- |
| **Local** | Open installed packages and local imports, including private material |
| **Library** | Browse public releases, inspect sources, licenses, coverage and previews, then install |
| **My Publications** | Sign in to submit a selected resource, respond to review and publish revisions |
| **Updates** | Compare installed releases with compatible revisions and choose what to install |

### Public delivery

Phase 1 uses a single signed `catalog.json` with inline resource records and `packages/<sha256>.losbook.zip` archives. Search runs on the client. As the collection grows, split indexes by language. The following paths illustrate the proposed larger catalog.

```text
catalog.json
snapshots/42/languages/la.json
snapshots/42/languages/en.json
packages/<edition-id>/<release-id>.losbook.zip
```

The small root catalog identifies the schema version, snapshot number, language indexes and their digests. Each index carries searchable metadata, release IDs, compatibility requirements, download paths, byte sizes and digests. Deduplicate results by resource and release ID. Cache indexes on disk so searches and filtering work offline. Use conditional refreshes and retain the last verified snapshot if a refresh fails.

The initial public download goes through a Worker and needs no account or database query. Direct delivery from R2 on a custom domain would also remove the Worker invocation per book. The Latin and English indexes can both refer to McDevitte's translation of work `phi0448.phi001`. There is one archive for that release.

### Safe installation

1. Check the catalog signature, format support, dependencies and available space. Show the reader the download size, license and any missing capabilities.
2. Download to a temporary location, verify the archive against the catalog and unpack within explicit size and path limits. Run the same Rust package validation used for local imports.
3. Activate the new package atomically. The proposed ZIP is a transport wrapper around the existing `.losbook` directory, including dictionaries using the entries format. Keep one active release per edition in the scanned Library. Store recovery copies outside that directory.
4. If installation fails, leave the installed release active. When an update succeeds, record only the active releases and discard superseded local archives. Keep notes attached to the exact text each reader annotated.

## Contributing and administering

The initial administrator manages all languages through a web console. Later, trusted editors can review submissions for specific languages. Contributors control their own drafts and can submit updates to editions they own. Readers can report issues. Only authorized reviewers can approve, reject or withdraw releases.

The current [submission workflow](contributing.md) sends small, self-contained editions from the Desk or website through the website Worker. Browser login uses Neon Auth. A Desk generates a random credential in memory and the Worker stores its digest. A verified user connects the Desk with a single-use ten-character code that expires after ten minutes. The connection permits submission for up to eight hours. Only the browser session permits viewing private history, approving submissions or editing an account. The following design describes the planned expansion for large uploads.

1. **Prepare.** The author previews a local export and explicitly selects what to submit. Collect the author, translator or editor, source, dates, license, rights holder, attribution, version and coverage as appropriate. Keep private annotations, other books and account details out of the export.
2. **Upload.** A Worker checks identity, ownership and quotas, creates a submission and issues a [short-lived R2 upload URL](https://developers.cloudflare.com/r2/api/s3/presigned-urls/) for one private object. The client uploads directly. Freeze a private copy and record its digest before validation so a subsequent upload cannot replace reviewed bytes.
3. **Validate.** Check the archive, allowed files, expanded size, paths, manifest, stable IDs, references, dependencies and declared coverage. Reject executable content. Run large dictionary and archive checks in a separate isolated job using the Rust validator. Follow [OWASP's upload guidance](https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html) and respect [Worker runtime limits](https://developers.cloudflare.com/workers/platform/limits/).
4. **Review.** Show sample passages, differences from the prior release, validation results and rights evidence. The administrator can request changes, reject with a reason or approve the exact reviewed revision. Changes return to validation. Record each decision.
5. **Publish.** Record approval and a pending job together in Postgres. The publisher verifies the approved digest, copies the public package, writes immutable indexes and updates the signed root catalog last. Serialize snapshot publication and make retries safe. Mark the release live once the root points to it.
6. **Correct or withdraw.** Publish fixes as new releases. For a withdrawal, remove the listing from the next snapshot, disable the affected download and purge cached copies as appropriate. Retain the review history. Previously downloaded files can remain on readers' devices.

The admin console also manages language names, duplicate works, contributor permissions, outstanding reports, failed jobs and release history. Keep contact details and permissions evidence out of public indexes.

### Example — submitting a better alignment

A reader moves the English marker for Caesar 1.1.2. The Desk saves this locally. A future **Submit alignment corrections** action would preview only the selected changes, with the source references, translation revision, base map and proposed offsets. The reviewer compares both passages. An approved correction can ship initially as a new translation release containing an updated `alignment.tsv`. A later catalog can distribute a map independently against exact compatible revisions. Personal notes and unrelated corrections stay on the device.

### Commercial resources later

Keep the public listing and authorized sample separate from a restricted payload. A future publisher agreement defines price, territories, quotation rights, offline use, updates and restoration. The backend verifies an entitlement before granting access. Shared Desks reference the resource by ID. Defer payments and commercial delivery until a publisher agrees to the terms. The current local package format is readable by anyone holding a copy.

## Cost, recovery and rollout

Aim to start within the providers' free allowances. A free launch depends on usage. Monitor database compute and transfer, Worker CPU and request counts, R2 storage and operations, including old releases and abandoned submissions. Set alerts and expire unused uploads. For scale, 10,000 downloads of a 50 MB dictionary transfer about 500 GB. [R2 pricing](https://developers.cloudflare.com/r2/pricing/) includes free direct egress, while storage and requests are metered. Review [Neon pricing](https://neon.com/pricing) and [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/) before launch.

Back up the Postgres records and release objects independently. Test restoring them and rebuilding the public catalog. A publishing outage should leave the last catalog readable. A complete network outage should leave installed resources, local imports and personal work usable.

### Implementation order

1. **Complete.** The local Latin and English catalog tests cover discovery, local search, offline reading and failed updates.
2. **Complete.** The Worker published Neon revision 2 to private R2 storage. A fresh Desk installed both editions over HTTPS and reopened the saved parallel readers offline.
   - **Phase 2.5 complete.** Revision 3 adds two independent downloads, Whitaker’s WORDS and Bennett’s *New Latin Grammar*. The Library filters by kind and language, groups translations under books and recommends matching references. **Study** opens the reader with installed tools. All lookups and grammar searches run locally.
3. **Contributor accounts and uploads.** Revision 14 uses structured language tags. The Desk and website submit to the same private review queue. Separate alignment corrections still need an end-to-end workflow.
4. Portable builds, signed feed verification and desktop updates are implemented. Finish platform signing and publish the first release. Test that a content release needs no application rebuild.
5. Expand supported resource types, language-specific moderation and shared Desks as demand grows.
