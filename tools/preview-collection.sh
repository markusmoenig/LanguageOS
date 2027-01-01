#!/bin/sh
# SPDX-License-Identifier: MPL-2.0
set -eu
cd "$(dirname "$0")/.."
test -f target/languageos-review.zip || { echo 'Run tools/expansion.py first.' >&2; exit 1; }
mkdir -p .local/expansion
LANGUAGEOS_HOME=$(mktemp -d "$PWD/.local/expansion/preview.XXXXXX")
export LANGUAGEOS_HOME
export LANGUAGEOS_BOOKS="$LANGUAGEOS_HOME/books:$PWD/data/library"
unzip -q target/languageos-review.zip -d "$LANGUAGEOS_HOME/books"
cargo test --locked --lib preview_collection_desks -- --ignored
test -s "$LANGUAGEOS_HOME/desks.json"
echo "Review home: $LANGUAGEOS_HOME"
cargo build --locked --bin languageos
# Reopen this exact preview and preserve the reviewer's own desk changes.
cat > "$LANGUAGEOS_HOME/open.command" <<'SH'
#!/bin/sh
set -eu
cd "$(dirname "$0")"
export LANGUAGEOS_HOME="$PWD"
cd ../../..
export LANGUAGEOS_BOOKS="$LANGUAGEOS_HOME/books:$PWD/data/library"
exec "$PWD/target/debug/languageos"
SH
chmod +x "$LANGUAGEOS_HOME/open.command"
if [ "${1:-}" != --check ]; then
    exec "$LANGUAGEOS_HOME/open.command"
fi
