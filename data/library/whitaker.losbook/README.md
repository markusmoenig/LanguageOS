# Local Latin reference data

These are unmodified data files and the [licence](LICENCE.txt) from [William Whitaker's WORDS, revision e958a5b](https://github.com/mk270/whitakers-words/tree/e958a5bbc17327884dacfcfe8ec5df789a30eaa4). The source of the extra *sum* entry is [the upstream dictionary builder](https://github.com/mk270/whitakers-words/blob/e958a5bbc17327884dacfcfe8ec5df789a30eaa4/src/commands/makedict_main.adb#L286-L299). The LanguageOS Rust lookup is a partial implementation, independent of the upstream program. No information about a particular book or sentence is used to choose a result.

Verify the original bytes from this directory with `shasum -a 256 -c SHA256SUMS`.

The four upstream files covered by SHA256SUMS are unchanged. EXTRA.GEN supplies the additional entry for *sum* from the upstream dictionary builder in fixed-width format. This package contains data only.
