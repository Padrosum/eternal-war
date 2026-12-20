# The Being One: Eternal War

Yeni Yaratılış'ın birinci çağı: göklerde Michael'ın ordusu ile Lucifer'ın isyanı,
cephe cephe. Üstten açılı 2.5D kamera, altıgen tahta, sıra tabanlı savaş ve
d6 zar havuzu. Görüntü [Infernal Till](https://github.com/Padrosum/infernal-till)'in
PS2 hattı ve şeytanlarıyla; melekler, karolar ve zarlar aynı Blender araçlarıyla
başsız üretilir.

[![Fragmanı izle](docs/trailer.jpg)](docs/trailer.mp4)

**[▶ Fragmanı izle](docs/trailer.mp4)** (48 sn, İngilizce anlatım). Lore sahneleri
Blender'da oyunun kendi modelleriyle, savaş çekimleri oyunun `EW_REC` kayıt
modundan, anlatıcı yerel Kokoro-82M; yeniden üretmek için [trailer/README.md](trailer/README.md).

![Savaş](docs/savas.png)

## Yeni görevler

Menüde **M** görevleri, **2** İkinci Çağ’ı, **J** ordu kurmayı, **Y** haftalık mücadeleyi ve **P** son savaşın tekrarını açar. [Kontroller, savaş meclisi ve yerel ağ düellosu](docs/sonrasi.md).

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

## Cehennem efendileri

İsyan'ın yanında her savaşa iki efendi katılır (tek savaşta menüdeki
**Efendiler** satırından seçilir; seferde bölgenin efendisi ve komşu bir İsyan
bölgesinden gelen ikincisi):

| Efendi | Günah | Yetenek |
| --- | --- | --- |
| Satan | ayartma | Tur başında 2 karo içindeki şüpheli meleklere +1 şüphe |
| Mammon | açgözlülük | Öldürdüğü birlikten +2 can |
| Belphegor | tembellik | Bitişik düşmanlara −1 hareket |
| Baal | kurban | Bitişikte dostu düşünce +2 can |
| Beelzebub | oburluk, veba | Tur başında bitişik düşmanlara 1 yara (öldürmez) |
| Asmodeus | öfke | Canı yarıya inince +2 saldırı zarı |
| Astaroth | bilgi | Hedefi 1 eksik savunma zarı atar |

Menüdeki **Yeni Yaratılış** ekranında Karakterler sekmesi her karakterin
geçmişini ve oyundaki yerini, Çağlar sekmesi Yeni Yaratılış metnini gösterir.

## Birinci Çağ seferi

Menüde **SEFERE BAŞLA**: her seferde göklerin haritası baştan üretilir (8–10
bölge, kıyıları bulut boşluğuna açılan düzensiz kıtalar). Batıda Göksel Taht,
doğuda Kara Taç; her bölgenin arazisi (bahçe, meclis, kan gölü, gölge) o
bölgedeki savaşın haritasını belirler.

- Taraflar sırayla saldırır (İsyan başlar): kendi toprağına komşu bir düşman
  bölgesi seçilir, haritada tıklanarak. Saldıran kazanırsa bölgeyi alır.
- Kazanan sonraki savaşa **+2 birlikle** girer; düşen komutan bir savaş
  **yetişemez** (Michael ve Lucifer döner ama yaralı); yaralar taşınır.
- İsyana geçen melek (Azazel, Semyaza) **bir daha dönmez**.
- Başkenti düşen kaybeder. Düşmezse 10 savaştan sonra toprak farkına göre:
  **Düşüş**, **Sonsuz Savaş** ya da **Gökler Bölündü**.

## v1.0.0 ile oynamak

Menüde **T** öğretici savaş açar. **H** dört ders arasında ilerler. Öğretici kayıt yuvalarına dokunmaz. **Z** ile Er, Komutan ve Başmelek arasında geçiş yap. **K** ile üç kayıt yuvasından birini seç. **F2** ile ayarlar panelini açıp yön tuşlarıyla değişiklik yap. Yetenek ve tur bitirme tuşları için üçer seçenek var. Oyun arayüzünü İngilizceye çevirebilirsin. Hikâye arşivi Türkçe kalır.

İlk turda normal bir eylemden önce bir birliği seç ve kendi ilk üç sütunundaki boş karoya **Sol Shift + sol tık** ile yerleştir. Tahttaki muhafız sabittir. Saldırabileceğin düşmanın üstüne geldiğinde kartta ortalama yara görünür. Her taraf kendi turunda toplam bir etkin yetenek kullanabilir. Birliği seç, imleci hedefe götür, **F** tuşuna bas. Yetenek kullanmak birliğin hamlesini bitirir.

- Uriel bitişik bir düşmanı hedefleyince bütün bitişik düşmanlara iki yara verir. Raphael iki can iyileştirir. Michael ve Taht Muhafızı iki ek savunma zarı verir. Cebrail yürümeden önce dört karoya kadar ışınlanabilir.
- Lucifer hareketi keser. Mammon en fazla iki canı kalmış bir eri satın alır. Belphegor ordu liderleri dışındaki bir düşmanı bir tur uyutur. Astaroth kalkan kırar. Satan şüpheyi artırır. Baal bir dostundan bir can alıp iki can iyileşir. Yaralı Asmodeus üç yara verir. Beelzebub öldürmeden iki yara açar.
- Gölge Kıyısı'nda atış menzili en fazla iki karodur. Meclis'te sütunlar atış hattını kapatır. Bahçe bir savunma zarı kazandırır. Kan karoları iki hareket puanı harcatır.
- Haritada **V** ile olay teklifini kabul et veya reddet. Pınar her tur can verir, kale savunana zar ekler, geçidi ele geçirmek arka arkaya en fazla bir ek saldırı verir. Sağ çıkan komutanlar Gazi unvanıyla bir saldırı zarı kazanır. Sefer sonunda **H** ile tarihçeyi sayfala.
- Kumandada yön takımıyla gezin. Alt düğme seçer, sağ düğme geri döner, sol düğme sıradaki birliği seçer, üst düğme yeteneği kullanır. Sağ omuz turu bitirir, sol omuz olayı değiştirir, Start ayarları açar.

[Oynanış videosu](docs/v1/gameplay.mp4) · [Çevrim içi değerlendirmesi](docs/v1/cevrimici.md)

## Kayıt

Oyun her tur sonunda, menüye dönerken ve her cephe bitince kendini kaydeder;
menüde **Kaldığın yerden sürdür** kaldığın yere döner. Kayıt, savaşın kurulumu
ve oynanan hamlelerdir: kurallar deterministik olduğundan aynı zarlarla aynı
savaş yeniden kurulur. Dosya `~/.local/share/eternal-war/kayit-v5-N.txt`
(Windows'ta `%APPDATA%\eternal-war\kayit-v5-N.txt`); N seçilen yuvanın numarasıdır. Eski kayit.txt korunur ve v0.1 ile açılır. Yeni oyun seçili yuvadaki kaydın
üstüne yazılır. `EW_NOSAVE=1` kaydı kapatır.

## Atmosfer

Vuran birlik hedefe atılıp geri çekilir, menzilliler ışık ya da ateş topu
fırlatır. Darbe alan melekten tüy ve altın kıvılcım, iblisten kor ve kan saçılır;
ölen meleğin tüyleri salınarak yağar, iblis kor ve küle döner. Saf değiştiren
meleğin halesi altın kırıklara ayrılır. Kızıl Ay doğunca gökten kan yağar.

## Tuşlar

Sol tık seç / yürü / saldır, sağ tık bırak, Tab sıradaki birlik, Boşluk turu
bitir (zar ve yürüyüşü hızlandırır), WASD kaydır, Q/E döndür, tekerlek yakınlaş,
Esc menü.

## İndir

[Sürümler](https://github.com/Padrosum/eternal-war/releases) sayfasında Linux
AppImage ve Windows kurulumu var. Yol haritası: [ROADMAP.md](ROADMAP.md).

## Derleme

```sh
./build-assets.sh        # Blender 5 + python3: modeller, karolar, zarlar, sesler
cargo run --release
cargo test --release     # kurallar, harita, yapay zekâ
cargo test --release denge -- --ignored --nocapture   # cephe denge tablosu
```

Ortam değişkenleri: `EW_MUTE=1` sessiz, `EW_SHOT=dosya.png` kendi kendine oynar ve
çekim alır (`EW_SHOT_TIME`, `EW_SHOT_SCREEN=menu`, `EW_FRONT=0..3`, `EW_SEED`),
`EW_TRACE=1` yapay zekâ eylemlerini yazar. Çekim için `EW_SHOT_SCREEN=sefer EW_SHOT_FRONTS=2` (yapay zekâyla oynanmış sefer), `EW_SHOT_MOON=1` (Kızıl Ay), `EW_SHOT_CARD=1` (birlik fişi), `EW_SHOT_SCREEN=kitap EW_SHOT_LORE=baal` ya da `cag:2` (lore ekranı).

## Destek

Oyunu beğendiysen geliştiriciye bir kahve ısmarlayabilirsin:
[buymeacoffee.com/padrosum](https://buymeacoffee.com/padrosum) (menüde "Bir kahve ısmarla" ya da B tuşu).

Lisans GPL-3.0-or-later (PS2 hattı Necrom/Infernal Till'den).
