# The Beging One: Eternal War

Yeni Yaratılış'ın birinci çağı: göklerde Michael'ın ordusu ile Lucifer'ın isyanı,
cephe cephe. Üstten açılı 2.5D kamera, altıgen tahta, sıra tabanlı savaş ve
d6 zar havuzu. Görüntü [Infernal Till](https://github.com/Padrosum/infernal-till)'in
PS2 hattı ve şeytanlarıyla; melekler, karolar ve zarlar aynı Blender araçlarıyla
başsız üretilir.

![Savaş](docs/savas.png)

## Oynanış

- **Taraf:** Göksel Ordu (Michael), İsyan (Lucifer), iki oyuncu tek ekran ya da
  yapay zekâyı izle.
- **Cepheler:** Göksel Meclis (taht kuşatması), Bahçe Sınırı, Kan Gölleri,
  Gölge Kıyısı. Her biri tohumdan üretilen kendi ada haritası ve komutanlarıyla.
- **Zar:** saldıran `saldırı + değiştiriciler` kadar d6 atar, 4+ isabet (Azrail 3+);
  savunan `savunma + zemin` kadar atar, her 5+ bir isabeti keser. Yakın dövüşte
  sağ kalan karşılık verir. Kuşatma, sancak, zemin ve Kızıl Ay zar ekler.
- **Komutanlar:** Michael ve Lucifer'ın sancağı (+1 zar), Cebrail'in borusu
  (+1 hareket), Raphael'in şifası, Azrail'in tırpanı. Azazel ve Semyaza
  meleklerin safında başlar ama şüphelidir: yanlarında dost düştükçe ve Kızıl Ay'da
  şüpheleri büyür, 4'e ulaşınca isyana geçerler. Michael yanlarındaysa "Korkma!"
  der, şüphe azalır.
- **Zafer:** karşı orduyu yok et, komutanı düşür (kapatılabilir) ya da mecliste
  isyan olarak tahtı üç tur tut. 20 tur dolunca meydanda güçlü olan kazanır.

## Tuşlar

Sol tık seç / yürü / saldır, sağ tık bırak, Tab sıradaki birlik, Boşluk turu
bitir (zar ve yürüyüşü hızlandırır), WASD kaydır, Q/E döndür, tekerlek yakınlaş,
Esc menü.

## Derleme

```sh
./build-assets.sh        # Blender 5 + python3: modeller, karolar, zarlar, sesler
cargo run --release
cargo test --release     # kurallar, harita, yapay zekâ
cargo test --release denge -- --ignored --nocapture   # cephe denge tablosu
```

Ortam değişkenleri: `EW_MUTE=1` sessiz, `EW_SHOT=dosya.png` kendi kendine oynar ve
çekim alır (`EW_SHOT_TIME`, `EW_SHOT_SCREEN=menu`, `EW_FRONT=0..3`, `EW_SEED`),
`EW_TRACE=1` yapay zekâ eylemlerini yazar.

## Destek

Oyunu beğendiysen geliştiriciye bir kahve ısmarlayabilirsin:
[buymeacoffee.com/padrosum](https://buymeacoffee.com/padrosum) (menüde "Bir kahve ısmarla" ya da B tuşu).

Lisans GPL-3.0-or-later (PS2 hattı Necrom/Infernal Till'den).
