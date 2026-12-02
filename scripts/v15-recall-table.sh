#!/bin/sh
# V-15: pivot recall@10 per phase and index out of fresh outputs. Usage: scripts/v15-recall-table.sh <order>:<file> ...
echo "order phase live flat ivf ivfpq hnsw"
for a in "$@"; do
  o=${a%%:*}; f=${a#*:}
  grep -E "^fresh" "$f" | sed -E "s/.*index=([a-z]+).*phase=([a-z0-9]+) live=([0-9]+).*recall10=([0-9.]+).*/\2 \3 \1 \4/" |
    awk -v o="$o" '{k=$1" "$2; if(!(k in r)) ord[++n]=k; r[k]=r[k]" "substr($4,1,5)} END{for(i=1;i<=n;i++) print o, ord[i] r[ord[i]]}'
done
