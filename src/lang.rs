//! Oyuncuya görünen metinler (Türkçe). Uzun tire kullanılmaz.

use crate::sim::battle::{Event, Front, Mod, WinReason};
use crate::sim::units::{Ability, Kind, Side, Terrain};

pub const TITLE: &str = "THE BEING ONE";
pub const SUBTITLE: &str = "ETERNAL WAR";
pub const AGE: &str = "Birinci Çağ · Göklerdeki İsyan";

pub fn side(s: Side) -> &'static str {
    match s {
        Side::Heaven => "Göksel Ordu",
        Side::Rebel => "İsyan",
    }
}

pub fn kind(k: Kind) -> &'static str {
    match k {
        Kind::Guard => "Melek Muhafız",
        Kind::Archer => "Işık Okçusu",
        Kind::Seraph => "Seraf",
        Kind::Michael => "Michael",
        Kind::Gabriel => "Cebrail",
        Kind::Raphael => "Raphael",
        Kind::Azrael => "Azrail",
        Kind::Azazel => "Azazel",
        Kind::Semyaza => "Semyaza",
        Kind::RedDemon => "Kızıl Asi",
        Kind::Imp => "İmp Sürüsü",
        Kind::Hooded => "Gölge Büyücüsü",
        Kind::EyeBeast => "Çok Gözlü",
        Kind::Lucifer => "Lucifer",
        Kind::Mammon => "Mammon",
        Kind::Belphegor => "Belphegor",
        Kind::Baal => "Baal",
        Kind::Beelzebub => "Beelzebub",
        Kind::Asmodeus => "Asmodeus",
        Kind::Astaroth => "Astaroth",
        Kind::Satan => "Satan",
    }
}

/// Birlik kartındaki tek satırlık tanım.
pub fn epithet(k: Kind) -> &'static str {
    match k {
        Kind::Guard => "Mızrak ve kalkanla safı tutar.",
        Kind::Archer => "Üç karo öteye ışık oku atar.",
        Kind::Seraph => "Altı kanatlı, alevli kılıçlı akıncı.",
        Kind::Michael => "Göklerin Oğlu. Düşerse ordu bozulur.",
        Kind::Gabriel => "Borusu yakındaki dostları hızlandırır.",
        Kind::Raphael => "İyileştirici. Yanındakileri her tur sarar.",
        Kind::Azrael => "Tırpanı 3 ve üstünde isabet eder.",
        Kind::Azazel => "Büyücü. İçinde şüphe büyüyor.",
        Kind::Semyaza => "Gözcülerin başı, okçu. Şüpheli.",
        Kind::RedDemon => "Kanatlı, boynuzlu, öfkeli dövüşçü.",
        Kind::Imp => "Hızlı ve zayıf; arkadan kuşatır.",
        Kind::Hooded => "İki karo öteye gölge büyüsü atar.",
        Kind::EyeBeast => "Ağır ve yavaş; saldırıyı göğüsler.",
        Kind::Lucifer => "Işık Taşıyıcı. Düşerse isyan söner.",
        Kind::Mammon => "Açgözlülük efendisi. Öldürdükçe semirir.",
        Kind::Belphegor => "Tembellik efendisi. Yanındakini ağırlaştırır.",
        Kind::Baal => "Kurban efendisi. Düşen dostundan güç alır.",
        Kind::Beelzebub => "Sineklerin efendisi. Çürüme yayar.",
        Kind::Asmodeus => "Öfke efendisi. Yaralandıkça azgınlaşır.",
        Kind::Astaroth => "Bilgi efendisi. Düşmanın zaafını önceden görür.",
        Kind::Satan => "Ayartıcı, hasım. Şüpheye fısıldar.",
    }
}

pub fn ability(a: Ability) -> Option<&'static str> {
    match a {
        Ability::None => None,
        Ability::Banner => Some("Sancak: bitişik dostlara +1 saldırı zarı"),
        Ability::Herald => Some("Boru: 2 karo içindeki dostlara +1 hareket"),
        Ability::Heal => Some("Şifa: tur başında bitişiklere +1 can"),
        Ability::Reaper => Some("Biçici: 3+ isabet"),
        Ability::Doubt => Some("Şüphe: 4'e ulaşırsa isyana geçer"),
        Ability::Greed => Some("Açgözlülük: öldürdüğü birlikten +2 can"),
        Ability::Sloth => Some("Uyuşukluk: bitişik düşmanlara −1 hareket"),
        Ability::Sacrifice => Some("Kurban: bitişikte dostu düşünce +2 can"),
        Ability::Plague => Some("Veba: tur başında bitişik düşmanlara 1 yara"),
        Ability::Wrath => Some("Öfke: canı yarıya inince +2 saldırı zarı"),
        Ability::Prophecy => Some("Kehanet: hedefi 1 eksik savunma zarı atar"),
        Ability::Temptation => Some("Ayartma: tur başında 2 karo içindeki şüphelilere +1 şüphe"),
    }
}

pub fn terrain(t: Terrain) -> &'static str {
    match t {
        Terrain::Cloud => "Bulut",
        Terrain::Marble => "Mermer Avlu",
        Terrain::Throne => "Göksel Taht",
        Terrain::Garden => "Bahçe",
        Terrain::Pillars => "Işık Sütunları",
        Terrain::Blood => "Kan Gölü",
        Terrain::Shadow => "Gölge",
    }
}

pub fn terrain_rule(t: Terrain) -> &'static str {
    match t {
        Terrain::Cloud => "Hareket 1",
        Terrain::Marble => "Hareket 1",
        Terrain::Throne => "Savunma +1 · isyan 3 tur tutarsa kazanır",
        Terrain::Garden => "Hareket 2 · savunma +1",
        Terrain::Pillars => "Hareket 2 · savunma +1 · melekler saldırıda +1",
        Terrain::Blood => "Hareket 2 · buradan saldıran −1",
        Terrain::Shadow => "Hareket 1 · isyan buradan saldırırken +1",
    }
}

pub fn front(f: Front) -> &'static str {
    match f {
        Front::Council => "Göksel Meclis",
        Front::Garden => "Bahçe Sınırı",
        Front::BloodLakes => "Kan Gölleri",
        Front::ShadowShore => "Gölge Kıyısı",
    }
}

pub fn front_lore(f: Front) -> &'static str {
    match f {
        Front::Council => "Taht önündeki tartışma kılıçla bitti. Taht meleklerin elinde; isyan onu üç tur tutarsa Meclis düşer.",
        Front::Garden => "Adem ile Havva'nın bahçesinin üstündeki gökler. Lucifer'ın yıkım göndermek istediği yer.",
        Front::BloodLakes => "Gökler kızıl yağmurla sulandı. Kan göllerinde ayak bağlanır, saldırı zayıflar.",
        Front::ShadowShore => "Göklerin bittiği yer. Ötesi Janlonala: Lucifer buraya sürülecek ya da buradan dönecek.",
    }
}

pub fn modifier(m: Mod) -> String {
    match m {
        Mod::Banner(k) => format!("{} sancağı +1", kind(k)),
        Mod::Flank(n) => format!("kuşatma +{n}"),
        Mod::Terrain(t, k) if k > 0 => format!("{} +{k}", terrain(t)),
        Mod::Terrain(t, k) => format!("{} {k}", terrain(t)).replace('-', "−"),
        Mod::BloodMoon => "Kızıl Ay +1".into(),
        Mod::Adjacent => "yakından atış −1".into(),
        Mod::Wrath => "Asmodeus'un öfkesi +2".into(),
        Mod::Prophecy => "Astaroth'un kehaneti −1".into(),
    }
}

pub fn reason(r: WinReason) -> &'static str {
    match r {
        WinReason::Annihilation => "Karşı ordudan kimse kalmadı.",
        WinReason::LeaderFell => "Komutan düştü, ordu dağıldı.",
        WinReason::Throne => "Taht üç tur isyanın elinde kaldı.",
        WinReason::TimeUp => "Gün battı; meydanda daha güçlü olan kazandı.",
    }
}

/// Olay günlüğü satırı; birlik adı `name` ile çözülür.
pub fn event(e: &Event, name: impl Fn(u32) -> String) -> Option<String> {
    Some(match e {
        Event::TurnStart { side: s, round } => format!("Tur {round}: {}", side(*s)),
        Event::BloodMoon => "KIZIL AY doğdu: isyan +1 saldırı zarı, şüphe kabarır.".into(),
        Event::Healed { unit, amount } => format!("{} iyileşti (+{amount}).", name(*unit)),
        Event::Plague { unit, amount } => format!("Sinek bulutu: {} −{amount} can.", name(*unit)),
        Event::Tempted { unit } => format!("Satan {} kulağına fısıldıyor.", name(*unit)),
        Event::Doubt { unit, level } => format!("{} şüpheye düştü ({level}/4).", name(*unit)),
        Event::Calmed { unit, level } => format!("Michael: \"Korkma!\" {} yatıştı ({level}/4).", name(*unit)),
        Event::Defected { unit } => format!("{} saf değiştirdi! Artık isyanla.", name(*unit)),
        Event::Died { unit } => format!("{} düştü.", name(*unit)),
        Event::Holding { turns, .. } => format!("İsyan tahtta: {turns}/3."),
        Event::Victory { side: s, .. } => format!("{} kazandı.", side(*s)),
    })
}

// ------------------------------------------------------------ sefer

pub const CAMPAIGN: &str = "BİRİNCİ ÇAĞ SEFERİ";
pub const CAMPAIGN_INTRO: &str = "Gökler bölündü: batıda Göksel Taht, doğuda Kara Taç. Taraflar sırayla komşu bir bölgeye saldırır; kazanan bölgeyi alır ve sonraki savaşa iki ek birlikle girer. Düşen komutan bir savaş gelemez, saf değiştiren melek bir daha dönmez. Başkenti düşen kaybeder.";

pub fn note(n: &crate::sim::campaign::Note, map: &crate::sim::campaign::WorldMap) -> String {
    use crate::sim::campaign::Note;
    match n {
        Note::Captured(r, s) => format!("{} düştü: artık {} toprağı.", map.regions[*r].name, side(*s)),
        Note::Held(r, s) => format!("{} tutuldu: {} saldırıyı püskürttü.", map.regions[*r].name, side(*s)),
        Note::Fell(k) => format!("{} düştü; sonraki savaşa yetişemeyecek.", kind(*k)),
        Note::LeaderWounded(k, w) => format!("{} düştü ama kalktı; sonraki savaşa {w} can eksik gelecek.", kind(*k)),
        Note::Wounded(k, w) => format!("{} yaralı: sonraki savaşta {w} can eksik.", kind(*k)),
        Note::Defected(k) => format!("{} isyana geçti; bundan sonra Lucifer'in safında.", kind(*k)),
        Note::Momentum(s) => format!("{} zaferle ilerliyor: sonraki savaşta +2 birlik.", side(*s)),
    }
}

pub fn ending(e: crate::sim::campaign::Ending) -> (&'static str, &'static str) {
    use crate::sim::campaign::Ending;
    match e {
        Ending::Fall => (
            "DÜŞÜŞ",
            "İsyan bastırıldı. Michael'ın kılıcı Lucifer'i göklerin kıyısından aşağı itti; ardından gelenler Gölge Kıyısı'na sürüldü. Gökler yeniden altın, ama Kızıl Ay'ın izi bir daha silinmeyecek.",
        ),
        Ending::Eternal => (
            "SONSUZ SAVAŞ",
            "Ne taht düştü ne isyan söndü. Cepheler el değiştirdi, kanatlar kırıldı, ama gökler bir sınırla ikiye çizildi. Savaş bitmedi; yalnız bir sonraki çağa ertelendi.",
        ),
        Ending::Divided => (
            "GÖKLER BÖLÜNDÜ",
            "Lucifer tahtın basamağına çıktı. Michael'ın ordusu göklerin yarısına çekildi; Kızıl Ay artık her gece doğuyor. Birinci çağ bir zaferle değil, bir yarılmayla bitti.",
        ),
    }
}
