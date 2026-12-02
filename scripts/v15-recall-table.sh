#!/bin/sh
# V-15: pivot recall@10 per phase out of fresh outputs, with IVF/IVF-PQ rows scanned (PQ: and scored), HNSW dists.
# Usage: scripts/v15-recall-table.sh <order>:<file> ...; `control` rows are rebuilds on the live set (no flat).
echo "order kind phase live flat ivf ivf_scanned ivfpq ivfpq_scanned ivfpq_scored hnsw hnsw_dists"
for a in "$@"; do
  o=${a%%:*}; f=${a#*:}
  grep -E "^(fresh|control rebuild) index=" "$f" | awk -v o="$o" '
    { kind=$1; delete v; for(i=1;i<=NF;i++) if(split($i,kv,"=")==2) v[kv[1]]=kv[2]
      k=kind" "v["phase"]" "v["live"]; if(!(k in r)) {ord[++n]=k; r[k]=(kind=="control") ? " -" : ""}
      r[k]=r[k]" "substr(v["recall10"],1,5)
      if(v["index"]!="flat") r[k]=r[k]" "(v["index"]=="hnsw" ? v["dists_per_query"] : v["scanned_per_query"])
      if(v["index"]=="ivfpq") r[k]=r[k]" "v["scored_per_query"] }
    END{for(i=1;i<=n;i++) print o, ord[i] r[ord[i]]}'
done
