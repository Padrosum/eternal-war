# The Being One: Eternal War

> **In English** — *The Being One: Eternal War* is a PS2-styled, hex-grid, turn-based
> strategy game written in Rust (Bevy 0.20), with every model, texture and sound generated
> from Blender scripts — no binary art is checked in. Command the Heavenly Host or
> Lucifer's Rebellion in the First Age of the New Creation; battles resolve on a hex board
> with a shared d6 pool, where terrain, commanders and siege lines all change how many dice
> you get to roll. Releases ship as a Linux AppImage and a Windows installer, built by CI on
> every tag, and include local multiplayer over LAN.
>
> - **Status:** v1.4.0 — New Faces: all 27 characters and 24 portraits rebuilt from scratch in Blender, each with its own silhouette, face and gear.
>   [Release notes (Turkish)](docs/surum-notlari/v1.4.0.md)
> - **Roadmap:** [ROADMAP.md](ROADMAP.md) — what is done and what is next.
> - **Download:** [Releases](https://github.com/Padrosum/eternal-war/releases)
> - **Build from source:** `cargo build --release` (details in [Derleme](#derleme) below).
> - **License:** GPL-3.0-or-later.
>
> **The rest of this README is in Turkish.**

Yeni Yaratılış evreninde Michael'ın Göksel Ordusu'na veya Lucifer'ın İsyanı'na komuta et.
Birinci Çağ'da göklerin hâkimiyeti için savaş, İkinci Çağ'da yükselen sulardan önce
ordunu yüksek zemine çıkar. Savaşlar altıgen haritada sıra tabanlı oynanır.
Her saldırıda arazi, komutanlar ve kuşatma düzeni kaç d6 atacağını belirler.

[![Fragmanı izle](docs/trailer.jpg)](docs/trailer.mp4)

**[▶ Fragmanı izle](docs/trailer.mp4)** (48 sn, İngilizce anlatım). Lore sahneleri
Blender'da oyunun kendi modelleriyle, savaş çekimleri oyunun `EW_REC` kayıt
modundan, anlatıcı yerel Kokoro-82M; yeniden üretmek için [trailer/README.md](trailer/README.md).

![Savaş](docs/savas.png)

## v1.1.0 yenilikleri

[Sürüm notları](docs/surum-notlari/v1.1.0.md) · [İndirme seçenekleri](#indir) · [Kaynak koddan çalıştır](#derleme)

### İkinci Çağ

Ana menüde ordu alışverişi kapalıyken **2** tuşuna bas. Birinci Çağ seferinin
son ekranında **2** ile devam edersen gazilerin, yaraların ve saf değiştiren
meleklerin de yeni çağa geçer.

| Bölüm | Göksel Ordu'nun hedefi |
| --- | --- |
| Gözcüler | Batı kapısını sekiz tur boyunca savun. |
| Nephilim | İşaretli üç yaralıdan ikisini doğu sınırına ulaştır. |
| Tufan | Dokuzuncu turun sonunda merkezdeki tepeyi elinde tut. |

Her çift turda su, haritanın kenarlarından merkeze doğru bir halka ilerler.
Su altında kalan birlikler her yeni turda iki can kaybeder. İnsan muhafızlar
ve okçular yalnızca bir can kaybeder. Gözcüler sudaki hedeflere karşı iki ek
saldırı zarı atar.

![Tufan bölümünde insan birlikleri ve Nephilimler surlu şehirlerin arasındaki tepe için savaşıyor](docs/tufan.png)

### Üçüncü Çağ ve tek savaş seçenekleri

Geliştirme sürümünde **3** ile Aram ve Uruk'un hikâyesine gir. Tufan'ı bitirerek de devam edebilirsin. Önceki savaşın kazananı sonraki görevi belirler. [Yeni kurallar ve özel çevrim içi odalar](docs/ucuncu-cag.md).

**Tek savaş** ile hazırlığa gir. Aynı ekranda iki oyuncu için **Düello** seç. **M** ile görevi değiştir, **Savaş başlat** satırında **Enter**'a bas. **Esc** ana menüye döner. Ayarlarda sol ve sağ tık değerleri ileri ve geri değiştirir.
Sadakat, Son Direniş, Suikast, Refakat, Mühürler, Tahliye, Geçit, Tufan,
Sonsuz Dalga, Kuşatma, Taç ve Tanrının Gözü arasından seçim yapabilirsin. Özel görevlerde taht ve
komutanın düşmesiyle ilgili klasik zafer kuralları devre dışı kalır.

- **Sadakat** görevinde Azazel'i altı tur boyunca hayatta ve kendi safında tut.
  Şüphe 3/4'e ulaştığında birliğin halkası yanıp söner. **V** ile saldırı
  hakkından vazgeçip şüpheyi bir puan azaltabilirsin. Michael iki karo içinden
  yemin ettirebilir. Lucifer'in fısıltısı bir sonraki turda etkisini gösterir.
- **Cephe taktikleri** arasında arkadan saldırı, mermer zeminden saldırı,
  uçan birliklerle düşman hattını aşma ve savunma noktalarını yıkma var.
  Yaralı erler yakında bir kahraman yoksa paniğe kapılabilir.
- **Savaş meclisinde** her galibiyet bir XP kazandırır. Sefer haritasında
  **Tab** ile komutan kartlarını gez, **U** ile Muhafız, Yargıç veya Başkomutan
  yolunu seç. **I** ile kutsal kılıç, lanetli balta veya protez tak.
  Lanetli balta iki saldırı zarı ekler ama bir savunma zarına mal olur.
- **Görüntü ve ses** güncellemesi insan muhafız, okçu ve Nephilim modelleri,
  iki surlu şehir modeli, altı Türkçe replik, ağır çekim, yağmur ve kül
  efektleri ekler.

### Özel savaş ve tekrar

| Nerede | Tuş | İşlev |
| --- | --- | --- |
| Ana menü | **J** | Ordu alışverişini aç veya kapat. **1–8** ile birlik al, **Sol Shift + 1–8** ile çıkar. |
| Ana menü | **I** | 3B editörü aç veya kapat. Sol tık zemini değiştirir, sağ tık sıfırlar. |
| Ana menü | **O** | Savaş sisini aç veya kapat. |
| Ana menü | **F6** / **F7** | Paylaşılabilir savaş kurulumunu `.battle` dosyasına yaz veya dosyadan yükle. |
| Ana menü | **Y** | Haftanın ortak harita, tohum ve görev ayarlarını seç. |
| Ana menü | **P** | Seçili yuvada tamamlanan son yerel savaşı izle. |
| Savaş | **C** | Sinematik çatışma kamerasını aç veya kapat. |

### Yerel ağ düellosu

İki oyuncu ve seyirciler ayrı davet kodlarıyla bağlanır. Sunucu açık kaldığı
sürece aynı kodla maça yeniden katılabilirsin. Sunucuda oyuncu adları
tanımlanırsa galibiyetler, mağlubiyetler ve Elo puanları yerel lige kaydedilir.
Bağlantı şifresizdir. Yalnızca güvendiğin yerel ağda kullan.

[Görevlerin tüm kuralları, ordu bütçeleri ve düello kurulumu](docs/sonrasi.md)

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
- **Klasik savaşta zafer:** karşı orduyu yok et, komutanı düşür (kapatılabilir) ya da mecliste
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

Menüde **Kitap** ile açılan Yeni Yaratılış ekranında Karakterler sekmesi her karakterin
geçmişini ve oyundaki yerini, Çağlar sekmesi Yeni Yaratılış metnini gösterir.

## Birinci Çağ seferi

Menüde **Sefer**: her seferde göklerin haritası baştan üretilir (8–10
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

## Öğretici ve temel kontroller

Menüde **T** öğretici savaş açar. **H** dört ders arasında ilerler. Öğretici kayıt yuvalarına dokunmaz. **Z** ile Er, Komutan ve Başmelek arasında geçiş yap. **K** ile üç kayıt yuvasından birini seç. **F2** ile ayarlar panelini açıp yön tuşlarıyla değişiklik yap. Yetenek ve tur bitirme tuşları için üçer seçenek var. Oyun arayüzünü İngilizceye çevirebilirsin. Hikâye arşivi Türkçe kalır.

İlk turda normal bir eylemden önce bir birliği seç ve kendi ilk üç sütunundaki boş karoya **Sol Shift + sol tık** ile yerleştir. Tahttaki muhafız sabittir. Saldırabileceğin düşmanın üstüne geldiğinde kartta ortalama yara görünür. Her taraf kendi turunda toplam bir etkin yetenek kullanabilir. Birliği seç, imleci hedefe götür, **F** tuşuna bas. Yetenek kullanmak birliğin hamlesini bitirir.

- Uriel bitişik bir düşmanı hedefleyince bütün bitişik düşmanlara iki yara verir. Raphael iki can iyileştirir. Michael ve Taht Muhafızı iki ek savunma zarı verir. Cebrail yürümeden önce dört karoya kadar ışınlanabilir.
- Lucifer hareketi keser. Mammon en fazla iki canı kalmış bir eri satın alır. Belphegor ordu liderleri dışındaki bir düşmanı bir tur uyutur. Astaroth kalkan kırar. Satan şüpheyi artırır. Baal bir dostundan bir can alıp iki can iyileşir. Yaralı Asmodeus üç yara verir. Beelzebub öldürmeden iki yara açar.
- Gölge Kıyısı'nda atış menzili en fazla iki karodur. Meclis'te sütunlar atış hattını kapatır. Bahçe bir savunma zarı kazandırır. Kan karoları iki hareket puanı harcatır.
- Haritada **V** ile olay teklifini kabul et veya reddet. Pınar her tur can verir, kale savunana zar ekler, geçidi ele geçirmek arka arkaya en fazla bir ek saldırı verir. Sağ çıkan komutanlar Gazi unvanıyla bir saldırı zarı kazanır. Sefer sonunda **H** ile tarihçeyi sayfala.
- Kumandada yön takımıyla gezin. Alt düğme seçer, sağ düğme geri döner, sol düğme sıradaki birliği seçer, üst düğme yeteneği kullanır. Sağ omuz turu bitirir, sol omuz olayı değiştirir, Start ayarları açar.

[Oynanış videosu](docs/v1/gameplay.mp4) · [v1.0.0 dönemindeki çevrim içi oyun araştırması](docs/v1/cevrimici.md)

## Kayıt

v1.1.0 sürümünde oyun, seçilen yuvada henüz v5 kaydı yoksa geçerli v4 kaydını
ilk kullanımda yeni dosyaya kopyalar. Özgün `kayit-v4-N.txt` dosyası korunur.
**P** ile izlediğin tekrarlar kayıt yuvasını değiştirmez.

Oyun her tur sonunda, menüye dönerken ve her cephe bitince kendini kaydeder;
menüde **Devam et** kaldığın yere döner. Kayıt, savaşın kurulumu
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

Depodaki hazır modeller ve seslerle oynamak için proje dizininde ilk komutu çalıştır.
Blender 5 ve Python 3 kullanan `./build-assets.sh` görsel ve ses dosyalarını yeniden üretmek içindir.

```sh
cargo run --release --locked
cargo test --release     # kurallar, harita, yapay zekâ
cargo test --release denge -- --ignored --nocapture   # cephe denge tablosu
```

Ortam değişkenleri: `EW_MUTE=1` sessiz, `EW_SHOT=dosya.png` kendi kendine oynar ve
çekim alır (`EW_SHOT_TIME`, `EW_SHOT_SCREEN=menu`, `EW_FRONT=0..3`, `EW_MISSION=0..9`, `EW_SEED`),
`EW_TRACE=1` yapay zekâ eylemlerini yazar. Çekim için `EW_SHOT_SCREEN=sefer EW_SHOT_FRONTS=2` (yapay zekâyla oynanmış sefer), `EW_SHOT_MOON=1` (Kızıl Ay), `EW_SHOT_CARD=1` (birlik fişi), `EW_SHOT_SCREEN=kitap EW_SHOT_LORE=baal` ya da `cag:2` (lore ekranı).

## Destek

Oyunu beğendiysen geliştiriciye bir kahve ısmarlayabilirsin:
[buymeacoffee.com/padrosum](https://buymeacoffee.com/padrosum) (menüde "Bir kahve ısmarla" ya da B tuşu).

Lisans GPL-3.0-or-later (PS2 hattı Necrom/Infernal Till'den).
