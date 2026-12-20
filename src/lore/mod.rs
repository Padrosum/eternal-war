//! Yeni Yaratılış lore'u: karakterlerin geçmişi ve çağların metni.
//!
//! Kaynaklar: Alihan'ın "Yeni Yaratılış" metni (github.com/Padrosum/Padrosum,
//! `yeni-yaratilis.md` olarak aynen gömülü) ve padrosum.uk "Cehennem
//! Efendileri" yazısı. Her karakterde önce lore (kaynaktaki bilgi), sonra
//! "Bu savaşta" satırı (oyundaki yeri) gelir; ikisi karışmasın.

use crate::sim::units::Kind;

pub struct Character {
    /// Lakap ya da unvan.
    pub title: &'static str,
    /// Geçmişi, kaynaklardan.
    pub story: &'static str,
    /// Oyundaki yeri.
    pub war: &'static str,
}

/// Karakter listesinin bölümleri: başlık ve sırayla karakterler.
pub const GROUPS: [(&str, &[Kind]); 4] = [
    (
        "GÖKSEL ORDU",
        &[Kind::Michael, Kind::Gabriel, Kind::Raphael, Kind::Azrael, Kind::Uriel, Kind::Sentinel, Kind::Guard, Kind::Archer, Kind::Seraph],
    ),
    ("ŞÜPHEYE DÜŞENLER", &[Kind::Azazel, Kind::Semyaza]),
    ("İSYAN", &[Kind::Lucifer, Kind::Fallen, Kind::RedDemon, Kind::Imp, Kind::Hooded, Kind::EyeBeast]),
    ("CEHENNEM EFENDİLERİ", &[Kind::Satan, Kind::Mammon, Kind::Belphegor, Kind::Baal, Kind::Beelzebub, Kind::Asmodeus, Kind::Astaroth]),
];

pub fn character(k: Kind) -> Character {
    let (title, story, war) = match k {
        Kind::Uriel => ("Ateş Kılıcı", "Kan Gölleri cephesinin komutanı.", "Ateş kılıcı bitişik düşmanların her birine iki yara açar."),
        Kind::Sentinel => ("Taht Muhafızı", "Meclis tahtının nöbetçisi.", "Kalkanıyla yakındaki bir dostu korur."),
        Kind::Fallen => ("Düşmüş Melek", "İsyan saflarına katılan bir er.", "Yakın dövüşte hızlı ve güçlüdür."),
        Kind::Michael => (
            "Göklerin Oğlu, Göklerin Prensi",
            "Göksel Meclis'teki bir toplantıda sıkılıp aşağıya, bahçede çalışan Adem ile Havva'ya baktı. İnsanları Janlon'un oğulları olarak görüyordu; Lucifer onlara \"topraktan olup yıldızlara ulaşmak isteyen hayvanlar\" deyince öfkelendi. Lucifer bahçeye bir yıkım gönderilmesini önerince kılıcını çekip onun boğazına yapıştı, sonra geri çekildi.\n\nAdem ile Havva yasak olanı yediğinde öfkeyle yanlarına indi. Ama onları gün batımını izlerken görünce kalbi acıyla titredi ve \"İnsan tek bir beden olacaktır!\" dedi. Adem Havva'yı arkasına alınca ona \"Korkma!\" dedi; o günden sonra melekler insanlarla karşılaşınca böyle selamlaştı.\n\nCebrail, Raphael ve Azrail ile Göksel Ordu'yu Lucifer'e karşı yürüttü. Savaştan sonra Adem ile Havva'nın iki küçüğünü, onlar belli bir yaşa gelene kadar tek başına ve gizlice korudu; böylece koruyucu ve asker olarak anıldı.",
            "Göksel Ordu'nun başı. Bitişiğindeki dostlara sancağıyla +1 saldırı zarı verir; tur başında yanındaki şüpheli meleğe \"Korkma!\" der ve şüphesini azaltır. Düşerse ordu bozulur.",
        ),
        Kind::Gabriel => (
            "Cebrail, Göklerin habercisi",
            "Michael, Raphael ve Azrail ile birlikte, Lucifer'e ve onun tarafındaki meleklere yürüyen Göksel Ordu'nun önderlerindendi.",
            "Borusu 2 karo içindeki dostlarına +1 hareket verir.",
        ),
        Kind::Raphael => (
            "İyileştirici ve koruyucu",
            "Göksel Ordu'nun önderlerindendi. Savaştan sonra Michael ondan Adem ile Havva'nın küçüklerini korumasını istediğinde \"Onların değil, göklerin korumaya ihtiyacı var!\" dedi; çünkü göklerdeki kan gölleri ve yağmurları henüz temizlenmemiş, melekler iyileşmemişti. O günden sonra iyileştirici olarak anıldı.\n\nTobit'in kitabında Sarah'ın dualarına karşılık Asmodeus'u zincirleyen de odur; bu yüzden evliliğin koruyucusu sayılır.",
            "Tur başında yanındaki dostları ve kendisini 1 can iyileştirir.",
        ),
        Kind::Azrael => (
            "Azrail, ölüm meleği",
            "Michael, Cebrail ve Raphael ile birlikte Göksel Ordu'nun önderlerindendi.",
            "Tırpanı 3 ve üstünde isabet eder (öbürleri 4 ve üstünde).",
        ),
        Kind::Azazel => (
            "Büyüyü öğreten",
            "Adem ile Havva'nın düşüşü göklerde duyulunca Michael'in tarafında derin bir sarsıntı oldu; Azazel bu günlerde şüphe duymaya ve kötülüğe meyletmeye başladı.\n\nİkinci Çağ'da gözcü meleklerle yeryüzüne indi ve nephilimlere ve insanlara büyüyü öğretti. Büyü yaratılışa ve Janlon'a karşıydı; onu bozar, değiştirirdi.",
            "Göksel Ordu'da başlar ama içinde şüphe büyür: yanındaki dost düştükçe ve Kızıl Ay doğdukça şüphesi artar, 4'e varınca isyana geçer. Seferde bir kez geçen bir daha dönmez.",
        ),
        Kind::Semyaza => (
            "Gözcülerin başı",
            "Azazel ile birlikte göklerdeki sarsıntıda şüpheye düştü. İkinci Çağ'da Michael'in insanları korumak için gönderdiği gözcü meleklerin lideri oldu. Koruduğu kadın, döneminin en güzel ve en yetenekli okçusuydu; onu bir canavardan kurtardı, kadın da altı ay boyunca her gece onu çağırdı. Semyaza ona insan kılığında göründü ve ilk nephilim doğdu.\n\nNephilimlerin döktüğü kan göklerden duyulunca zincirlendi; nephilimler gözlerinin önünde öldürüldü.",
            "Okçu. Azazel gibi şüpheyle savaşır; 4'e varınca isyana geçer.",
        ),
        Kind::Guard => (
            "Göksel Ordu'nun safı",
            "Michael'in arkasında duran meleklerin çoğu, Göksel Taht'ın önündeki tartışmada onun yanında kaldı.",
            "Mızrak ve kalkanla safı tutar. Mecliste biri tahtın başında başlar.",
        ),
        Kind::Archer => ("Işık okçusu", "Göklerden ışık oku atan melekler.", "Üç karo öteye atar; bitişik düşmana atarken bir zar kaybeder."),
        Kind::Seraph => ("Altı kanatlı", "Altı kanatlı, alevli kılıçlı akıncılar.", "Hızlıdır; uzak kanatları kuşatmak için."),
        Kind::Lucifer => (
            "Işık Taşıyıcı, Seher Yıldızı",
            "Adı \"ışık getiren\" demektir; Yeşaya'daki Seher Yıldızı lakabının Latince karşılığıdır. Kibrin kişileşmiş hâli. Michael'in insan sevgisini Göksel Meclis'in gözünde ona karşı kullanmak istedi; insanları \"topraktan olup yıldızlara ulaşmak isteyen hayvanlar\" diye aşağıladı ve Adem'in bahçesine bir yıkım gönderilmesini önerdi. Michael'den sıkılan melekler onun tarafını tuttu.\n\nTaraftarlarının inancını pekiştirmek için en yakın meleğini Adem ile Havva'yı ayartmaya yolladı. Gökler kan yağmurlarıyla sulandıktan sonra göklerden sürüldü, gölgeye atıldı ve orada Janlonala, yani cehennem olarak bilinen yeri kurdu.",
            "İsyanın başı. Sancağıyla bitişik dostlara +1 saldırı zarı verir. Düşerse isyan söner.",
        ),
        Kind::RedDemon => ("İsyancı", "Lucifer'in tarafını tutan meleklerin öfkesinden doğan dövüşçüler.", "Kanatlı, boynuzlu yakın dövüşçü."),
        Kind::Imp => ("Sürü", "Gölgenin kıyısında üreyen küçük, hızlı yaratıklar.", "Hızlı ve zayıf; arkadan kuşatır."),
        Kind::Hooded => ("Gölge büyücüsü", "Azazel'in öğreteceği büyünün gölgede kalan ilk öğrencileri.", "İki karo öteye gölge büyüsü atar."),
        Kind::EyeBeast => ("Çok gözlü", "Janlonala'nın karanlığından çıkan ağır yaratık.", "Ağır ve yavaş; saldırıyı göğüsler."),
        Kind::Satan => (
            "Ayartıcı, hasım, düşman",
            "Bazen bütün iblisler ve cehennem efendileri, bazen de özellikle Lucifer için kullanılır; kelime anlamı ayartıcı, hasım ve düşmandır. Kur'an'da şeytan olarak anılır; Bakara 36'ya göre Adem ile Havva'yı ayartıp yasak olanı yaptıran odur. Kur'an çerçevesinde Lucifer (iblis) ile Satan farklıdır; Genesis B'de de Lucifer'in Adem ile Havva'yı yoldan çıkarmakla görevlendirdiği figürdür.\n\nYeni Yaratılış'ta Havva'nın arkasından fısıldayan odur: \"Bu bahçe kimin? O zaman tüm meyveler de sizin, yasak olan neden var?\"",
            "Tur başında 2 karo içindeki şüpheli meleklere fısıldar: şüpheleri 1 artar. Seferde Kara Taç'ın efendisidir.",
        ),
        Kind::Mammon => (
            "Açgözlülüğün efendisi",
            "Adı Aramice'de para, mülk ve zenginlik anlamındaki Mammoa'dan gelir; insandaki para ve mülk hırsının kişileşmiş hâlidir. İnsanları para, refah ve zenginlik vaatleriyle ayartır. \"Hiç kimse iki efendiye kulluk edemez... Hem Tanrı'ya hem paraya kulluk edemezsiniz.\" (Matta 6:24)\n\nİslami mistisizmde bir cin olarak görünür. Paradise Lost'ta cennetten düşmeden önce de Tanrı'yı değil parayı, refahı ve zenginliği yücelttiği yazılır. Bugün kısa yoldan zengin olma ve refah düşkünlüğüyle eşleştirilir.",
            "Öldürdüğü her birlikten 2 can alır.",
        ),
        Kind::Belphegor => (
            "Tembelliğin efendisi",
            "Eski Ahit'te Baal Peor diye anılan eski bir pagan tanrısıdır; sonra Belphegor adıyla bir cehennem efendisi olarak anılmaya başlandı. Baal Peor, \"rahatlayan\" ya da \"rahatlayıp salıvermiş Baal\" anlamında bir epitettir.\n\nİsrailoğullarını kendisine inanan kadınlar aracılığıyla ayartıp rahatlık ve boşvermişlikle aldattı. Güzel bir kadın kılığında insanları rahatlığa ve tembelliğe yönlendirir; bazen onlara teknoloji sunar ya da ruhlarına her şeyin anlamsız olduğu duygusunu aşılar. Bugün teknolojinin getirdiği rahatlığa ve tembelliğe bağımlılıkla anılır.",
            "Bitişiğindeki düşmanların hareketi 1 eksilir.",
        ),
        Kind::Baal => (
            "Efendi, bereketin ve kurbanın efendisi",
            "Baal \"efendi\" demektir. Kenanlılar ve Fenikeliler için en büyük tanrılardan biri, El'in oğlu ve bereket tanrısıydı; El'i yenmiş, güneş ve tahtla anılmıştır. Arkeologlar onu boğa biçimli tasvirlerle bulmuştur. Rahipleri kendilerini keserek kanlarını akıtır; takipçileri çocuklarını yakarak ona kurban ederdi. Kur'an'da (Saffat 123-125) İlyas, halkına \"en güzel yaratıcıyı bırakıp Baal'a nasıl taparsınız\" der.\n\nYeni Yaratılış'ın Üçüncü Çağı'nda bereket karşılığında insanlardan çocuklarını istedi; çünkü çocuklar Janlon'un en temiz temsiliydi ve Baal insanların böylece Janlon'u kirletmesini istiyordu. Michael bir gece öyle bir yağmur yağdırdı ki Baal'in heykeli parçalandı.",
            "Bitişiğinde bir dostu düşünce 2 can kazanır. Seferde Göksel Taht'ı ister; o bölgenin efendisidir.",
        ),
        Kind::Beelzebub => (
            "Sineklerin efendisi",
            "Eskiden \"göklerin tanrısı\" anlamında bir epitete sahip bir Baal biçimiydi; sonra \"sineklerin tanrısı\" epitetini aldı. Oburluğun, kontrolsüz iştahın ve toplumların yozlaşmasının kişileşmesidir.\n\nSalgın hastalıkları ve maddi çürümeyi topluma getirir; Dictionnaire Infernal'de bütün pisliğin kaynağı diye anılır. Kara ayinlerde, ilahi olan kirletilirken adı birçok kez anılır.",
            "Tur başında bitişiğindeki düşmanlara 1 yara verir (kimseyi öldürmez).",
        ),
        Kind::Asmodeus => (
            "Öfkenin ve şehvetin efendisi",
            "Adının kökeni \"öfke iblisi\" anlamındadır. Tobit'in kitabında Sarah adlı bir kadına âşık olup onunla evlenen erkekleri ilk gecede öldürür; kontrolsüz şehvetin ve ailenin yıkılmasının kişileşmesidir. Sarah'ın duaları üzerine Raphael onu zincirledi.",
            "Canı yarıya inince öfkelenir: +2 saldırı zarı.",
        ),
        Kind::Astaroth => (
            "Bilginin efendisi",
            "Kökeni aşk, savaş ve doğurganlık tanrıçasıdır. İbrahimi dinlerin egemenliğinden sonra entelektüel bilgeliğe ve geçmişin bilgisine sahip bir cehennem efendisi olarak tasvir edildi. Geçmişin ve geleceğin bilgisine sahip olduğuna inanıldığından falcılıkla eşleştirilir.",
            "Saldırdığı birliğin zaafını önceden görür: hedef 1 eksik savunma zarı atar. Üç karo öteye atar.",
        ),
    };
    Character { title, story, war }
}

/// Çağların metni: başlık, üst başlık (çağ) ve gövde.
pub struct Chapter {
    pub age: String,
    pub title: String,
    pub body: String,
}

pub fn chapters() -> Vec<Chapter> {
    let src = include_str!("yeni-yaratilis.md");
    let mut out: Vec<Chapter> = Vec::new();
    let mut age = String::new();
    for line in src.lines() {
        if let Some(t) = line.strip_prefix("### ") {
            out.push(Chapter { age: age.clone(), title: t.trim().to_string(), body: String::new() });
        } else if let Some(t) = line.strip_prefix("## ") {
            age = t.trim().to_string();
            // alt başlığı olmayan çağ: çağın kendisi bir bölüm
            out.push(Chapter { age: age.clone(), title: age.clone(), body: String::new() });
        } else if let Some(c) = out.last_mut() {
            let l = line.trim();
            if l.is_empty() {
                if !c.body.is_empty() && !c.body.ends_with("\n\n") {
                    c.body.push_str("\n\n");
                }
            } else {
                if !c.body.is_empty() && !c.body.ends_with('\n') {
                    c.body.push(' ');
                }
                c.body.push_str(l);
            }
        }
    }
    for c in &mut out {
        c.body = c.body.trim().to_string();
    }
    // yalnız başlık olan çağ girişleri (altında ### olan) atılır
    out.retain(|c| !c.body.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_has_a_story_and_lore_is_split() {
        let listed: Vec<Kind> = GROUPS.iter().flat_map(|(_, ks)| ks.iter().copied()).collect();
        assert_eq!(listed.len(), Kind::COUNT, "her birlik listede bir kez");
        for k in Kind::ALL {
            assert!(listed.contains(&k));
            let c = character(k);
            assert!(!c.story.is_empty() && !c.war.is_empty());
            assert!(!c.story.contains('—'), "uzun tire yok");
        }
        let ch = chapters();
        let titles: Vec<&str> = ch.iter().map(|c| c.title.as_str()).collect();
        assert!(titles.contains(&"Göksel Savaş ve Kan Yağmurları"), "{titles:?}");
        assert!(titles.iter().any(|t| t.starts_with("İkinci Çağ")));
        assert!(ch.iter().all(|c| c.body.len() > 100));
    }
}
