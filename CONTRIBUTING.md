# Contributing to Luma

English and Turkish reports are welcome. [Open an issue](https://github.com/LeatherFire/custom_game_engine/issues/new) or send a focused pull request. A reproducible bug report is useful even if you cannot fix it.

## A first contribution

- Run the [starter game](README.md#make-a-game) on another Apple Silicon Mac. Record the chip, macOS version and whether the packaged app launched from Finder. [Clean Mac checklist](output/projects/README.md#tekrarlama-ve-temiz-cihaz).
- Compare a sample scene on Metal and WebGPU. Include the scene name, camera, resolution, browser version, exact commands, expected result and a matching pair of frames.
- Reduce a model loading problem to the smallest shareable glTF. Run `npm run --silent model:check -- assets/sample.glb` with your model path. Remove private paths and credentials from logs. Include source, license and modifications for every asset.
- Improve the English or Turkish setup instructions after trying them in a fresh checkout.

## Development

Follow the [setup instructions](README.md#quick-start). The editor is a separate macOS application. For game development use the [project CLI](roadmap/PROJECTS.md). To work on the engine, run these in its root.

```sh
npm test
cargo test --locked --release --lib
git lfs pull
npm run check
```

The last check reads archived evidence and generated reports. For visual changes also run the affected [render checks](GUIDE.tr.md#doğrulama), inspect the captures and describe what you could test. Keep the scene, camera, resolution and quality settings fixed when comparing timings. Report frame time and the test hardware. List any untested targets.

For changes to project saves or movement, run `npm run test:trail -- --quick` first. The full `npm run test:trail` plays at least ten active minutes per target. Keep the test save folder and browser profile isolated. Check [the route and failure cases](output/trail/README.md) before updating evidence.

Use [ROADMAP.md](ROADMAP.md) to find related work. Update [the plan](roadmap/plan.mjs) and run `npm run roadmap` when evidence or status changes. Keep task IDs stable. Check [AGENTS.md](AGENTS.md) for project conventions. Discuss public API changes, large dependencies and renderer design in an issue before implementing them.

Keep fixes general. Leave generated builds, private game projects and unrelated changes out of commits. Contributions to Luma code are under [MPL 2.0](LICENSE). Preserve third-party notices. For questions about sharing changes see the [Mozilla FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/).

For read-only MCP changes run `npm run test:mcp` with Metal, WebGPU Chrome and the same Playwright CLI as AI02. Check the seven images, stale frames and access revocation. Leave local MCP configurations, session keys and private captures out of reports. The input driver is compiled only in the integration harness. [Scope and protocol](scripts/mcp/README.md).

For lighting changes run `npm run test:lights`, `npm run test:shadows` and `npm run test:shadow-room` on macOS, one at a time. Include the unchanged sun layers, cached and redrawn faces, cube edges, and the frame in which a blocker leaves. [Local shadow evidence](output/local-shadows/README.md) includes the offscreen Metal tests and how to review the paired WebGPU frames.

For room or model changes use Node 25 and run `node scripts/interiors/make.mjs --check`, `node scripts/atelier.mjs --check`, `npm run test:interiors` and `npm run test:room -- --both`. Keep each model portable, keep material maps relative and check both cameras in both renderers. Regenerate trusted model previews with `npm run editor:cards`. Do not include personal projects or machine settings in review images. See [the lighting controls and test conditions](output/interiors/README.md).

For Night Shift, run `npm run night:assets -- --check`, `npm run test:night:lens` and `npm run test:night`. Review the four angles, in-game picks and editor captures. Use the [production notes](scripts/night/README.md) for mesh, lightmap, cloth or film changes. Keep raw scans, float buffers, Blender studies and private reference images outside the repository. Check source licenses before adding assets.

For project scene changes, run `npm run test:scenes`. Check small diffs, parent transforms, unload, undo and external edits in both [sample projects](scripts/scenes/README.md). The native preview simulates the document. Run the games separately to test project code.

For vehicles, run `npm run vehicle:assets -- --check` and `npm run test:vehicles -- --movie` with ffmpeg. Inspect the [full steering and suspension range](scripts/vehicles/README.md), wheel contact, sliding, braking, the landing and all three [recordings](output/vehicles/README.md). Run `npm run test:vehicle-gallery` to check both languages and the slow-motion readout. Record real update intervals separately with `npm run vehicle:live -- TS_CIRCUIT NEW_REPORT.json`. Preserve [attribution](assets/vehicles/LICENSE.md), including on renders. Commit the source and exported GLBs. Keep Blender work files and the generated games local.

For [Regent LX](scripts/vehicles/sedan/README.md), run `npm run sedan:atelier -- --check` and `npm run test:sedan -- --movie`. Use the [grid comparison](scripts/vehicles/compare-grid.mjs) for fog changes. Confirm that only the grid and sedan assets ship in the project. Review both grilles, the cutaway, all six hinges, wheel clearance, steering, speed and gear in motion. Compare the two lamp instances on both renderers. Check the engine loops, skid and landing separately. Verify that the driver camera tracks the rendered body under variable time steps and a moving origin. Keep the viewport, picking rays and stereo panning aligned when the chassis rolls. Preserve the vehicle component defaults for projects that omit these bindings. Use `--sedan` for the Regent live run. Keep reference images private.

For linked prefabs, run `npm run test:prefabs -- --players` on macOS and inspect the [Metal captures](output/prefabs/README.md). Exercise source and instance edits separately. Check a missing source, duplicate IDs, local deletions, conflicting edits, undo and the two player packages. Keep personal projects out of the fixtures.

For dynamic selection rules, run `npm run test:rules` on macOS. Review [both languages and projects](output/rules/README.md). Keep rule previews read-only, check duplication and undo, and verify that locks, hidden branches and isolation still apply. Use temporary layout directories for tests. Run the manual list and visibility tests alongside them.

For saved selections, run `npm run test:sets` on macOS and inspect the [four Metal captures](output/sets/README.md). Check the selection order after reopening, unavailable members and isolation between projects and scenes. Keep personal lists outside the repository. Run the visibility tests when changing the shared storage code.

For project visibility, run `npm run test:visibility` on macOS. Inspect the [four editor captures](output/visibility/README.md) and test reopening, isolation, Play and one-click reset. Keep local settings under a temporary `LUMA_EDITOR_LAYOUT` directory.

For box selection and isolation, run `npm run test:area` on macOS and inspect the [four Metal captures](output/area/README.md). Check the two selection modes on the same occluder and verify that Play restores the full world.

For multi-selection, run `npm run test:selection` on macOS. Review [both editor captures](output/selection/README.md), check one undo per drag, and compare the saved TS and Rust scenes. Keep temporary selection IDs out of project files.

For project placement, run `npm run test:obstacle -- .tools/obstacle-new` in a fresh folder. Inspect the [editor and player captures](output/assembly/README.md) with and without a fixed body. A visual-only object in an existing document must stay visual until edited.

For native workspace changes run `npm run test:studio` on macOS. Review both languages, the compact layout, camera framing, snapping, undo, per-instance materials, F2 and shadow filtering. In a short Outliner, scroll past the filter and select the last result. Use a fresh `LUMA_EDITOR_LAYOUT` directory for manual checks. Keep personal preferences and scene edits out of commits.

Run `npm run test:templates -- .tools/new-templates` with a fresh destination for all 17 template and language combinations. Use `npm run test:hub` on macOS for project center changes. It builds disposable TS and Rust projects, runs them, checks diagnostic reports and compares packages with the CLI. Keep recents, private project paths and local editor copies out of commits. For local lights use `npm run test:lights` with ffmpeg and WebGPU Chrome. On compatible Macs, `npm run test:frame-gen -- .tools/frames-review` measures real and generated presentation times separately. Include support status, missing presentations and image artifacts in your report.

For preview changes, [build the kit](README.md#developer-preview-3) from a local commit and run `npm run test:preview -- "/path/to/Luma-0.1.0-preview.3.1-macos-arm64.zip"` on your own trusted archive. Review the extracted apps, all five web builds and their read-only MCP diagnostics. Test both Two Rooms templates from a fresh folder. Submit the evidence and revision ID. Keep the ZIP outside Git. For a UI update, [compare the manifests](scripts/preview/compare.mjs) and [resize the two running games](scripts/preview/resize.mjs). See the [3.1 review](output/preview-3/update/README.md) for the commands.

Run `npm run test:playground` and repeat the [Damage Lab tests](output/impact/playground/README.md) after changing vehicle contact, deformation or test fixtures. Check both rails, the opposite pane, the dash under a roof strike, reset and the parked control. Keep H16 presentation traces separate from controlled screenshots. See [timing and quality checks](output/handling/h16/README.md).

Use a fresh Damage Lab project for [multiple impacts](output/impact/folds/README.md). Check all 24 scene names in both templates. On macOS, run the ignored `playground_multi` test and inspect `multi`, `vela-multi` and `kora-multi` on both flanks. Check folds and exposed primer and steel, the 12-mark limit per damaged part, nearby contacts merging, and repair. Verify local compression, unchanged mass and inertia, and restoration of the original collision shape. Run `playground_mechanics` on Metal and [the two WebGPU trials](output/impact/systems/README.md) for TypeScript and Rust. Preserve the [Vela GT credit](assets/vehicles/LICENSE.md) on captures.

For [vehicle damage](output/impact/dents/README.md), run `cargo test --release --locked --lib -- damage permanent_dents shader --test-threads=1`. Check the first impact, a detached panel, another vehicle and reset. Keep both the clean model and shared mesh intact. Compare the same camera and input on Metal and inspect the two WebGPU packages.

For [glass, lamps and bumper motion](output/impact/fracture/README.md), run `cargo test --locked --release --lib fracture_gpu -- --ignored --nocapture --test-threads=1` on macOS. Verify the opposite lamp, the undamaged copy, the windshield from both sides and reset. Use the same driving inputs, camera and resolution for both builds. Preserve the Vela attribution when sharing captures.

Test [mounted wheels](output/impact/wheels/README.md) with `cargo test --locked --release --lib tyres -- --nocapture --test-threads=1`. Check both sides, both suspension query modes, the airborne case and reset. Keep TS and Rust wheel telemetry in sync. The extra steering angle is already included in `steer`.

For the [native workspace](output/workbench/README.md), keep the controls available in both languages. Test a trusted project and a read-only example. Run `npm run test:studio` and `npm run test:hub` separately. Check text focus, undo, reload and external file conflicts. Use a new folder for `npm run test:controls -- .tools/input-check` and `npm run test:impact -- .tools/impact-check`. Compare physical mouse travel, held actions across reload and both key layouts. Synthetic gamepad input does not validate hardware.

For camera styles, compare the [same scene](output/styles/README.md) across all presets with `npm run pier:assets` and `node scripts/pier/report.mjs --pixels`. For timing work, record real frames and retained frames separately. Include the display, viewport, power state, percentiles and the longest stalls.

## Türkçe katkı rehberi

Bağlantılı şablonlar için macOS’ta `npm run test:prefabs -- --players` çalıştır. [Metal karelerini](output/prefabs/README.md) incele. Kaynak ve örnek düzenlemelerini ayrı dene. Eksik kaynak, yinelenen kimlik, yerel silme, çakışma, geri alma ve iki oyuncu paketini kontrol et. Deneylerde kişisel proje kullanma.

Kurala göre seçim için macOS’ta `npm run test:rules` çalıştır. [İki dildeki örnekleri](output/rules/README.md) incele. Önizlemenin seçimi koruduğunu, çoğaltmayı ve geri almayı, kilitleri, gizlemeyi ve yalıtımı doğrula. Geçici ayar klasörleri kullan. Liste ve görünürlük testlerini de çalıştır.

Kayıtlı seçimler için macOS’ta `npm run test:sets` çalıştır ve [dört Metal görüntüsünü](output/sets/README.md) incele. Yeniden açınca seçim sırasını, erişilemeyen üyeleri ve proje ile sahne ayrımını kontrol et. Kişisel listeleri depoya koyma. Ortak kayıt kodunu değiştirince görünürlük testlerini de çalıştır.

Görünürlük ve seçim kilitleri için macOS’ta `npm run test:visibility` çalıştır. [Dört görüntüyü](output/visibility/README.md), yeniden açmayı, yalıtımı, Oynat’ı ve tek tıkla sıfırlamayı denetle. Yerel ayarlar için geçici bir `LUMA_EDITOR_LAYOUT` klasörü kullan.

Alan seçimi ve yalıtım için macOS’ta `npm run test:area` çalıştırıp [dört Metal görüntüsünü](output/area/README.md) incele. Aynı engelin arkasını iki modda karşılaştır. Oynat sırasında tüm sahnenin geri geldiğini doğrula.

Çoklu seçim için macOS’ta `npm run test:selection` çalıştır. [İki editör görüntüsünü](output/selection/README.md) incele. Tek sürüklemeyi tek adımda geri al ve iki dilde kaydedilen sahneleri karşılaştır. Geçici seçimi proje dosyasına yazma.

Yeni bir klasör adıyla `npm run test:obstacle -- .tools/engel-yeni` çalıştır. [Küp deneyinde](output/assembly/README.md) Metal editörünün kaydettiği belgeyi WebGPU oyunuyla karşılaştır. Çarpışmayı kapatınca araç geçmeli, sabit gövdede durmalı.

`npm run vehicle:look -- REGENT_PROJESİ YENİ_DİZİN` ile takip, kabin ve stüdyo sürüklemesini Metal’de kaydet. `npm run vehicle:look -- --check` depodaki videoyu dokuz PNG ile karşılaştırır.

[Çalışma alanını](output/workbench/README.md) iki dilde, güvenilen proje ve salt okunur örnekle dene. `npm run test:studio` ve `npm run test:hub` komutlarını sırayla çalıştır. Yeni bir klasör adıyla `npm run test:templates -- .tools/yeni-sablonlar` tüm şablonların TS ve varsa Rust sürümünü denetler. Girdi ve darbe için yukarıdaki komutlarla iki yeni klasör oluştur. Eşlemeleri, sıcak yenilemeyi, sürükleme mesafesini ve iki şiddette çarpışmayı karşılaştır. [Stil kontrolünde](output/styles/README.md) aynı kamerayı kullan. Süre ölçümünde bekletilen kareleri ayrıca belirt.

[Proje sahneleri](scripts/scenes/README.md) için `npm run test:scenes`, [araçlar](scripts/vehicles/README.md) için `npm run vehicle:assets -- --check` ve `npm run test:vehicles -- --movie` kullan. İki dilde kaydetme, geri alma, harici değişiklik, paket, sürüş, yakın çekim ve teker temasını denetle. Üretim betiklerini ve GLB dosyalarını birlikte güncelle. Atıfları görsellerde de koru. Blender belgelerini, kendi oyununu ve yerel tanı oturumlarını Git dışında tut. [Regent](scripts/vehicles/sedan/README.md) için `npm run sedan:atelier -- --check` ve `npm run test:sedan -- --movie` çalıştır. Altı menteşeyi, iki ızgarayı, çıplak şasiyi, sürüş sırasındaki göstergeleri, lamba çiftini ve sesleri incele. Canlı ölçüme `--sedan` ekle.

Gece Vardiyası’nda [üretim notlarını](scripts/night/README.md) ve [lisansları](assets/night/LICENSE.md) incele. Sabit geometri veya aydınlatma değişirse haritaları yeniden üret. Dört açıyı, etkileşimleri ve editörde iki dili kontrol et. Kişisel referans görsellerini ve ham hesap dosyalarını depoya ekleme.

İlk katkın bir hata raporu, Mac deneyi, Türkçe veya İngilizce belge düzeltmesi olabilir. [İş kaydına](https://github.com/LeatherFire/custom_game_engine/issues/new) komutları, sürümü, donanımı ve beklediğin sonucu ekle. Kişisel verileri ve gizli bilgileri çıkar. Varlıkların kaynağını, lisansını ve değişikliklerini yaz.

Önizleme değiştiğinde [paketi](README.tr.md#geliştirici-önizlemesi-3) yerel bir Git kaydından oluştur. Yukarıdaki `test:preview` komutunu yalnızca güvendiğin arşivde çalıştır. Görüntüleri ve tanıları incele. ZIP dosyasını Git dışında tut. [3.1 deneyi](output/preview-3/update/README.md) ile arşivleri karşılaştırabilir, oyunları kapatmadan pencereyi yeniden boyutlandırabilirsin.

[Kurulumu](README.tr.md#hızlı-başlangıç) tamamla ve yukarıdaki testleri çalıştır. Çizim değişikliklerini aynı kamera ve kalite ayarlarında iki hedefte incele. Sınayamadığın hedefi belirt. [Çalışma ilkelerini](AGENTS.md) izle. Ana kütüphane, API ve mimari değişikliklerini önce tartış. Özgün Luma koduna katkılar [MPL 2.0](LICENSE) kapsamındadır.
