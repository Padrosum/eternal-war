//! Güvenilen yerel ağ için tek maç. Sunucu hamle sırasını ve kuralları doğrular.
//! Tohum istemcilere de gider. Dereceli veya açık internet için kullanılmaz.
use crate::sim::{
    ai::Action,
    battle::{Battle, Setup},
    save::{self, SaveData},
    units::Side,
};
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Mutex,
        mpsc::{self, Receiver, Sender},
    },
    time::Duration,
};
const VERSION: &str = "EW3";
const WAIT: Duration = Duration::from_secs(2);
fn wire(setup: Setup, actions: Vec<Action>) -> String {
    SaveData {
        mode: 3,
        base: setup,
        campaign: None,
        battle: Some((setup, actions)),
    }
    .to_text()
}
struct Host {
    battle: Battle,
    log: Vec<Action>,
    codes: [String; 3],
}
impl Host {
    fn reply(&mut self, s: &str) -> Option<String> {
        let (head, body) = s.split_once('\n')?;
        let mut h = head.split_whitespace();
        if h.next()? != VERSION {
            return None;
        }
        let code = h.next()?;
        let role = self.codes.iter().position(|k| k == code)?;
        let cursor = h.next()?.parse::<usize>().ok()?;
        if !body.is_empty() && role == self.battle.active.index() && cursor == self.log.len() && cursor < 20000 {
            let (_, actions) = SaveData::from_text(body)?.battle?;
            if let [a] = actions[..]
                && save::apply(&mut self.battle, a)
            {
                self.log.push(a);
            }
        }
        let start = cursor.min(self.log.len());
        Some(format!(
            "{VERSION} {role} {start}\n{}",
            wire(self.battle.setup, self.log[start..].to_vec())
        ))
    }
}
fn timed(s: &TcpStream) -> std::io::Result<()> {
    s.set_read_timeout(Some(WAIT))?;
    s.set_write_timeout(Some(WAIT))
}
fn serve_one(host: &mut Host, mut stream: TcpStream) -> std::io::Result<()> {
    timed(&stream)?;
    let mut s = String::new();
    (&mut stream).take(4097).read_to_string(&mut s)?;
    if s.len() <= 4096
        && let Some(r) = host.reply(&s)
    {
        stream.write_all(r.as_bytes())?;
    }
    Ok(())
}
pub fn serve(addr: String, setup: Setup) -> std::io::Result<()> {
    if setup.mission == crate::sim::orders::Mission::Oracle {
        return Err(std::io::Error::other("Tanrının Gözü yalnızca yerel izleme içindir."));
    }
    let codes = ["EW_GOLD", "EW_RED", "EW_VIEW"].map(|k| std::env::var(k).unwrap_or_default());
    if codes
        .iter()
        .any(|c| c.len() < 8 || c.len() > 96 || c.contains(char::is_whitespace) || codes.iter().filter(|o| o == &c).count() != 1)
    {
        return Err(std::io::Error::other("Üç farklı davet kodu gerekli (8–96 karakter)."));
    }
    let mut host = Host {
        battle: Battle::new(setup),
        codes,
        log: vec![],
    };
    for stream in TcpListener::bind(addr)?.incoming().flatten() {
        let playing = host.battle.winner.is_none();
        let _ = serve_one(&mut host, stream);
        if playing && let Some((winner, _)) = host.battle.winner {
            crate::league::finish(winner.index());
        }
    }
    Ok(())
}
fn fetch(addr: SocketAddr, key: &str, cursor: usize, body: &str) -> Option<(usize, Setup, Vec<Action>)> {
    let mut s = TcpStream::connect_timeout(&addr, WAIT).ok()?;
    timed(&s).ok()?;
    write!(s, "{VERSION} {key} {cursor}\n{body}").ok()?;
    s.shutdown(std::net::Shutdown::Write).ok()?;
    let mut reply = String::new();
    s.take(1024 * 1024).read_to_string(&mut reply).ok()?;
    let (head, data) = reply.split_once('\n')?;
    let mut h = head.split_whitespace();
    if h.next()? != VERSION {
        return None;
    }
    let role = h.next()?.parse().ok()?;
    if h.next()?.parse::<usize>().ok()? != cursor {
        return None;
    }
    let (setup, actions) = SaveData::from_text(data)?.battle?;
    Some((role, setup, actions))
}
pub struct Client {
    pub seat: Option<Side>,
    pub pending: bool,
    tx: Sender<(usize, Action)>,
    rx: Mutex<Receiver<Action>>,
}
impl Client {
    pub fn join(addr: &str, key: String) -> Option<(Self, Setup)> {
        let addr = addr.parse().ok()?;
        let (role, setup, history) = fetch(addr, &key, 0, "")?;
        let (tx, input) = mpsc::channel::<(usize, Action)>();
        let (output, rx) = mpsc::channel();
        let mut cursor = history.len();
        for a in history {
            output.send(a).ok()?;
        }
        std::thread::spawn(move || {
            let mut body = String::new();
            loop {
                match input.recv_timeout(Duration::from_millis(250)) {
                    Ok((index, a)) if index == cursor => body = wire(setup, vec![a]),
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    _ => {}
                }
                if let Some((r, s, actions)) = fetch(addr, &key, cursor, &body) {
                    if r != role || s != setup {
                        break;
                    }
                    for a in actions {
                        body.clear();
                        cursor += 1;
                        if output.send(a).is_err() {
                            return;
                        }
                    }
                }
            }
        });
        let seat = [Some(Side::Heaven), Some(Side::Rebel), None].get(role).copied()?;
        Some((
            Self {
                seat,
                pending: false,
                tx,
                rx: Mutex::new(rx),
            },
            setup,
        ))
    }
    pub fn submit(&mut self, n: usize, a: Action) {
        if !self.pending {
            self.pending = self.tx.send((n, a)).is_ok();
        }
    }
    pub fn receive(&mut self) -> Option<Action> {
        self.rx.lock().ok()?.try_recv().ok()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn host() -> Host {
        Host {
            battle: Battle::new(Setup::default()),
            log: vec![],
            codes: ["gold".into(), "red".into(), "view".into()],
        }
    }
    #[test]
    fn rejects_old_duplicate_and_wrong_seat() {
        let mut h = host();
        let body = wire(Setup::default(), vec![Action::EndTurn]);
        for (code, n) in [("view", 0), ("red", 0), ("gold", 1), ("gold", 0), ("gold", 0), ("red", 0)] {
            h.reply(&format!("{VERSION} {code} {n}\n{body}")).unwrap();
        }
        assert_eq!(h.log.len(), 1);
        assert!(h.reply("EW1 gold 0\n").is_none());
        assert!(h.reply("EW2a gold 0\n").is_none());
        assert!(h.reply("EW3 bad 0\n").is_none());
    }
    #[test]
    fn reconnect_and_watch() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let t = std::thread::spawn(move || {
            let mut h = host();
            for s in listener.incoming().take(3) {
                serve_one(&mut h, s.unwrap()).unwrap();
            }
        });
        let b = wire(Setup::default(), vec![Action::EndTurn]);
        assert_eq!(fetch(addr, "gold", 0, &b).unwrap().2, vec![Action::EndTurn]);
        assert_eq!(fetch(addr, "red", 1, &b).unwrap().2.len(), 1);
        assert_eq!(fetch(addr, "view", 0, "").unwrap().2.len(), 2);
        t.join().unwrap();
    }
}
