#!/bin/sh
# V-15: pivot recall@10 per phase out of fresh outputs, with IVF/IVF-PQ rows scanned (PQ: and scored), HNSW dists.
# Usage: scripts/v15-recall-table.sh <order>:<file> ...; an index absent from a row (control Flat; Flat at 1M) prints `-`.
echo "order kind phase live flat ivf ivf_scanned ivfpq ivfpq_scanned ivfpq_scored hnsw hnsw_dists"
for a in "$@"; do
  o=${a%%:*}; f=${a#*:}
  grep -E "^(fresh|control rebuild) index=" "$f" | awk -v o="$o" '
    { kind=$1; delete v; for(i=1;i<=NF;i++) if(split($i,kv,"=")==2) v[kv[1]]=kv[2]
      k=kind" "v["phase"]" "v["live"]; if(!(k in seen)) {seen[k]=1; ord[++n]=k}
      x=v["index"]; cell[k,x]=substr(v["recall10"],1,5)
      if(x=="ivf") cell[k,x]=cell[k,x]" "v["scanned_per_query"]
      if(x=="ivfpq") cell[k,x]=cell[k,x]" "v["scanned_per_query"]" "v["scored_per_query"]
      if(x=="hnsw") cell[k,x]=cell[k,x]" "v["dists_per_query"] }
    END{split("flat ivf ivfpq hnsw", ix, " "); split("-|- -|- - -|- -", none, "|")
      for(i=1;i<=n;i++){k=ord[i]; line=o" "k
        for(j=1;j<=4;j++) line=line" "(((k,ix[j]) in cell) ? cell[k,ix[j]] : none[j])
        print line}}'
done
