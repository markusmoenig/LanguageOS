# Contributing to the Library

[Website](https://languageos.org/) · [Contributor account](https://languageos.org/contribute) · [Privacy and credits](https://languageos.org/privacy)

Anyone can browse, read a sample or send [feedback](https://languageos.org/#feedback) without signing in. **Saved passages** on the website belong to that browser. The desktop Notebook, annotations and drafts stay on your computer.

## Submit from the Desk

1. Choose **Account → Sign in** or **Create account**. Your browser opens languageos.org. New contributors verify their email first. Enter the ten characters from the Desk in **Connect your Desk**. Only use a code from your own app. It works once and expires after ten minutes.
2. Use **File → New book** or edit a local draft. Search by name, native spelling or code, for example Japanese, 日本語 or `ja`. Choose the study language and, where applicable, a definition, explanation or translation language. Suggest missing languages through [feedback](https://languageos.org/#feedback).
3. Choose **Community** under **Rights** and provide the source, licence, rights holder and credit. After checking a complete import you can use **Mark written passages finished** on Share. Blank translation passages stay empty. On [Share](share.png), enter evidence for the reviewer, confirm rights and human authorship, then choose **Submit for review**. This sends only the edition files and the review form. Empty translation passages are omitted. Save the draft locally to continue editing it.
4. Open **Account → My submissions** for status, decisions and withdrawal. The desktop connection is held in memory for up to eight hours. **Sign out** disconnects this Desk. **Disconnect all Desks** on the website revokes all connections. Your browser session has its own sign-out.

## Submit on the website

1. Choose **Account → Create account** and verify your email with the code. Use **Forgot password?** to request a reset code.
2. For a structured textbook, choose **A Publication Editor draft** and select your [saved draft](publication-editor.md). The browser prepares the edition locally. For a plain book, select a UTF-8 text file and enter the title, author, language, source, licence, rights holder and public credit. This creates a new edition. For a revision, translation, dictionary, grammar or script guide, select **A LanguageOS export** and choose the entire `.losbook` folder. The [desktop editor](guide.md#write-and-translate) exports directly to this format. Choose **Community** in Rights. Mark the included passages finished. Identify the published original and its licence for translations.
3. Provide separate evidence that the editors can check. Identify the exact edition, its origin and permission to distribute it. Check later translations and editorial additions separately. Never submit AI-generated content. Read the [content policy](publishing.md).
4. Select **Preview submission** and inspect every file, including any README. This step is local. **Submit for review** sends the files and evidence. Your evidence and account email stay private. All files in a published package become public.
5. Return to **Your submissions** and use **Refresh** for decisions and notes. Withdraw a pending submission to remove its files. For corrections, submit the corrected folder again. For an update to an existing contribution, use the same account and edition ID with a higher version. A plain text upload always starts a new ID. Keep a copy of the submitted manifest from **Inspect files**.

The preview accepts six submissions per rolling 24 hours per verified account. The limit is eight files and 8 MiB including JSON encoding. Self-contained free editions only. Large specialist dictionaries, dependencies, paid offers and community alignment patches are outside this preview.

## Editor access

Sign in on [LanguageOS](https://languageos.org/contribute?account=login) and choose **Account → Admin** or [open Admin directly](https://languageos.org/admin). Only verified editors can see other submissions, private reviews and feedback. Contributors see their own decisions in **My submissions**.

![The Published view of Library Admin showing public edition details](admin.png)

- **Inbox** lists pending uploads. Inspect the submitted files, compare any corrected copy against the original, check rights evidence and test the edition. A private report explains the recommendation and its limits.
- **Reviewed** includes reports, decisions, approvals awaiting delivery and past revisions. Write a short decision note for the contributor. Request changes, reject or approve a prepared edition. You cannot decide on your own upload.
- **Published** lists the current public catalog and links to each edition in the Library.
- **Contributors** shows submission histories by contributor ID. **Feedback** shows the last 200 reader messages.

### Operator setup

Use the existing Neon and Wrangler sessions in `backend/`. [New portal setup](deployment.md) includes the editorial schema. For a running portal, `node editorial-setup.mjs` applies [the review schema](../backend/editorial.sql) without changing the login. Verify the contributor ID directly with the person before granting access. A publisher must already be an editor.

```sh
node editor.mjs grant CONTRIBUTOR_UUID
node editor.mjs publisher CONTRIBUTOR_UUID
```

Only run the second command for a person authorized to make permanent public releases. The website cannot grant either role. On the operator Mac, store your verified editor UUID in the owner-only file `.local/editor-id` at the repository root. Keep the signing key, publishing token, review files and reports out of Git. Protect local review copies and remove them when the review is complete or the submission is withdrawn.

## From review to publication

Ask Codex to **check Library uploads**. The [languageos-library skill](../tools/skills/languageos-library/SKILL.md) checks the Desk format, compares the edition with human-authored sources, evaluates permissions and records remaining questions. It can prepare a corrected copy when requested. No generated content belongs in the Library. Review the findings and the exact version before deciding.

A ready report stages a signed candidate privately. The signing key stays on the operator Mac. Approval freezes the exact file digest. A publisher can then click **Publish now** in **Reviewed**, or ask Codex to publish that approved edition. Website approval alone does not schedule delivery. Each release makes one edition public and records its revision after verifying delivery.

For manual operation, use the submission UUID and full `candidate_sha` returned by inspection. Keep the JSON report outside the package folder. Include `report` with findings and sources, `changes` with a correction log or an empty string, and a boolean `ready`. Set it to false for unresolved questions. Append a separate corrected `.losbook` folder to the report command only if needed.

```sh
node library-editor.mjs inbox
node library-editor.mjs inspect UUID
node library-editor.mjs report UUID CURRENT_SHA REPORT_PATH
```

Use the new digest returned by the report for all decisions. Run the following commands separately, only for the specific decision and publication authorized by the operator. The note is visible to the contributor. Decision values are `approved`, `changes` and `rejected`.

```sh
node library-editor.mjs decide UUID SHA approved "Decision note"
node library-editor.mjs publish UUID SHA
```

If another release advanced the catalog, run `node library-editor.mjs restage UUID SHA` for the same approved files. Retry an interrupted dispatch with **Retry delivery** or the same publish command. Never substitute a changed digest. A release with an incomplete dispatch blocks the next one. To verify the workflow offline, run `npm test`, `node editorial-smoke.mjs` and, after building the site, `node admin-smoke.mjs` from `backend/`.
