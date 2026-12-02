#!/bin/sh
# V-15: build scripts/v15_rebuild_ids.rs against main and against v15-wip (scratch clones), run both, diff the ids.
# Usage: scripts/v15-rebuild-check.sh <main_repo> <v15_repo> <scratch_dir>; needs <main_repo>/data/sift.
set -e
main=$1; v15=$2; s=$3
for side in main v15; do
  src=$main; br=main; [ $side = v15 ] && src=$v15 && br=v15-wip
  rm -rf "$s/$side"; git clone -q -b $br "$src" "$s/$side"
  echo "$side HEAD $(git -C "$s/$side" rev-parse HEAD)"
  mkdir -p "$s/$side/examples"; cp "$v15/scripts/v15_rebuild_ids.rs" "$s/$side/examples/rebuild_ids.rs"
  ln -s "$main/data" "$s/$side/data"
  (cd "$s/$side" && cargo build -q --release --example rebuild_ids && ./target/release/examples/rebuild_ids > "$s/$side.ids")
  echo "$side lines $(wc -l < "$s/$side.ids") sha $(shasum -a 256 < "$s/$side.ids" | cut -c1-16)"
done
cut -d' ' -f1-4 "$s/main.ids" | sed 's/ q=.*//' | uniq -c | awk '{$1="";print "config" $0}'
if cmp -s "$s/main.ids" "$s/v15.ids"; then echo "VERDICT identical ids for every config and query"; else echo "VERDICT DIFFER"; diff "$s/main.ids" "$s/v15.ids" | head -20; fi
