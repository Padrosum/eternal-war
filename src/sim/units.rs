//! Taraflar, birlik türleri, arazi ve sabit değerler.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Default)]
pub enum Side {
    /// Michael'ın Göksel Ordusu
    #[default]
    Heaven,
    /// Lucifer'ın isyanı
    Rebel,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::Heaven => Side::Rebel,
            Side::Rebel => Side::Heaven,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Guard,
    Archer,
    Seraph,
    Michael,
    Gabriel,
    Raphael,
    Azrael,
    Azazel,
    Semyaza,
    RedDemon,
    Imp,
    Hooded,
    EyeBeast,
    Lucifer,
    // cehennem efendileri: Lucifer'in safına geçen büyük melekler
    Mammon,
    Belphegor,
    Baal,
    Beelzebub,
    Asmodeus,
    Astaroth,
    Satan,
    Uriel,
    Sentinel,
    Fallen,
}

/// Komutan yeteneği.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ability {
    None,
    /// Bitişik dostlara +1 saldırı zarı (Michael, Lucifer).
    Banner,
    /// 2 karo içindeki dostlara +1 hareket (Cebrail'in borusu).
    Herald,
    /// Tur başında bitişik dostlar ve kendisi 1 can (Raphael).
    Heal,
    /// 3 ve üstü isabet (Azrail).
    Reaper,
    /// Şüphe: dostları öldükçe ve Kızıl Ay'da taraf değiştirebilir (Azazel, Semyaza).
    Doubt,
    /// Açgözlülük: öldürdüğü her birlikten 2 can alır (Mammon).
    Greed,
    /// Uyuşukluk: bitişik düşmanların hareketi 1 eksik (Belphegor).
    Sloth,
    /// Kurban: bitişikte bir dostu düşünce 2 can kazanır (Baal).
    Sacrifice,
    /// Veba: tur başında bitişik düşmanlar 1 yara alır, öldürmez (Beelzebub).
    Plague,
    /// Öfke: canı yarıya inince +2 saldırı zarı (Asmodeus).
    Wrath,
    /// Kehanet: saldırdığı birlik 1 eksik savunma zarı atar (Astaroth).
    Prophecy,
    /// Ayartma: tur başında 2 karo içindeki şüpheli meleklere +1 şüphe (Satan).
    Temptation,
}

#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub hp: u8,
    pub atk: u8,
    pub def: u8,
    pub mov: u8,
    /// 1 yakın dövüş; >1 menzilli (bitişikken de atar ama karşılık yer).
    pub range: u8,
    pub hero: bool,
    pub ability: Ability,
}

const fn st(hp: u8, atk: u8, def: u8, mov: u8, range: u8, hero: bool, ability: Ability) -> Stats {
    Stats { hp, atk, def, mov, range, hero, ability }
}

impl Kind {
    pub const COUNT: usize = 24;
    pub const LORDS: [Kind; 7] = [Kind::Mammon, Kind::Belphegor, Kind::Baal, Kind::Beelzebub, Kind::Asmodeus, Kind::Astaroth, Kind::Satan];

    pub const ALL: [Kind; Kind::COUNT] = [
        Kind::Guard,
        Kind::Archer,
        Kind::Seraph,
        Kind::Michael,
        Kind::Gabriel,
        Kind::Raphael,
        Kind::Azrael,
        Kind::Azazel,
        Kind::Semyaza,
        Kind::RedDemon,
        Kind::Imp,
        Kind::Hooded,
        Kind::EyeBeast,
        Kind::Lucifer,
        Kind::Mammon,
        Kind::Belphegor,
        Kind::Baal,
        Kind::Beelzebub,
        Kind::Asmodeus,
        Kind::Astaroth,
        Kind::Satan,
        Kind::Uriel,
        Kind::Sentinel,
        Kind::Fallen,
    ];

    pub fn stats(self) -> Stats {
        use Ability as A;
        match self {
            Kind::Uriel => st(6, 4, 2, 4, 1, true, A::None),
            Kind::Sentinel => st(5, 2, 4, 2, 1, false, A::None),
            Kind::Fallen => st(4, 4, 2, 4, 1, false, A::None),
            Kind::Guard => st(4, 3, 3, 3, 1, false, A::None),
            Kind::Archer => st(3, 3, 1, 3, 3, false, A::None),
            Kind::Seraph => st(3, 4, 2, 5, 1, false, A::None),
            Kind::Michael => st(10, 5, 4, 4, 1, true, A::Banner),
            Kind::Gabriel => st(6, 3, 3, 5, 1, true, A::Herald),
            Kind::Raphael => st(6, 2, 3, 4, 1, true, A::Heal),
            Kind::Azrael => st(6, 4, 2, 4, 1, true, A::Reaper),
            Kind::Azazel => st(5, 3, 2, 4, 2, true, A::Doubt),
            Kind::Semyaza => st(5, 3, 2, 4, 3, true, A::Doubt),
            Kind::RedDemon => st(5, 4, 2, 3, 1, false, A::None),
            Kind::Imp => st(2, 2, 1, 6, 1, false, A::None),
            Kind::Hooded => st(3, 3, 1, 3, 2, false, A::None),
            Kind::EyeBeast => st(6, 2, 3, 2, 1, false, A::None),
            Kind::Lucifer => st(10, 5, 4, 4, 1, true, A::Banner),
            Kind::Mammon => st(7, 3, 3, 4, 1, true, A::Greed),
            Kind::Belphegor => st(8, 3, 4, 3, 1, true, A::Sloth),
            Kind::Baal => st(7, 4, 3, 4, 1, true, A::Sacrifice),
            Kind::Beelzebub => st(6, 3, 2, 5, 1, true, A::Plague),
            Kind::Asmodeus => st(6, 4, 2, 4, 1, true, A::Wrath),
            Kind::Astaroth => st(5, 3, 2, 4, 3, true, A::Prophecy),
            Kind::Satan => st(6, 3, 2, 5, 2, true, A::Temptation),
        }
    }

    /// Ordunun başı: düşerse ordu bozulur (komutan kuralı açıkken).
    pub fn is_leader(self) -> bool {
        matches!(self, Kind::Michael | Kind::Lucifer)
    }

    /// Cehennem efendisi (sefer bölgelerinin efendileri).
    pub fn is_lord(self) -> bool {
        Kind::LORDS.contains(&self)
    }

    /// Birliğin ilk safı (Azazel ve Semyaza Göksel Ordu'da başlar).
    pub fn native_side(self) -> Side {
        match self {
            Kind::Fallen | Kind::RedDemon | Kind::Imp | Kind::Hooded | Kind::EyeBeast | Kind::Lucifer => Side::Rebel,
            k if k.is_lord() => Side::Rebel,
            _ => Side::Heaven,
        }
    }

    pub fn model(self) -> &'static str {
        match self {
            Kind::Uriel => "uriel",
            Kind::Sentinel => "sentinel",
            Kind::Fallen => "fallen",
            Kind::Guard => "angel_guard",
            Kind::Archer => "angel_archer",
            Kind::Seraph => "seraph",
            Kind::Michael => "michael",
            Kind::Gabriel => "gabriel",
            Kind::Raphael => "raphael",
            Kind::Azrael => "azrael",
            Kind::Azazel => "azazel",
            Kind::Semyaza => "semyaza",
            Kind::RedDemon => "red_demon",
            Kind::Imp => "imp",
            Kind::Hooded => "hooded",
            Kind::EyeBeast => "eye_beast",
            Kind::Lucifer => "lucifer",
            Kind::Mammon => "mammon",
            Kind::Belphegor => "belphegor",
            Kind::Baal => "baal",
            Kind::Beelzebub => "beelzebub",
            Kind::Asmodeus => "asmodeus",
            Kind::Astaroth => "astaroth",
            Kind::Satan => "satan",
        }
    }

    pub fn index(self) -> usize {
        Kind::ALL.iter().position(|k| *k == self).unwrap_or(0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Terrain {
    Cloud,
    Marble,
    Throne,
    Garden,
    Pillars,
    Blood,
    Shadow,
}

impl Terrain {
    pub const ALL: [Terrain; 7] =
        [Terrain::Cloud, Terrain::Marble, Terrain::Throne, Terrain::Garden, Terrain::Pillars, Terrain::Blood, Terrain::Shadow];

    pub fn move_cost(self) -> u8 {
        match self {
            Terrain::Garden | Terrain::Pillars | Terrain::Blood => 2,
            _ => 1,
        }
    }

    /// Bu karoda savunana eklenen zar.
    pub fn def_bonus(self) -> i8 {
        match self {
            Terrain::Garden | Terrain::Pillars | Terrain::Throne => 1,
            _ => 0,
        }
    }

    /// Bu karodan saldırana eklenen zar (tarafa göre).
    pub fn atk_bonus(self, side: Side) -> i8 {
        match (self, side) {
            (Terrain::Blood, _) => -1,
            (Terrain::Shadow, Side::Rebel) => 1,
            (Terrain::Pillars, Side::Heaven) => 1,
            _ => 0,
        }
    }

    pub fn model(self) -> &'static str {
        match self {
            Terrain::Cloud => "cloud",
            Terrain::Marble => "marble",
            Terrain::Throne => "throne",
            Terrain::Garden => "garden",
            Terrain::Pillars => "pillars",
            Terrain::Blood => "blood",
            Terrain::Shadow => "shadow",
        }
    }
}
