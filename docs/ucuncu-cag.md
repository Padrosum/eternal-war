# Üçüncü Çağ · v1.2.0

Önce **K** ile boş bir kayıt yuvası seç. Yeni kayıtlar ve tekrarlar ek alanlar kullanır; eski sürümde açmadan önce yedekle.

## Savaş

Birliğini seçip imleci görünür ve menzildeki rakibe götür. Ortalama hasar kalan canla sınırlıdır. Öldürme yüzdesi ilk vuruşu gösterir. Bitişikte rakip sağ kalırsa karşılık verir. Uzaktan karşılık gelmez.

Seferde, Kuşatma ve Taç'ta yakınında bir komutan düşen asker, iki kare içinde dost komutan yoksa bir saldırı zarı kaybeder. Başka bir komutanı yaklaştırarak toparla. Saf değiştiren komutan sonraki cephelerde isyancılara katılır. Seferde **Tab** ile komutanı en son kimin düşürdüğünü görebilirsin.

**Tek savaş → M** ile görev değiştir:

- **Kuşatma:** On iki tur içinde doğu kalesine bir Göksel birlik sok. Surlarda savunana karşı bitişik saldırı iki ek zar verir. Hasar gören savunma noktası buluta dönüşür.
- **Taç:** Üç kentten ikisini aynı anda tut. On turun sonunda sonuç çıkmazsa İsyan kazanır.
- **Tanrının Gözü:** İki yapay zekâ savaşır. Her tur bir kez, hareket veya zar animasyonu bitince bir birliğe sol tıkla. İki cana kadar iyileşir ve kalkan alır. Müdahale tekrarda saklanır.

**I** ile üç boyutlu editörü aç. WASD, Q/E ve tekerlek kamerayı yönetir. Sol tık araziyi değiştirir, sağ tık başlangıç zeminine döner. Taht korunur. Görevin sabit surları ve hedefleri önceliklidir. **I** ile hazırlığa dön; **J** orduyu, **M** hedefi seçer. **F6** etkin yuvanın `.battle` dosyasını değiştirir, **F7** geri yükler.

## Sefer ve başkent

Her taraf üç altınla başlar. Savaş başına bir, galibiyet ve en az beş bölge için birer ek altın kazanır. Her yapı üç altındır ve bir kez kurulur. Kurulu yapı adı yanında + görünür.

- **1 Tapınak:** Savaşa girerken komutan yaralarını bir azaltır.
- **2 Kışla:** Bir ek asker verir.
- **3 Sur:** Başkent savunmasında bölge etkisini kale savunmasına çevirir.
- **D Ateşkes:** İki taraf çatışma öncesi yaralarını sarar. Bu savaşta ek askerler gelmez ve Kızıl Ay doğmaz. Savaşa girmeden önce D ile geri alınabilir. Ateşkes V kararının önüne geçer.
- **V:** Olayın teklifini kabul et veya geri çevir. Kayıplı bir seferde başarılı işgalden sonra mültecilere yardım etmek savunana iki asker verir. Her dördüncü savaşta mülteci olayı yoksa kıtlık çıkabilir; erzak dağıtımı iki orduya da bir asker kazandırır.

## Üçüncü Çağ

**Tek savaş** hazırlığında üst sıradaki çağ kartlarından birini seç (veya **1**, **2**, **3**). Kart yalnız çağı seçer; savaşı **Savaş başlat** açar. Üçüncü Çağ kartı Aram'dan başlar. Tufan'dan **Enter** ile geçersen Göksel zaferi Taç'a, İsyan zaferi Kuşatma'ya götürür. Dördüncü bölüm sonucu batı kapısının savunmasını veya yaralıların tahliyesini belirler. Beşinci bölümün ardından son kuşatma veya taç mücadelesi gelir. Aram askerleri bir mızraklının yanında bir savunma zarı, Uruk akıncıları haritanın batı yarısında bir saldırı zarı kazanır.

## Özel çevrim içi düello

İki oyuncunun da erişebildiği, yerel port yönlendirmesine izin veren güvenilir bir SSH sunucusu gerekir. Sunucuda ve oyuncularda aynı derleme, Python 3 ve istemcilerde OpenSSH gerekir. Proje kökünden sunucuda `python3 tools/oda.py aç` çalıştır. `--port` ile farklı oda numarası seçebilirsin. Sunucu yalnızca 127.0.0.1 üzerinde dinler. Üç davet kodundan her birini ilgili oyuncuyla özel olarak paylaş.

Oyuncular `python3 tools/oda.py katıl kullanıcı@sunucu` ile tüneli açar ve kendi davet kodunu girer. Özel port seçtiysen iki uçta da aynı `--port` değerini ver. SSH sunucusunun kimliğini doğrula. SSH yapılandırmasında `GatewayPorts no` kullan. Oyun kapandığında istemci tüneli kapanır. Sunucu operatörü odayı Ctrl+C ile kapatır.

Protokol EW3. İstemciler başlangıç tohumunu bilir. Bu yöntem güvenilen arkadaş grupları içindir. Ham düello portunu internete açma.
