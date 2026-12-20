//! Aynı yerel sunucuda takma adla oynanan dostluk ligi.
use std::{collections::BTreeMap, io, path::Path};
#[derive(Default, Debug, PartialEq)]
struct Record {
    rating: i32,
    wins: u32,
    losses: u32,
}
fn update(path: &Path, winner: &str, loser: &str) -> io::Result<()> {
    let valid = |name: &str| !name.is_empty() && name.len() <= 40 && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    if !valid(winner) || !valid(loser) || winner == loser {
        return Err(io::Error::other("Geçersiz oyuncu adları"));
    }
    let mut table = BTreeMap::new();
    let old = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    for row in old.lines() {
        let parts: Vec<_> = row.split_whitespace().collect();
        let [name, r, w, l] = parts[..] else {
            return Err(io::Error::other("Lig verisi okunamadı"));
        };
        let bad = |_| io::Error::other("Bozuk lig sayısı");
        table.insert(
            name.to_owned(),
            Record {
                rating: r.parse().map_err(bad)?,
                wins: w.parse().map_err(bad)?,
                losses: l.parse().map_err(bad)?,
            },
        );
    }
    for name in [winner, loser] {
        table.entry(name.to_owned()).or_insert(Record {
            rating: 1200,
            ..Default::default()
        });
    }
    let diff = f64::from(table[loser].rating) - f64::from(table[winner].rating);
    let delta = (32. * (1. - 1. / (1. + 10f64.powf(diff / 400.)))).round() as i32;
    let w = table.get_mut(winner).unwrap();
    w.wins += 1;
    w.rating += delta;
    let l = table.get_mut(loser).unwrap();
    l.losses += 1;
    l.rating -= delta;
    let mut entries: Vec<_> = table.into_iter().collect();
    entries.sort_by_key(|(_, r)| std::cmp::Reverse(r.rating));
    let text = entries
        .iter()
        .map(|(n, r)| format!("{} {} {} {}\n", n, r.rating, r.wins, r.losses))
        .collect::<String>();
    let temp = path.with_extension("league.tmp");
    std::fs::write(&temp, text)?;
    std::fs::rename(temp, path)
}
pub fn finish(winner: usize) {
    let (Ok(a), Ok(b)) = (std::env::var("EW_GOLD_NAME"), std::env::var("EW_RED_NAME")) else {
        return;
    };
    let names = [a, b];
    if let Some(path) = crate::store::path().map(|p| p.with_file_name("lig.tsv")) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = update(&path, &names[winner], &names[1 - winner]) {
            eprintln!("{e}");
        }
    }
}
#[test]
fn elo_tracks_both_sides() {
    let path = std::env::temp_dir().join(format!("ew-lig-{}.tsv", std::process::id()));
    update(&path, "M", "L").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "M 1216 1 0\nL 1184 0 1\n");
    update(&path, "L", "M").unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains(" 1 1"));
    std::fs::remove_file(path).unwrap();
}
