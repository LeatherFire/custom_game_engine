# 16 · Gece Vardiyası

Gece vardiyası bitmek üzere. Kahve masasındaki kartı bul ve koridorun sonunda ışıklı kapıya git. Okuyucuyu veya kapıyı tıkla. Işık yeşile döndüğünde asansöre girebilirsin. Odada kalıp etrafı incelemek de serbest.

- **WASD** ile yürü. Fareyi sürükleyerek bak. Tekerlek veya iki parmakla görüş açısını değiştir.
- **Tur** 48 saniye sürer. Tıkla, sürükle ya da yürü, istediğin anda kontrolü al. Turdaki ışık, konsol ve kaide değişiklikleri senin seçimlerini korur.
- **Kılavuz** dört bakış açısı sunar. **EN** ile İngilizceye geç. **Esc** ile arayüzü gizle. Zemine tıklayarak geri getir.
- Yatağın üzerindeki fan gövdesine, masa ekranlarına, tavandaki ışıklara, telsize ve zırha tıkla. Pencere önündeki koltuğa oturup başka bir açıdan bak. Yürüyünce kalkarsın.
- Web sürümünde ses ilk etkileşimden sonra açılır. Hoparlör seviyesini kendin ayarla.

## Geliştirme

Luma ile oluşturulan bu TypeScript projesinde `node luma.mjs run` Mac oyuncusunu başlatır. `node luma.mjs diagnose --platform both` iki hedefi denetler. `node luma.mjs package` Mac ve WebGPU dağıtımlarını hazırlar.

Oda ve etkileşimler `src/night.ts` içinde. Kamera ve yürüyüş `src/night-camera.ts`, küçük arayüz `src/main.ts` içinde. Dağıtım kaynakları `Game.json` ile seçilir. Sabit ışık haritaları yalnız özgün yerleşimlerinde etkinleşir. Mobilya, duvar veya sabit ışık konumlarını kalıcı olarak değiştirdiğinde etkilenen yüzeylerin ışığını yeniden hesapla. Bu işlem için [Luma üretim kılavuzuna](https://github.com/LeatherFire/custom_game_engine/tree/main/scripts/night) bak. Oynamak için Blender gerekmez.

## Night Shift

Walk with **WASD**, drag to look around and scroll to adjust the lens. Use **EN** to switch languages and **Guide** to change views. **Tour** starts a 48 second camera tour. Click, drag or walk to take control. Your previous switch settings are restored. Press **Esc** to hide the controls and click the floor to bring them back.

Find the pass on the coffee table. Click the lift at the end of the corridor to use it. Try the radio, fan housing, lights, displays, armour and lounge chair. On the web, interact once to enable sound.

See [asset credits](licenses/night.md) for the original work and the CC0 source materials.
