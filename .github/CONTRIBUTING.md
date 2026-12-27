# Contributing to LanguageOS

[Try a passage](https://languageos.languageos-library.workers.dev/#read) or [run the desktop prototype](../documentation/guide.md#try-it). Tell us which languages you work with and what you keep open while you read. [Private feedback](https://languageos.languageos-library.workers.dev/#feedback) goes to the editors.

## Reading and Library contributions

Use [GitHub Issues](https://github.com/markusmoenig/LanguageOS/issues/new/choose) for public bug reports, feature ideas and corrections. Include the edition, language and passage reference for a text issue. Please leave personal notes, email addresses, unpublished work and credentials out of public reports.

Submit new books, translations, dictionaries and grammars through the [contributor portal](https://languageos.languageos-library.workers.dev/contribute). Read the [submission guide](../documentation/contributing.md) and [content policy](../documentation/publishing.md#library-content-policy) first. Only human-authored works with traceable sources and redistribution rights can enter the Library. Keep private rights evidence in the portal.

## Software and Library contributions

Contribute original code under [MPL 2.0](../LICENSE). Mark new source files with an `SPDX-License-Identifier: MPL-2.0` comment. Preserve third-party notices. The software license does not replace the terms of any Library resource. Use the submission process above for editions and their rights information.

## Development

Use current stable Rust with Cargo, rustfmt and Clippy. Read [AGENTS.md](../AGENTS.md) and the [architecture overview](../documentation/architecture.md). Run the following from the repository root for changes to the Desk.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked
```

For the website or backend, use Node.js 24 and npm. These checks work without cloud credentials.

```sh
npm ci --prefix backend
npm test --prefix backend
node tools/build-site.mjs
```

Keep changes focused. Include a short explanation of what a reader can now do and how you tested it. For visible changes, include a screenshot without personal material. Update the guide and any affected README screenshots. Never commit local Desk sessions, signing keys or deployment tokens.
