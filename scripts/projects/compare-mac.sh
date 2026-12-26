#!/bin/sh
# İki check-mac.sh kaydını makine ve sıra farkından bağımsız karşılaştır.
# Eşleşme, ikinci cihazın temiz olduğunu veya Finder açılışını tek başına kanıtlamaz.
set -eu
if [ "$#" -ne 2 ] || [ ! -s "$1" ] || [ ! -s "$2" ]; then
    echo 'Kullanım · /bin/sh compare-mac.sh beklenen.tsv deneme.tsv' >&2
    exit 2
fi
export LC_ALL=C
awk -F '\t' '
    function bad() {
        print "Kayıt uyuşmuyor · " FILENAME " · " FNR > "/dev/stderr"
        failed=1
        exit 1
    }
    function digest(value) {
        return length(value)==64 && value ~ /^[0-9a-f]+$/
    }
    FNR==1 {
        input++
        if ($0!="index\tutc\tmacOS\tarch\tcpu\tbundle\tlanguage\tbinary_sha256\tgame_js_sha256\tsignature\tbackend\tframes\texit\tstatus") bad()
        next
    }
    {
        if (NF!=14 || !$2 || !$3 || $4!="arm64" || !$5 || $6!~/^local\.luma\.[a-zA-Z0-9.-]+$/ ||
            !digest($8) || !(($7=="ts" && digest($9)) || ($7=="rust" && $9=="-")) ||
            $10!="ok" || $11!="Metal" || $12!="24" || $13!="0" || $14!="ok") bad()
        id=$6
        data=$7 "/" $8 "/" $9
        if (input==1) {
            if (id in expected) bad()
            expected[id]=data
            count++
        } else {
            if (!(id in expected) || expected[id]!=data) bad()
            delete expected[id]
            found++
        }
    }
    END {
        if (failed || input!=2 || count<1 || found!=count) exit 1
        print count " uygulama eşleşti. Temiz cihaz ve Finder gözlemini ayrıca kaydet."
    }
' "$1" "$2"
