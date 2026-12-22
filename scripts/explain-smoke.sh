#!/usr/bin/env bash
# OPTIONAL real-model smoke for `pulse explain` with ollama. Never part of `cargo test`.
# usage: explain-smoke.sh            (PULSE_BIN, EXPLAIN_MODEL optionally set)
#   PULSE_BIN      a pulse built with `--features explain` (default target/release/pulse)
#   EXPLAIN_MODEL  an ollama model that is ALREADY installed (default qwen2.5-coder:3b); nothing is pulled
# Measures the wall time of one `pulse explain --yes`, the peak resident memory summed over every
# ollama process (the model lives in the daemon, not in the pulse child) and what `ollama ps`
# reports as the processor while the model is loaded. It says nothing about answer quality.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
bin=${PULSE_BIN:-$here/target/release/pulse}
model=${EXPLAIN_MODEL:-qwen2.5-coder:3b}

command -v ollama >/dev/null || { echo "skipped: ollama is not installed"; exit 0; }
ollama list 2>/dev/null | awk 'NR>1{print $1}' | grep -qx "$model" ||
  { echo "skipped: $model is not installed (this script never pulls)"; exit 0; }
[ -x "$bin" ] || { echo "no binary at $bin; build with: cargo build --release --features explain" >&2; exit 64; }

cfg=$(mktemp /tmp/pulse-explain-smoke.XXXXXX)
trap 'rm -f "$cfg"' EXIT
printf '[runtime]\nkind = "ollama"\nmodel = "%s"\n[limits]\ntimeout_secs = 300\n' "$model" >"$cfg"

peak_rss_kib() { # sum of VmRSS over every ollama or llama-server process (the model runs in a llama-server child of the daemon)
  local sum=0 f c k v
  for f in /proc/[0-9]*/comm; do # builtins only: forking per process is slow on a loaded host
    read -r c 2>/dev/null <"$f" || continue
    [[ $c == ollama* || $c == llama-server* ]] || continue
    while read -r k v _; do
      [[ $k == VmRSS: ]] && { sum=$((sum + v)); break; }
    done 2>/dev/null <"${f%comm}status" || true
  done
  echo "$sum"
}

out=$(mktemp /tmp/pulse-explain-smoke.XXXXXX)
trap 'rm -f "$cfg" "$out"' EXIT
start=$(date +%s.%N)
"$bin" explain --yes --window 4 --config "$cfg" >"$out" 2>&1 &
pid=$!
peak=0 proc=""
while kill -0 "$pid" 2>/dev/null; do
  r=$(peak_rss_kib)
  [ "$r" -gt "$peak" ] && peak=$r
  p=$(ollama ps 2>/dev/null | awk -v m="$model" '$1==m{for(i=1;i<=NF;i++) if($i ~ /^(CPU|GPU)$/ || $i ~ /%$/) printf "%s ", $i}')
  [ -n "$p" ] && proc=$p
  sleep 0.5
done
code=0
wait "$pid" || code=$?
end=$(date +%s.%N)

echo "model:        $model"
echo "exit code:    $code"
echo "wall time:    $(awk -v a="$start" -v b="$end" 'BEGIN{printf "%.1f s", b-a}')"
echo "peak RSS:     $((peak / 1024)) MiB (ollama and llama-server processes, 0.5 s samples)"
echo "processor:    ${proc:-not seen (the model unloaded before a sample)}"
echo "output bytes: $(wc -c <"$out")"
