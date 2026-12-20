#!/bin/bash
# /bin/bash scripts/ui/baseline.sh YENİ_ÇIKTI_DİZİNİ
# Yalnız yeni geçici dizinlerde derler. Kaynak motor ve target değişmez.
set -euo pipefail
if [[ $# != 1 || -z "$1" ]]; then
  echo 'Kullanım · /bin/bash scripts/ui/baseline.sh YENİ_ÇIKTI_DİZİNİ' >&2
  exit 2
fi
mkdir "$1"
out="$(cd "$1" && pwd -P)"
cd "$(dirname "$0")/../.."
work="$(mktemp -d "${TMPDIR:-/tmp}/luma-ui02-XXXXXXXX")"
trap 'rm -rf "$work"' EXIT
export CARGO_TARGET_DIR="$work/target"
mkdir "$work/before" "$work/after"
files=(Cargo.toml Cargo.lock src examples assets/sky/day.hdr)
git archive fc68b3a -- "${files[@]}" | tar -xf - -C "$work/before"
tar -cf - "${files[@]}" | tar -xf - -C "$work/after"
cmp "$work/before/assets/sky/day.hdr" "$work/after/assets/sky/day.hdr"
cp "$work/after/examples/support/mod.rs" "$work/before/examples/support/mod.rs"
for version in before after; do
  cp scripts/ui/baseline.rs "$work/$version/examples/ui_baseline.rs"
  (
    cd "$work/$version"
    cargo build --offline --locked --release --example ui_baseline
    cp "$CARGO_TARGET_DIR/release/examples/ui_baseline" ./run
  )
done
printf 'run\tframe\tframe_wait_ms\n' > "$out/frames.tsv"
printf 'run\tchanged_pixels\tmax_channel_diff\tmean_abs_channel_diff\n' > "$out/rgb.tsv"
# Derleme aralarını ölçümlerden ayır. Sıralamayı ikinci eşleşmede tersine çevir.
for run in before-1 after-1 after-2 before-2; do
  (cd "$work/${run%-*}" && ./run "$out" "$run")
done
awk -F '\t' 'NR>1 && $2!=0 {failed=1} END{exit failed}' "$out/rgb.tsv"
