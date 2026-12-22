//! Oyuncuya görünen metinler (Türkçe). Uzun tire kullanılmaz.

use crate::sim::battle::{Event, Front, Mod, WinReason};
use crate::sim::units::{Ability, Kind, Side, Terrain};

pub static EN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn en() -> bool {
    EN.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn tr<'a>(tr: &'a str, english: &'a str) -> &'a str {
    if en() { english } else { tr }
}
pub const TITLE: &str = "THE BEING ONE";
pub const SUBTITLE: &str = "ETERNAL WAR";
pub const AGE: &str = "Birinci Çağ · Göklerdeki İsyan";

pub fn side(s: Side) -> &'static str {
    if en() {
        return match s {
            Side::Heaven => "Host of Heaven",
            Side::Rebel => "Rebellion",
        };
    }
    match s {
        Side::Heaven => "Göksel Ordu",
        Side::Rebel => "İsyan",
    }
}

pub fn kind(k: Kind) -> &'static str {
    if en() {
        return match k {
            Kind::Guard => "Angel Guard",
            Kind::Archer => "Light Archer",
            Kind::Seraph => "Seraph",
            Kind::Michael => "Michael",
            Kind::Gabriel => "Gabriel",
            Kind::Raphael => "Raphael",
            Kind::Azrael => "Azrael",
            Kind::Azazel => "Azazel",
            Kind::Semyaza => "Semyaza",
            Kind::RedDemon => "Red Rebel",
            Kind::Imp => "Imp Swarm",
            Kind::Hooded => "Shadow Mage",
            Kind::EyeBeast => "Many Eyes",
            Kind::Lucifer => "Lucifer",
            Kind::Mammon => "Mammon",
            Kind::Belphegor => "Belphegor",
            Kind::Baal => "Baal",
            Kind::Beelzebub => "Beelzebub",
            Kind::Asmodeus => "Asmodeus",
            Kind::Astaroth => "Astaroth",
            Kind::Uriel => "Uriel",
            Kind::Sentinel => "Throne Guard",
            Kind::Fallen => "Fallen Angel",
            Kind::Satan => "Satan",
        };
    }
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
        Kind::Uriel => "Uriel",
        Kind::Sentinel => "Taht Muhafızı",
        Kind::Fallen => "Düşmüş Melek",
        Kind::Satan => "Satan",
    }
}

/// Birlik kartındaki tek satırlık tanım.
pub fn epithet(k: Kind) -> &'static str {
    if en() {
        return match k {
            Kind::Guard => "Holds the line.",
            Kind::Archer => "Shoots across three tiles.",
            Kind::Seraph => "Six wings and a fiery blade.",
            Kind::Michael => "Leader of the Host.",
            Kind::Gabriel => "His horn quickens allies.",
            Kind::Raphael => "Heals adjacent allies.",
            Kind::Azrael => "His scythe hits on 3+.",
            Kind::Azazel => "A mage torn by doubt.",
            Kind::Semyaza => "Doubt gnaws at the watcher.",
            Kind::RedDemon => "Frontline fighter.",
            Kind::Imp => "Swift raiders.",
            Kind::Hooded => "Strikes from afar.",
            Kind::EyeBeast => "Armoured beast.",
            Kind::Lucifer => "Leader of the rebellion.",
            Kind::Mammon => "Greed.",
            Kind::Belphegor => "Sloth.",
            Kind::Baal => "Sacrifice.",
            Kind::Beelzebub => "Plague.",
            Kind::Asmodeus => "Wrath.",
            Kind::Astaroth => "Prophecy.",
            Kind::Uriel => "Fire blade.",
            Kind::Sentinel => "Watchman.",
            Kind::Fallen => "Rebel soldier.",
            Kind::Satan => "Tempter.",
        };
    }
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
        Kind::Uriel => "Ateş kılıcı",
        Kind::Sentinel => "Meclis nöbetçisi",
        Kind::Fallen => "İsyan eri",
        Kind::Satan => "Ayartıcı, hasım. Şüpheye fısıldar.",
    }
}

pub fn ability(a: Ability) -> Option<&'static str> {
    if en() {
        return match a {
            Ability::None => None,
            Ability::Banner => Some("Banner · adjacent allies +1 attack die"),
            Ability::Herald => Some("Horn · allies within 2 gain 1 move"),
            Ability::Heal => Some("Heal · adjacent allies +1 HP each turn"),
            Ability::Reaper => Some("Reaper · hits on 3+"),
            Ability::Doubt => Some("Doubt · defects at 4"),
            Ability::Greed => Some("Greed · heal 2 on kill"),
            Ability::Sloth => Some("Sloth · adjacent enemies lose 1 move"),
            Ability::Sacrifice => Some("Sacrifice · heal 2 when an adjacent ally dies"),
            Ability::Plague => Some("Plague · adjacent enemies lose 1 HP"),
            Ability::Wrath => Some("Wrath · +2 attack dice at half HP"),
            Ability::Prophecy => Some("Prophecy · target loses 1 defence die"),
            Ability::Temptation => Some("Tempt · +1 doubt within 2"),
        };
    }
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
    if en() {
        return match t {
            Terrain::Cloud => "Cloud",
            Terrain::Marble => "Marble",
            Terrain::Throne => "Throne",
            Terrain::Garden => "Garden",
            Terrain::Pillars => "Pillars",
            Terrain::Blood => "Blood Lake",
            Terrain::Shadow => "Shadow",
        };
    }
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
    if en() {
        return match t {
            Terrain::Cloud => "Move 1",
            Terrain::Marble => "Move 1",
            Terrain::Throne => "Defence +1 · hold 3 turns to win as Rebels",
            Terrain::Garden => "Move 2 · defence +1",
            Terrain::Pillars => "Move 2 · defence +1 · angels +1 attack",
            Terrain::Blood => "Move 2 · attack −1",
            Terrain::Shadow => "Move 1 · rebels +1 attack",
        };
    }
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
    if en() {
        return match f {
            Front::Council => "Heavenly Council",
            Front::Garden => "Garden Border",
            Front::BloodLakes => "Blood Lakes",
            Front::ShadowShore => "Shadow Shore",
        };
    }
    match f {
        Front::Council => "Göksel Meclis",
        Front::Garden => "Bahçe Sınırı",
        Front::BloodLakes => "Kan Gölleri",
        Front::ShadowShore => "Gölge Kıyısı",
    }
}

pub fn front_lore(f: Front) -> &'static str {
    if en() {
        return match f {
            Front::Council => "The argument ended in steel. Take the throne and hold it for three turns.",
            Front::Garden => "Above the garden of Adam and Eve, foliage shelters the defenders.",
            Front::BloodLakes => "Blood rains down. The lakes slow movement and weaken attacks.",
            Front::ShadowShore => "The edge of heaven. Sight is limited to two tiles.",
        };
    }
    match f {
        Front::Council => "Taht önündeki tartışma kılıçla bitti. Taht meleklerin elinde; isyan onu üç tur tutarsa Meclis düşer.",
        Front::Garden => "Adem ile Havva'nın bahçesinin üstündeki gökler. Lucifer'ın yıkım göndermek istediği yer.",
        Front::BloodLakes => "Gökler kızıl yağmurla sulandı. Kan göllerinde ayak bağlanır, saldırı zayıflar.",
        Front::ShadowShore => "Göklerin bittiği yer. Ötesi Janlonala: Lucifer buraya sürülecek ya da buradan dönecek.",
    }
}

pub fn modifier(m: Mod) -> String {
    if en() {
        return match m {
            Mod::Tactic(n) => format!("Tactics {n:+}"),
            Mod::Banner(k) => format!("{} banner +1", kind(k)),
            Mod::Flank(n) => format!("flank +{n}"),
            Mod::Terrain(t, k) if k > 0 => format!("{} +{k}", terrain(t)),
            Mod::Terrain(t, k) => format!("{} {k}", terrain(t)).replace('-', "−"),
            Mod::BloodMoon => "Blood Moon +1".into(),
            Mod::Adjacent => "point blank −1".into(),
            Mod::Veteran => "Veteran +1".into(),
            Mod::Fort => "Fort +1".into(),
            Mod::Shield => "Shield +2".into(),
            Mod::Wrath => "Wrath +2".into(),
            Mod::Prophecy => "Prophecy −1".into(),
        };
    }
    match m {
        Mod::Tactic(n) => format!("Taktik {n:+}"),
        Mod::Banner(k) => format!("{} sancağı +1", kind(k)),
        Mod::Flank(n) => format!("kuşatma +{n}"),
        Mod::Terrain(t, k) if k > 0 => format!("{} +{k}", terrain(t)),
        Mod::Terrain(t, k) => format!("{} {k}", terrain(t)).replace('-', "−"),
        Mod::BloodMoon => "Kızıl Ay +1".into(),
        Mod::Adjacent => "yakından atış −1".into(),
        Mod::Veteran => "Gazi +1".into(),
        Mod::Fort => "Kale +1".into(),
        Mod::Shield => "Kalkan +2".into(),
        Mod::Wrath => "Asmodeus'un öfkesi +2".into(),
        Mod::Prophecy => "Astaroth'un kehaneti −1".into(),
    }
}

pub fn reason(r: WinReason) -> &'static str {
    if en() {
        return match r {
            WinReason::Annihilation => "The enemy was wiped out.",
            WinReason::LeaderFell => "The commander fell.",
            WinReason::Throne => "The rebels held the throne for three turns.",
            WinReason::Objective => "Mission resolved.",
            WinReason::TimeUp => "At dusk the stronger army prevailed.",
        };
    }
    match r {
        WinReason::Annihilation => "Karşı ordudan kimse kalmadı.",
        WinReason::LeaderFell => "Komutan düştü, ordu dağıldı.",
        WinReason::Throne => "Taht üç tur isyanın elinde kaldı.",
        WinReason::Objective => "Görev sonuçlandı.",
        WinReason::TimeUp => "Gün battı; meydanda daha güçlü olan kazandı.",
    }
}

/// Olay günlüğü satırı; birlik adı `name` ile çözülür.
pub fn event(e: &Event, name: impl Fn(u32) -> String) -> Option<String> {
    if en() {
        return Some(match e {
            Event::TurnStart { side: s, round } => format!("Round {round} · {}", side(*s)),
            Event::BloodMoon => "BLOOD MOON · rebels gain an attack die. Doubt grows.".into(),
            Event::Healed { unit, amount } => format!("{} healed (+{amount}).", name(*unit)),
            Event::Plague { unit, amount } => format!("Plague · {} −{amount} HP.", name(*unit)),
            Event::Tempted { unit } => format!("Satan whispers to {}.", name(*unit)),
            Event::Doubt { unit, level } => format!("{} doubts ({level}/4).", name(*unit)),
            Event::Calmed { unit, level } => format!("Michael reassures {} ({level}/4).", name(*unit)),
            Event::Defected { unit } => format!("{} defected to the rebels!", name(*unit)),
            Event::Died { unit } => format!("{} fell.", name(*unit)),
            Event::Holding { turns, .. } => format!("Rebels on the throne {turns}/3."),
            Event::Victory { side: s, .. } => format!("{} won.", side(*s)),
        });
    }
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
    if en() {
        use crate::sim::campaign::Note;
        return match n {
            Note::Captured(r, s) => format!("{} fell to {}.", map.regions[*r].name, side(*s)),
            Note::Held(r, s) => format!("{} held by {}.", map.regions[*r].name, side(*s)),
            Note::Fell(k) => format!("{} fell and misses one battle.", kind(*k)),
            Note::LeaderWounded(k, w) => format!("{} returns with {w} wounds.", kind(*k)),
            Note::Wounded(k, w) => format!("{} carries {w} wounds.", kind(*k)),
            Note::Defected(k) => format!("{} has joined Lucifer.", kind(*k)),
            Note::Momentum(s) => format!("{} gains two reinforcements.", side(*s)),
        };
    }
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
    if en() {
        use crate::sim::campaign::Ending;
        return match e {
            Ending::Fall => ("THE FALL", "Michael drove Lucifer over the edge of heaven. The uprising is over."),
            Ending::Eternal => ("ETERNAL WAR", "The throne stands. The rebels hold out. The war goes on."),
            Ending::Divided => (
                "HEAVEN DIVIDED",
                "Lucifer claims the throne. Michael retreats with what remains of the Host.",
            ),
        };
    }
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
pub fn skill(k: Kind) -> Option<&'static str> {
    if !en() {
        return crate::sim::battle::Battle::skill(k);
    }
    Some(match k {
        Kind::Uriel => "Fire blade · 2 wounds to adjacent enemies",
        Kind::Sentinel | Kind::Michael => "Shield · +2 defence",
        Kind::Gabriel => "Teleport · 4 tiles",
        Kind::Raphael => "Heal · 2 HP",
        Kind::Lucifer => "Fear · prevent movement",
        Kind::Mammon => "Bribe · recruit a wounded soldier",
        Kind::Belphegor => "Sleep · skip a turn",
        Kind::Astaroth => "Prophecy · break shield",
        Kind::Asmodeus => "Rage · 3 wounds",
        Kind::Satan => "Tempt · +1 doubt",
        Kind::Beelzebub => "Plague · 2 wounds",
        Kind::Baal => "Sacrifice · drain 1 HP to heal 2",
        _ => return None,
    })
}

pub fn unit_title(b: &crate::sim::battle::Battle, k: Kind) -> &'static str {
    if b.setup.is_leader(k) {
        match k {
            Kind::Baal => return tr("Uruk Lideri Baal", "Baal of Uruk"),
            Kind::Semyaza => return tr("Gözcübaşı Semyaza", "Watcher Chief Semyaza"),
            _ => {}
        }
    }
    if b.setup.chapter >= 4 {
        match k {
            Kind::Guard => tr("Aram mızraklısı", "Aram spearman"),
            Kind::Archer => tr("Aram okçusu", "Aram archer"),
            Kind::Imp => tr("Uruk akıncısı", "Uruk raider"),
            Kind::RedDemon => tr("Uruk devi", "Uruk giant"),
            _ => kind(k),
        }
    } else if b.setup.second_age() {
        match k {
            Kind::Guard => tr("İnsan muhafız", "Human guard"),
            Kind::Archer => tr("İnsan okçu", "Human archer"),
            Kind::RedDemon => "Nephilim",
            Kind::Azazel => tr("Gözcü Azazel", "Watcher Azazel"),
            Kind::Semyaza => tr("Gözcü Semyaza", "Watcher Semyaza"),
            _ => kind(k),
        }
    } else {
        kind(k)
    }
}

pub fn chapter(n: u8, mission: crate::sim::orders::Mission) -> (&'static str, &'static str) {
    use crate::sim::orders::Mission::*;
    match n {
        4 if mission == Crown => (
            tr("ÜÇÜNCÜ ÇAĞ · ARAM", "THIRD AGE · ARAM"),
            tr(
                "Baal, Uruk'u topladı. Michael ile Aram adına üç kentten ikisini tut.",
                "Baal has rallied Uruk. Hold two cities for Aram with Michael.",
            ),
        ),
        4 => (
            tr("ÜÇÜNCÜ ÇAĞ · URUK", "THIRD AGE · URUK"),
            tr(
                "Baal'in devleri geçidi kapattı. On iki tur içinde doğu kalesine gir.",
                "Baal's giants barred the pass. Take the eastern keep in twelve rounds.",
            ),
        ),
        5 if mission == Gate => (
            tr("V · IRMAK ANDI", "V · RIVER OATH"),
            tr(
                "Aram tacı aldı. Uruk karşı saldırıda. Batıyı sekiz tur koru.",
                "Aram took the crown. Hold the west against Uruk for eight rounds.",
            ),
        ),
        5 => (
            tr("V · SÜRGÜN", "V · EXILE"),
            tr(
                "Uruk sokakları tuttu. İki yaralıyı doğuya götür.",
                "Uruk controls the streets. Escort two wounded east.",
            ),
        ),
        6 if mission == Siege => (
            tr("VI · SON SUR", "VI · LAST WALL"),
            tr(
                "Uruk’a giden son kapı. Doğu kalesini al.",
                "The last gate to Uruk. Take the eastern keep.",
            ),
        ),
        6 => (
            tr("VI · KIRIK TAÇ", "VI · BROKEN CROWN"),
            tr(
                "Sürgünler geri döndü. Üç kentten ikisini tut.",
                "The exiles return. Hold two of the three cities.",
            ),
        ),
        1 => (
            tr("I · GÖZCÜLER", "I · WATCHERS"),
            tr(
                "Semyaza'nın Gözcüleri saldırıyor. Michael ile batı kapısını sekiz tur tut.",
                "Semyaza's Watchers attack. Hold the western gate with Michael for eight rounds.",
            ),
        ),
        2 => (
            tr("II · NEPHILIM", "II · NEPHILIM"),
            tr(
                "Şehir düştü. İki yaralıyı doğu sınırına çıkar.",
                "The city fell. Escort two wounded soldiers east.",
            ),
        ),
        _ => (
            tr("III · TUFAN", "III · FLOOD"),
            tr(
                "Sular yükseliyor. Dokuzuncu turun sonunda tepeyi tut.",
                "Waters rise. Hold the hill at the end of round nine.",
            ),
        ),
    }
}
