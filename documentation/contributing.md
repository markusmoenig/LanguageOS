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
2. For a book, select a UTF-8 text file and enter the title, author, language, source, licence, rights holder and public credit. This creates a new edition. For a revision, translation, dictionary, grammar or script guide, select **A LanguageOS export** and choose the entire `.losbook` folder. The [desktop editor](guide.md#write-and-translate) exports directly to this format. Choose **Community** in Rights. Mark the included passages finished. Identify the published original and its licence for translations.
3. Provide separate evidence that the editors can check. Identify the exact edition, its origin and permission to distribute it. Check later translations and editorial additions separately. Never submit AI-generated content. Read the [content policy](publishing.md).
4. Select **Preview submission** and inspect every file, including any README. This step is local. **Submit for review** sends the files and evidence. Your evidence and account email stay private. All files in a published package become public.
5. Return to **Your submissions** and use **Refresh** for decisions and notes. Withdraw a pending submission to remove its files. For corrections, submit the corrected folder again. For an update to an existing contribution, use the same account and edition ID with a higher version. A plain text upload always starts a new ID. Keep a copy of the submitted manifest from **Inspect files**.

The preview accepts six submissions per rolling 24 hours per verified account. The limit is eight files and 8 MiB including JSON encoding. Self-contained free editions only. Large specialist dictionaries, dependencies, paid offers, inline desktop submission and community alignment patches are outside this preview.

## Editor access

From the repository root, run `cd backend`. The operator needs the existing Neon CLI session for the LanguageOS project. Reviewers use regular verified website accounts. Check the contributor ID with the intended editor directly before granting access. No first visitor or email domain receives automatic privileges.

```sh
node editor.mjs feedback
node editor.mjs queue
node editor.mjs grant CONTRIBUTOR_UUID
```

The verified contributor ID appears under the account name. Refresh after a grant. Editors see **Review queue** and **Reader feedback**. Inspect the submitted files, verify attribution and rights, compare the source and test the work before deciding. A decision requires a note visible to the author. Editors cannot review their own submissions. Request changes for correctable problems. Approval records a candidate for the release editor.

## From review to publication

Use the submission UUID shown with the edition, distinct from the contributor ID. Run these commands in `backend/`.

1. Run `node editor.mjs prepare SUBMISSION_UUID` while pending or approved. It reads the private R2 object, verifies its SHA-256, writes only allowlisted text files into a new private directory under `.local/` and runs the same package parser used by the Desk. Test the folder locally. Keep private files out of Git.
2. After editorial approval, use the exact validated folder in the release source directory. For updates, replace the prior edition in the release source after checking local changes. Never ship two versions of the same ID. Keep evidence and account details outside the package.
3. Build the [signed catalog](deployment.md#publishing-a-library-revision). **Before staging**, run `node editor.mjs check SUBMISSION_UUID` for each accepted edition. It checks the signature and archive digest and compares the complete file set byte for byte with the approved copy. A changed file needs another review.
4. Stage, approve and promote the signed revision using the [release procedure](deployment.md#publishing-a-library-revision). Run `node editor.mjs published SUBMISSION_UUID` for each edition. This checks the live signed snapshot and archive against the reviewed files and Neon before recording the revision in the contributor’s history. Retry this last command if the public catalog is still cached.

The website cannot sign releases, set the public revision or grant editor access. Only the operator scripts use the database owner login.
