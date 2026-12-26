# UI05 · Hazır sahneye nesne ve ışık ekleme

27 Aralık 2026 · M3 Pro, Metal · [Kullanım](../../roadmap/UI.md#ui05--nesne-ve-ışık-yerleştirme) · [Editör denemeleri](../../src/editor/tests.rs) · [İki hedefte yerel ışıklar](../lights/README.md)

| Nesne ekleme | Yerel ışık |
| --- | --- |
| ![Kutu, küre, kopya ve katı kaya modeli](placed.png) | ![Güneş kapalı, kırmızı nokta ve mavi spot](local.png) |

640 × 360 kareler doğrudan 3B görünümü gösterir. İlkinde kutu, küre, katı model ve kopya ayrı kimliklere sahip. İkincisinde iki renkli kaynak farklı kutuları aydınlatıyor. [Model ve ortam lisansları](../../assets/LICENSE.md)

## Sınanan işlemler

- `content_drag_and_toolbar_emit_spawn_actions` içerik kartından sürüklemeyi ve araç çubuğundan eklemeyi sınar. Ekran işaretçisinin değdiği yerle araç çubuğunun başlangıç konumu ayrı ele alınır.
- `editing_spawn_duplicate_delete_and_persistence` kaynak ve eklenen nesnede silmeyi, geri almayı ve yinelemeyi denetler. Kaydedilmiş dört ekleme ve bir silme yeni sahnede zeminle birlikte altı nesne verdi. Eksik modelde özgün kutu silinmedi. Çam Geçidi’ndeki karakterin ayrılmış kimliği yeni nesne oluşturmayı engellemedi.
- `local_lights_illuminate_dark_scene_and_persist_in_editor` nokta ve spot ışığını çizer, değerleri değiştirir, kopyayı siler ve geri alır. Yeniden açılan sahnede iki kayıtlı ışık bulunur. [UI03 deneyi](../editing/README.md) ile eski dönüşüm ve çakışma kontrolleri de korunur.

## Tekrarlama

```sh
mkdir -p .tools/placement
LUMA_EDIT_CAPTURE="$PWD/.tools/placement" \
LUMA_A1_CAPTURE="$PWD/.tools/placement/local.png" \
LUMA_EDITOR_PROJECTS="$PWD/.tools/placement/test.json" \
cargo test --release --locked --features editor --bin luma-engine -- --include-ignored --skip project_jobs_use_real_cli --test-threads=1
```

Deneyler macOS ve Metal kullanır. UI05 hazır sahne yan kaydını değiştirir. Bağımsız oyunlar kaynaklarını kendileri yönetir. Dinamik gövdeler, karakter, iskeletli model, su ve arazi için genel bir sahne yazarı henüz yok.
