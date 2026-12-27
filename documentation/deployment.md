# LanguageOS deployment

[Architecture](architecture.md) · [Resource publishing](book-packages.md) · [Desktop guide](guide.md)

## Current state

[Catalog revision 13](https://languageos-library.languageos-library.workers.dev/catalog.json) is live with 43 packages. It adds a German-language Latin course, grammar and dictionary, Luther’s German New Testament and explicit teaching languages for White and D’Ooge. Revision 12 added [White, classical readers, translations and independent references](classics.md). Revision 11 withdrew the generated course from revision 10 and removed its archive from both buckets.

Revision 4 added four Latin starter books. Revision 5 introduced *Latin for Beginners* as the first [structured publication](structured-publications.md). Revision 6 introduced [book typography](book-packages.md#book-typography). Revision 7 introduced version 1.2.0 with [opening Desk layouts](book-packages.md#the-opening-desk), lesson tracking and word joiners in the publication index. Revision 8 introduced [tables](book-packages.md#tables) in version 1.3.0. Revision 9 added unboxed tables and [diagrams](book-packages.md#diagrams) in version 1.4.0, which requires style schema 3. The Rust Desk uses the [Library address](../data/library-origin.txt) by default. The [guide](guide.md#study-latin-for-beginners) covers installation and Study.

The Neon project `languageos` uses Singapore, the main branch and the `neondb` database. The `languageos-library` Worker serves public files from the private `languageos-library` R2 bucket. Only the publication route reads Neon and the separate private `languageos-staging` bucket. Both buckets were provisioned with the APAC location hint. Neither requires a public bucket URL.

The website lives in `docs/`. All project guides and screenshots live in `documentation/`. The [GitHub repository](https://github.com/markusmoenig/LanguageOS) uses `main`. Cloudflare serves the website and API together. GitHub Pages is unused.

## GitHub Actions

[LanguageOS checks](../.github/workflows/checks.yml) runs the Rust checks on Linux, tests the Library and contributor portal, builds the website and checks the Worker bundle on pushes to main and pull requests. Jobs use read-only repository access. No production credentials are needed.

Run [Desktop test builds](https://github.com/markusmoenig/LanguageOS/actions/workflows/desktop.yml) manually for macOS on Apple silicon and Intel, Linux x64 and Windows x64. The [workflow](../.github/workflows/desktop.yml) creates test binaries and includes the Gentium font licence. Download the artifact for the platform and extract the tarball. The artifacts expire after seven days. These are unsigned development builds. Signing, notarization, installers and automatic updates are separate release work.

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

The [preview](https://languageos.languageos-library.workers.dev/) is deployed as the separate `languageos` Worker. The live catalog comes through a service binding to `languageos-library`. Static assets include the website, prepared reading samples, three actual Desk screenshots and the contributor client. Build from the repository root with a current Node.js installation.

```sh
npm ci --prefix backend
node tools/build-site.mjs
cd backend
npm test
npx wrangler deploy --config portal.jsonc --dry-run
npx wrangler deploy --config portal.jsonc
node site-smoke.mjs
```

The smoke test uses Chrome. It checks the published layout, sample interaction and anonymous access restrictions, then intercepts account and submission traffic in the test browser. It sends no emails or contributions. Verify real signup, code delivery, password reset and an approved human-authored contribution before an open contributor launch.

The [initial setup](../backend/portal-setup.mjs) created the [community tables](../backend/portal.sql), [limited login](../backend/portal-grants.sql) and Worker secret `PORTAL_DATABASE`. Use the normal deploy command above to preserve the secret. The private `languageos-submissions` R2 bucket is separate from staging and public distribution. Only verified Neon Auth sessions can submit. The preview uses Neon’s shared test mail service. Configure a production sender following the [Neon Auth checklist](https://neon.com/docs/auth/production-checklist) before broad recruitment. If the hostname changes, update the trusted origin in Neon Auth, Worker configuration, social preview URL, smoke test and public links.

See [editor access](contributing.md#editor-access) for reading feedback and granting reviewers. Commercial sales and automatic desktop release builds remain planned.

### Public desktop downloads

With no release input the page displays a preview message. To build from an actual release, pass a saved [GitHub release](https://docs.github.com/en/rest/releases/releases#get-the-latest-release) JSON file as the first argument or set `LOS_PUBLIC_REPOSITORY=owner/repository` to fetch the latest public release.

The generator recognizes uploaded assets named `LanguageOS-macos-arm64.zip`, `LanguageOS-macos-x64.zip`, `LanguageOS-windows-x64.zip` and `LanguageOS-linux-x64.zip`. It checks the release tag, asset status and download URL before rendering links. It rejects drafts and prereleases. It produces no application binaries itself.

Upload signed desktop archives to a draft GitHub release before publishing it. Publishing a stable release triggers the website job, which reads that exact release, validates the uploaded links and saves the resulting site as the `LanguageOS-website` artifact. The job does not deploy to Cloudflare. To update the live site locally, build from the release JSON or set `LOS_PUBLIC_REPOSITORY=markusmoenig/LanguageOS` for the latest release, then deploy the website Worker from `backend/` as above. Keep signing and publishing credentials out of the repository.
