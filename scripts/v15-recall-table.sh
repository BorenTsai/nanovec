#!/bin/sh
# V-15: pivot recall@10 (and HNSW distances per query) per phase out of fresh outputs; `control rebuild` rows tagged.
# Usage: scripts/v15-recall-table.sh <order>:<file> ...
echo "order kind phase live flat ivf ivfpq hnsw hnsw_dists"
for a in "$@"; do
  o=${a%%:*}; f=${a#*:}
  grep -E "^(fresh|control rebuild) index=" "$f" |
    sed -E 's/^(fresh|control) .*index=([a-z]+).*phase=([a-z0-9]+) live=([0-9]+)( .*dists_per_query=([0-9.]+))?.*recall10=([0-9.]+).*/\1 \3 \4 \2 \7 \6/' |
    awk -v o="$o" '{k=$1" "$2" "$3; if(!(k in r)) {ord[++n]=k; r[k]=($1=="control") ? " -" : ""}
      r[k]=r[k]" "substr($5,1,5); if($4=="hnsw") r[k]=r[k]" "$6}
      END{for(i=1;i<=n;i++) print o, ord[i] r[ord[i]]}'
done
