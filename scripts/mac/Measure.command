#!/bin/zsh -f
# Run next to Luma.app. Only stock macOS tools are needed on the test Mac.
emulate -L zsh
set -euo pipefail
umask 077
export LC_ALL=C
cd "${0:A:h}"
app="Luma.app"
exe="$app/Contents/MacOS/Luma"
game="$app/Contents/Resources/dist/game.js"
model="$app/Contents/Resources/assets/sample.glb"
template="Rapor.sablon"

luma_fail() {
  print -u2 -r -- "Test durdu. $*"
  exit 1
}

[[ -x "$exe" && -f "$template" && -f "$game" && -f "$model" ]] || luma_fail "Paketi tek klasöre çıkarın."
/usr/bin/codesign --verify --deep --strict "$app" || luma_fail "Uygulama imzası doğrulanamadı."
results=$(/usr/bin/mktemp -d "$PWD/Sonuc-$(/bin/date +%Y%m%d-%H%M%S)-XXXXXX") || luma_fail "Klasör yazılabilir olmalı."
table="$results/olcum.tsv"

luma_field() { printf '%s\t%s\n' "$1" "$2" >> "$table" }
luma_hash() { /usr/bin/shasum -a 256 "$1" | /usr/bin/awk '{print $1}' }
luma_load() { /usr/sbin/sysctl -n vm.loadavg | /usr/bin/awk '{print $2}' }
luma_power() {
  /usr/bin/pmset -g batt | /usr/bin/awk '
    BEGIN { power="Unknown"; battery="-" }
    NR==1 && /AC Power/ {power="AC"}
    NR==1 && /Battery Power/ {power="Battery"}
    NR==1 && /UPS Power/ {power="UPS"}
    NR>1 && match($0,/[0-9]+%/) {battery=substr($0,RSTART,RLENGTH-1)}
    END {printf "%s\t%s",power,battery}'
}

cpu=$(/usr/sbin/sysctl -n machdep.cpu.brand_string)
luma_field schema Luma-Metal-1
luma_field profile Quality-1920x1080-32-180
luma_field model "$(/usr/sbin/sysctl -n hw.model)"
luma_field cpu "$cpu"
luma_field os "$(/usr/bin/sw_vers -productVersion)"
luma_field cores "$(/usr/sbin/sysctl -n hw.logicalcpu)"
luma_field lowPower "$(/usr/bin/pmset -g | /usr/bin/awk 'BEGIN{v="-"} $1=="lowpowermode"{v=$2} END{print v}')"
luma_field app "$(luma_hash "$exe")"
luma_field game "$(luma_hash "$game")"
luma_field lantern "$(luma_hash "$model")"

print -r -- "Luma  ·  $cpu  ·  Metal  ·  1920 × 1080"
print -r -- "Üç sahne sırayla çalışacak. Test boyunca başka ağır işler başlatmayın."
print -r -- "Sonuçlar yalnızca bu bilgisayara yazılacak."
typeset -a scenes args
typeset -A runs names
names=(main "Küp ve küre" lantern "Fener" nature "Orman")
runs=(main 0 lantern 0 nature 0)
# Rotate which scene goes first. Each run starts a new app process.
scenes=(main lantern nature lantern nature main nature main lantern)
gpu=""
i=0
for scene in "${scenes[@]}"; do
  i=$((i+1))
  runs[$scene]=$((runs[$scene]+1))
  print -r -- "[$i/9] $names[$scene]  ·  Tur $runs[$scene]"
  args=(--scene "$scene")
  if [[ "$scene" == lantern ]]; then args=(--model); fi
  log="$results/$i-$scene.txt"
  stamp=$(/bin/date -u +%Y-%m-%dT%H:%M:%SZ)
  before="$(luma_power)"$'\t'"$(luma_load)"
  "$exe" --bench-frames "${args[@]}" >"$log" 2>&1 || luma_fail "Çizim tamamlanmadı. $log"
  after="$(luma_power)"$'\t'"$(luma_load)"
  expected="Metal 1920×1080 · $scene · DDGI + SSGI · Local + SSR · dynamic sky · scene sun · wind on · LOD on · impostors on · occlusion on · volumetric fog · DoF off · transmission on · 180 frames · CPU + GPU (serialized)"
  /usr/bin/grep -Fxq "$expected" "$log" || luma_fail "Quality ayarları eşleşmedi. $log"
  device=$(/usr/bin/awk -F ' [|] ' '$1=="Luma" && $2=="Metal" && $4=="1920×1080" {print $3}' "$log")
  [[ -n "$device" ]] || luma_fail "Metal aygıtı belirlenemedi."
  if [[ -z "$gpu" ]]; then gpu="$device"; luma_field gpu "$gpu"; fi
  [[ "$gpu" == "$device" ]] || luma_fail "Ölçüm sırasında grafik işlemcisi değişti."
  timing=$(/usr/bin/awk -F '\t' '$1=="frames_ns"{print $2}' "$log")
  [[ "$timing" =~ '^[0-9]+(,[0-9]+){179}$' ]] || luma_fail "Kare kaydı eksik. $log"
  printf 'run\t%s\t%s\t%s\t%s\t%s\t%s\n' "$scene" "$runs[$scene]" "$stamp" "$before" "$after" "$timing" >> "$table"
  /usr/bin/grep '^mean ' "$log"
done

# The HTML includes the complete table, without paths or device identifiers.
report="$results/Luma.html"
{
  /usr/bin/sed '/^<!--LUMA_DATA-->$/,$d' "$template"
  /usr/bin/base64 < "$table"
  printf '\n'
  /usr/bin/sed '1,/^<!--LUMA_DATA-->$/d' "$template"
} > "$report"
print -r -- "Rapor hazır. $report"
if [[ "${LUMA_NO_OPEN:-0}" != 1 ]]; then /usr/bin/open "$report"; fi
