#!/bin/sh
# /bin/sh check-mac.sh "Bir Oyun.app" "İkinci Oyun.app" > sonuc.tsv
# Yalnız güvendiğiniz J01 oyunlarıyla çalıştırın. Yerel imza üreticiyi tanıtmaz.
# Ayrı HOME ve boş çalışma dizini, yeni bir Mac kurulumu veya güvenlik sınırı sağlamaz.
set -u
umask 077
export PATH=/usr/bin:/bin:/usr/sbin:/sbin LC_ALL=C

if [ "$#" -eq 0 ] || [ "$(uname -s)" != Darwin ]; then
    printf '%s\n' 'macOS’ta kullanın. /bin/sh check-mac.sh "Oyun.app" [başka.app ...]' >&2
    exit 2
fi
os=$(sw_vers -productVersion) || exit 1
arch=$(uname -m) || exit 1
cpu=$(sysctl -n machdep.cpu.brand_string) || exit 1
scratch=$(mktemp -d /private/tmp/luma-j01.XXXXXXXX) || exit 1
pid=
cleanup() {
    if [ -n "$pid" ]; then kill -KILL "$pid" 2>/dev/null || :; fi
    rm -rf "$scratch"
}
trap cleanup EXIT
trap 'exit 130' HUP INT TERM

plist_value() {
    plutil -extract "$1" raw -expect string "$plist" 2>/dev/null
}
file_hash() {
    digest=$(shasum -a 256 < "$1") || return 1
    printf '%s' "${digest%% *}"
}

check_app() {
    status=APP
    case "${1%/}" in
        /*.app) app=${1%/} ;;
        *.app) app=$PWD/${1%/} ;;
        *) return 1 ;;
    esac
    [ -d "$app" ] && [ ! -L "$app" ] || return 1
    status=SIGNATURE
    codesign --verify --deep --strict "$app" >/dev/null 2>&1 || return 1
    signature=ok
    status=PLIST
    plist=$app/Contents/Info.plist
    plutil -lint "$plist" >/dev/null 2>&1 || return 1
    [ "$(plist_value CFBundlePackageType)" = APPL ] || return 1
    name=$(plist_value CFBundleExecutable) || return 1
    case "$name" in ''|*[!a-zA-Z0-9_-]*) return 1 ;; esac
    bundle=$(plist_value CFBundleIdentifier) || return 1
    case "$bundle" in
        *[!a-zA-Z0-9.-]*) return 1 ;;
        local.luma.?*) id=$bundle ;;
        *) return 1 ;;
    esac
    status=FILES
    binary=$app/Contents/MacOS/$name
    resources=$app/Contents/Resources
    [ -f "$binary" ] && [ -x "$binary" ] && [ ! -L "$binary" ] && [ -d "$resources" ] || return 1
    executable_hash=$(file_hash "$binary") || return 1
    if [ "$name" = luma-player ]; then
        language=ts
        [ -s "$resources/title.txt" ] && [ -s "$resources/dist/game.js" ] || return 1
        game_hash=$(file_hash "$resources/dist/game.js") || return 1
    else
        language=rust
    fi

    status=LAUNCH
    run=$scratch/$index
    mkdir -p "$run/home" "$run/cwd" "$run/tmp" || return 1
    (
        cd "$run/cwd" || exit 1
        exec env -i PATH="$PATH" HOME="$run/home" TMPDIR="$run/tmp/" "$binary" --smoke
    ) >"$run/log" 2>&1 &
    pid=$!
    seconds=0
    while kill -0 "$pid" 2>/dev/null; do
        if [ "$seconds" -ge 120 ]; then
            status=TIMEOUT
            kill -KILL "$pid" 2>/dev/null || :
            break
        fi
        sleep 1
        seconds=$((seconds+1))
    done
    wait "$pid" 2>/dev/null
    result=$?
    pid=
    [ "$result" -eq 0 ] && [ "$status" != TIMEOUT ] || return 1
    status=METAL
    grep -q '^Luma | Metal | ' "$run/log" || return 1
    backend=Metal
    status=SMOKE
    grep -Fxq 'Luma | Smoke | 24' "$run/log" || return 1
    frames=24
    status=RESOURCE
    if grep -Eq '^Cannot load |\[(RESOURCE_MISSING|MODEL_PREPARE)\]' "$run/log"; then return 1; fi
    status=ok
}

printf 'index\tutc\tmacOS\tarch\tcpu\tbundle\tlanguage\tbinary_sha256\tgame_js_sha256\tsignature\tbackend\tframes\texit\tstatus\n'
failed=0
index=0
for arg do
    index=$((index+1))
    stamp=$(date -u '+%Y-%m-%dT%H:%M:%SZ')
    id=- language=- executable_hash=- game_hash=- signature=- backend=- frames=- result=-
    if ! check_app "$arg"; then
        failed=1
        printf '%s. uygulamada denetim durdu · %s\n' "$index" "$status" >&2
    fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
        "$index" "$stamp" "$os" "$arch" "$cpu" "$id" "$language" "$executable_hash" \
        "$game_hash" "$signature" "$backend" "$frames" "$result" "$status"
done
exit "$failed"
