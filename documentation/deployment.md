# LanguageOS deployment

[Architecture](architecture.md) · [Resource publishing](book-packages.md) · [Desktop guide](guide.md)

## Current state

[Catalog revision 13](https://languageos-library.languageos-library.workers.dev/catalog.json) is live with 43 packages. It adds a German-language Latin course, grammar and dictionary, Luther’s German New Testament and explicit teaching languages for White and D’Ooge. Revision 12 added [White, classical readers, translations and independent references](classics.md). Revision 11 withdrew the generated course from revision 10 and removed its archive from both buckets.

Revision 4 added four Latin starter books. Revision 5 introduced *Latin for Beginners* as the first [structured publication](structured-publications.md). Revision 6 introduced [book typography](book-packages.md#book-typography). Revision 7 introduced version 1.2.0 with [opening Desk layouts](book-packages.md#the-opening-desk), lesson tracking and word joiners in the publication index. Revision 8 introduced [tables](book-packages.md#tables) in version 1.3.0. Revision 9 added unboxed tables and [diagrams](book-packages.md#diagrams) in version 1.4.0, which requires style schema 3. The Rust Desk uses the [Library address](../data/library-origin.txt) by default. The [guide](guide.md#study-latin-for-beginners) covers installation and Study.

The Neon project `languageos` uses Singapore, the main branch and the `neondb` database. The `languageos-library` Worker serves public files from the private `languageos-library` R2 bucket. Only the publication route reads Neon and the separate private `languageos-staging` bucket. Both buckets were provisioned with the APAC location hint. Neither requires a public bucket URL.

The website lives in `docs/`. All project guides and screenshots live in `documentation/`. The [GitHub repository](https://github.com/markusmoenig/LanguageOS) uses `main`. Cloudflare serves the website and API together. GitHub Pages is unused.

## GitHub Actions

[LanguageOS checks](../.github/workflows/checks.yml) runs the Rust checks on Linux, tests the Library and contributor portal, builds the website and checks the Worker bundle on pushes to main and pull requests. Jobs use read-only repository access. No production credentials are needed.

Run [Desktop test builds](https://github.com/markusmoenig/LanguageOS/actions/workflows/desktop.yml) manually for macOS on Apple silicon and Intel, Linux x64 and Windows x64. The [workflow](../.github/workflows/desktop.yml) creates test binaries and includes the Gentium font licence. Extract the artifact and its inner ZIP into a writable folder. Portable ZIPs expire after seven days, the Mac disk image after fourteen. The Mac job uses [Developer ID signing](#mac-signing). Windows and Linux have no platform signing step. The workflow does not publish a release.

## Deployment and credentials

The one-time [bootstrap script](../backend/deploy-library.mjs) set the password for [los_publisher](../backend/publisher-role.sql), checked that it could read `library.latest` and deployed `DATABASE_URL` and `PUBLISH_TOKEN` as [Worker secrets](https://developers.cloudflare.com/workers/configuration/secrets/). The Worker has no owner credentials. The publishing token is also stored in the Git-ignored, owner-only file `.local/publish.token`. Protect it separately from the catalog signing key. Never ship either file in the desktop application or website.

Do not rerun the bootstrap script to update code. From `backend/`, use `npm ci`, `npm test`, `npm run check` and then `npm run deploy` for a Worker change. Content releases require no Worker deployment. The initial endpoint uses workers.dev and the prototype signing key. Plan a dedicated release key and domain before production distribution.

## Publishing a Library revision

1. Check the [Library content policy](publishing.md#library-content-policy) for every new or changed release. Prepare the approved snapshot with the [Rust publisher](book-packages.md#building-a-catalog). The sample signing key is for development. Keep the private key outside the served directory and outside Git. Use a separate release key before distributing a production client.
2. From `backend/`, run `node stage.mjs` to check the signed inputs locally. Then `node stage.mjs --remote` copies the listed archives into private staging.
3. After review, an administrator runs [the approval script](../backend/approve.mjs) from `backend/` with the signed revision number, for example `node approve.mjs 3` for revision 3. It verifies the signature and uses the signed-in Neon CLI to obtain the database owner connection in memory. It inserts the exact document into [library.snapshots](../backend/schema.sql) using a parameterized query. Each new snapshot requires a higher revision. Repeating approval of the same latest document is safe.
4. Run `node publish.mjs --promote` from `backend/` to publish the latest approved Neon document. The [Worker](../backend/worker.mjs) verifies its signature, copies staged objects with R2 checksum validation and changes `catalog.json` last. Repeating the same publication is safe.
5. Run `node publish.mjs` without flags to verify public access, the signed catalog and every archive against the local release. This check sends no token. Public GET and HEAD requests for the catalog and digest-named archives do not access Neon.
6. From the repository root, run `cargo test --locked --lib live_ -- --ignored`. The tests use temporary homes, install D’Ooge’s course, both Caesar editions, the Greek and English New Testaments and three standalone reference works over HTTPS and check the saved Desks offline. For a manual check, use a fresh directory as `LANGUAGEOS_HOME` and follow the [Desktop guide](guide.md#try-it).

For community editions, follow the [editor checks](contributing.md#from-review-to-publication) before staging and record publication after promotion. Job batching and monitoring remain future work. The Worker currently processes the whole snapshot in a single request.

## Website and application downloads

The LanguageOS GA4 property (571870899) uses web stream 16645961503. Keep enhanced measurement off. [Website analytics](../docs/analytics.js) runs only on the production homepage, Library and download page. The `file_download` event records a desktop link click and identifies the build in `link_text` and `file_name`. GitHub counts file requests separately, including automated downloads. Neither metric establishes successful installs.

The site loads the Google tag directly without a regional lookup or banner. A saved opt-out, Global Privacy Control or Do Not Track disables analytics. [Privacy](https://languageos.org/privacy#analytics) lets visitors change their browser preference without loading Google.

The [website](https://languageos.org/) runs on the `languageos` Worker. DirectNIC is the registrar. Cloudflare hosts DNS and manages the certificates and records for both Worker custom domains in [portal.jsonc](../backend/portal.jsonc). Use `https://languageos.org` as the Neon Auth trusted origin. The website redirects links from `www` and the original Workers address to the HTTPS root domain with the same path and query. Forms and uploads only accept same-origin requests on that root domain. Browser storage and cookies belong to each origin, so saved web passages and contributor sessions do not transfer between hosts. Desktop notes and downloads are unaffected.

The desktop catalog keeps its separate address in [library-origin.txt](../data/library-origin.txt). The live catalog comes through a service binding to `languageos-library`. The [browser Library](https://languageos.org/library) and the home page use the same catalog and filters. Edition URLs use the package ID. The site build indexes embedded tool names from the approved package archives, keyed by SHA-256. Rebuild after publishing a structured course to expose its tools and script window in the browser. A same-origin package path serves the immutable ZIP through the public Library binding. The website has no access to private submissions through this route.

Static assets include the website, prepared reading samples, three Desk screenshots, five widget close-ups and the contributor client. To refresh the close-ups, run `cargo test --locked --lib gpu::tests::render_readme -- --ignored` on a machine with a graphics adapter. Review the five `target/widget-*.png` files and copy them into `documentation/`. Build from the repository root with a current Node.js installation.

```sh
npm ci --prefix backend
node tools/build-site.mjs
cd backend
npm test
npx wrangler deploy --config portal.jsonc --dry-run
npx wrangler deploy --config portal.jsonc
node site-smoke.mjs
```

The smoke test uses Chrome. It checks the published layout, catalog coverage, edition navigation, a package digest, sample interaction and anonymous access restrictions, then intercepts account and submission traffic in the test browser. It sends no emails or contributions. Verify real signup, code delivery, password reset and an approved human-authored contribution before an open contributor launch.

### Admin email notifications

The portal sends an alert to `markus@moenig.io` after it saves a website or Desk submission or a website feedback message. Cloudflare Email Sending must be active for `notify.languageos.org` and the destination must be verified. The `ADMIN_EMAIL` binding in [portal.jsonc](../backend/portal.jsonc) restricts delivery to that address. No email API key is required.

The email links to the item in [Library Admin](https://languageos.org/admin). The link carries an item ID and requires editor access. Contributor details, submitted files and feedback stay out of the email. The Feedback view lists the latest 200 messages.

The Worker sends in the background and retries explicit temporary errors twice. A permanent failure leaves the item in Admin and logs `Admin notification failed` with its type, ID and error code. Check Cloudflare Email Sending activity for delivery status. Run `npm test` and `node admin-smoke.mjs` in `backend/` after building the website to exercise notifications and links without sending real email.

The [initial setup](../backend/portal-setup.mjs) created the [community tables](../backend/portal.sql), [limited login](../backend/portal-grants.sql) and Worker secret `PORTAL_DATABASE`. Use the normal deploy command above to preserve the secret. The private `languageos-submissions` R2 bucket is separate from staging and public distribution. Only verified Neon Auth sessions can submit. The preview uses Neon’s shared test mail service. Configure a production sender following the [Neon Auth checklist](https://neon.com/docs/auth/production-checklist) before broad recruitment. If the hostname changes, update the trusted origin in Neon Auth, Worker configuration, social preview URL, smoke test and public links.

See [editor access](contributing.md#editor-access) for reading feedback, granting access and publishing approved uploads. Preserve community editions when preparing a curated snapshot. A pending delivery blocks the next snapshot. Commercial sales and automatic desktop release builds remain planned.

### Mac signing

The [Mac job](../.github/workflows/desktop.yml) runs on `main` as part of **Desktop test builds**. It produces a universal application for macOS 12 or later, a stapled DMG, a signed Sparkle appcast and two notarized standalone executables in the portable ZIPs. The bundle uses [Sparkle](https://sparkle-project.org/documentation/) for manual and automatic checks. It never uses the standalone binary replacement code.

The `mac-release` GitHub environment permits only the `main` branch. Treat changes to the workflow and packaging scripts as privileged. The signing step imports the Developer ID Application certificate into a temporary keychain on a GitHub-hosted Mac and submits both the DMG and the standalone binaries to Apple. A failure stops artifact upload. Store these values as environment secrets only.

- `LOS_MAC_P12` and `LOS_MAC_P12_PASSWORD` hold the base64-encoded signing identity and its password.
- `LOS_MAC_API_KEY`, `LOS_MAC_API_KEY_ID` and `LOS_MAC_ISSUER` hold the base64-encoded Apple API key, its ID and issuer.
- `LOS_MAC_SPARKLE_KEY` is the LanguageOS Sparkle private key. Back up `.local/sparkle.key` securely offline. Its public counterpart is [mac-update-key.base64](../packaging/mac-update-key.base64). Keep the same Sparkle key when renewing Developer ID.

### Public desktop downloads

The [Download page](https://languageos.org/download) is built from the signed [portable feed](https://languageos.org/updates/stable.json) and [Mac feed](https://languageos.org/updates/mac/appcast.xml). Both must describe the same release. Both the Rust client and the site builder verify the feed against [the desktop public key](../data/updates.pub). Keep the matching private key in `.local/updates.key` with owner-only access, backed up securely offline. Never put it in Git, the website, GitHub Actions or the Library publisher.

1. Set a new stable Cargo version, update the lockfile, commit and run **Desktop test builds** on that commit. Check all jobs and their source SHA. Download the four artifacts, for example with the following commands.

```sh
gh run download "$RUN_ID" --dir ".local/builds/$RUN_ID"
(cd ".local/builds/$RUN_ID/LanguageOS-mac-universal" && shasum -a256 -c SHA256SUMS.txt)
mkdir -p ".local/candidates/$RUN_ID"
cp .local/builds/"$RUN_ID"/*/LanguageOS-*.zip ".local/candidates/$RUN_ID/"
cargo run --locked --example update_feed -- --check ".local/candidates/$RUN_ID"
```

2. Test the builds. Check the stapled ticket and assess the disk image with Gatekeeper. Preserve the executable, `LICENSE`, `SOURCE.txt` and `Gentium-OFL.txt` at ZIP root. The updater targets the standalone executable. Sparkle updates the app from the disk image.
3. Attach the final `LanguageOS-X.Y.Z.dmg`, `LanguageOS-macos-arm64.zip`, `LanguageOS-macos-x64.zip`, `LanguageOS-linux-x64.zip` and `LanguageOS-windows-x64.zip` to a GitHub release tagged `vX.Y.Z` at the tested commit. Check the final ZIPs again. Publish the release and verify that the five public assets match those bytes. The GitHub release workflow produces a website preview artifact only.
4. Sign the exact final archives locally. Set `REVISION` to the reviewed 40-character commit SHA. Signing checks the source revision, version and target across all four builds and refuses to reuse a published version.

```sh
cp ".local/builds/$RUN_ID/LanguageOS-mac-universal/appcast.xml" docs/updates/mac/appcast.xml
cargo run --locked --example update_feed -- --sign ".local/candidates/$RUN_ID" "$REVISION"
node tools/build-site.mjs
```

5. Review and commit both `docs/updates/stable.json` and `docs/updates/mac/appcast.xml`. Deploy the website Worker using the commands above with the default site build. The build verifies both feed signatures and requires matching versions. The Worker routes `/updates/mac/LanguageOS-X.Y.Z.dmg` to the same GitHub release as the ZIPs. Verify with `cargo run --locked --example update_feed -- --check-live` and test an upgrade from the preceding portable release. Keep old assets available. Correct a bad release with a higher version.

The Worker redirects `/updates/vX.Y.Z/LanguageOS-<platform>.zip` to the corresponding release asset in `markusmoenig/LanguageOS`. For a website preview only, pass a saved GitHub release response to `node tools/build-site.mjs`. This previews links without changing the signed feed.

## Website and Desk news

Edit [docs/news.json](../docs/news.json) once for both surfaces. Prepend dated posts in descending order with a unique HTML anchor ID, ISO date, category, title and plain text body. Optional actions are `editor` and `download`. Group optional editions by language and use the published catalog IDs. The Desk accepts up to 32 posts and 128 KiB. Archive older posts before exceeding those limits.

Run `node tools/build-site.mjs` to render the homepage and copy the feed unchanged to `/news.json`. After a website deployment, verify that the served file matches the source. The Desk bundles a copy at build time, fetches newer posts over HTTPS and keeps a local copy for offline use. A news post neither publishes an edition nor changes a signed application update feed.
