# Publication Editor

The website build includes a textbook editor at `/editor`. It works without an account. A standalone HTML copy can also run entirely offline. Both versions read and save the same draft files.

![The browser editor with a Greek alphabet table and Desk preview](publication-editor.png)

The illustration uses an excerpt from John Williams White’s [The First Greek Book](https://daedalus.umkc.edu/FirstGreekBook/), digital edition by Jeff Rydberg-Cox at the University of Missouri–Kansas City, [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/).

## Prepare a lesson

Enter the book title, author and both languages. The study language belongs to the text. The explanation language belongs to the commentary and dictionary. Select a suggestion or use its language code. Open **Source & rights** to record the exact source, licence, rights holder, public credit and edition version.

Each lesson has a printed heading. Add blocks in reading order. Use the arrows to move a block. Each nonempty line of a paragraph becomes a separate reference. Grammar, exercises, vocabulary, commentary and script blocks need a topic heading and the source text. These become tools with links to the original paragraphs. Grammar and exercises follow the lesson. The script guide stays available as you read.

Each dictionary block holds one headword and definition. A table uses the first row for headings. Paste tab-separated cells from a spreadsheet or edit them individually. Choose **Reader only** or assign a topic and heading to share that table with a tool. An edition needs at least one study tool.

Choose the opening lesson and a column for each window. **Closed** leaves that tool available to open later. The preview shows relative placement. The desktop fits the arrangement to the screen and can use a compact layout when space is limited. Readers can move their windows independently.

## Save and share

- **Save draft** downloads a local `.losdraft` file. Keep it for editing. No server stores a copy. Reopen it for revisions and increase the version under **Source & rights** before resubmission.
- **Export edition** downloads a ZIP containing a `.losbook` directory. References are derived from lesson and block order. Moving paragraphs in a published book can change their references. Check these before revising a shared edition.
- On the contributor page, choose **A Publication Editor draft** to compile the draft locally. You can also select **A LanguageOS export** and provide the unzipped folder. Preview the files and supply rights evidence. Only **Submit for review** sends the edition. [Contributor guide](contributing.md)

The editor creates new structured books and reopens its own drafts. Existing third-party packages, scans and arbitrary word processor files need separate preparation. Never fill missing text with generated material.

## Build and check

From the repository root with the backend dependencies installed, run the following commands.

```sh
node tools/build-site.mjs
node tools/offline-editor.mjs
cargo build --locked --example catalog
cd backend
npm test
node editor-smoke.mjs --capture
```

Open `target/LanguageOS-Editor.html` for offline editing. The smoke test uses local Chrome and intercepts the website and account requests. It compares browser and offline exports, previews a draft, checks the language codes and validates the exported package with the Rust reader. The capture flag refreshes this guide’s screenshot.
