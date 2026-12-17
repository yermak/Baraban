//! Game rules ported from the original Go usecase + TS map helpers.

use rand::seq::SliceRandom;
use rand::RngExt;

pub const RACES: [&str; 4] = ["Terran", "Protoss", "Zerg", "Random"];
pub const COMPUTER: &str = "Computer";

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub name: String,
    pub race: String,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub id: String,
    pub map: String,
    pub teams: [Vec<Player>; 2],
    pub created_at: String,
    /// None = draft or skipped.
    pub winning_team: Option<u8>,
}

/// Split players into two equal teams, adding a Computer when the count is odd.
/// Two Computers (one listed + one added) go to opposite teams: a team can't hold
/// the same name twice.
fn distribute(players: &[String]) -> [Vec<String>; 2] {
    let mut list = players.to_vec();
    if list.len() % 2 == 1 {
        list.push(COMPUTER.into());
    }
    let computers = list.iter().filter(|p| *p == COMPUTER).count();
    if computers == 2 {
        list.retain(|p| p != COMPUTER);
    }
    list.shuffle(&mut rand::rng());
    let mut second = list.split_off(list.len() / 2);
    if computers == 2 {
        list.push(COMPUTER.into());
        second.push(COMPUTER.into());
    }
    [list, second]
}

/// First 4 picks use every race once in shuffled order, then any race.
fn assign_races(n: usize) -> Vec<String> {
    let mut rng = rand::rng();
    let mut pool = RACES;
    pool.shuffle(&mut rng);
    (0..n)
        .map(|i| if i < 4 { pool[i] } else { RACES[rng.random_range(0..4)] }.to_string())
        .collect()
}

fn generate_once(players: &[String], maps: &[String]) -> ([Vec<Player>; 2], String) {
    let teams = distribute(players).map(|names| {
        let races = assign_races(names.len());
        names.into_iter().zip(races).map(|(name, race)| Player { name, race }).collect()
    });
    let map = maps[rand::rng().random_range(0..maps.len())].clone();
    (teams, map)
}

fn same_split(teams: &[Vec<Player>; 2], prev: &[Vec<String>]) -> bool {
    if prev.len() < 2 {
        return false;
    }
    fn set<'a>(it: impl Iterator<Item = &'a str>) -> std::collections::BTreeSet<&'a str> {
        it.collect()
    }
    let c0 = set(teams[0].iter().map(|p| p.name.as_str()));
    let c1 = set(teams[1].iter().map(|p| p.name.as_str()));
    let p0 = set(prev[0].iter().map(String::as_str));
    let p1 = set(prev[1].iter().map(String::as_str));
    (c0 == p0 && c1 == p1) || (c0 == p1 && c1 == p0)
}

/// Random teams/races/map whose team split differs from `prev` when possible
/// (50 tries, then the last attempt).
pub fn generate(players: &[String], maps: &[String], prev: &[Vec<String>]) -> ([Vec<Player>; 2], String) {
    let mut last = generate_once(players, maps);
    if players.len() <= 2 {
        return last;
    }
    for _ in 1..50 {
        if !same_split(&last.0, prev) {
            break;
        }
        last = generate_once(players, maps);
    }
    last
}

/// Drop recently used maps; if nothing is left, allow the oldest of them back first.
pub fn fresh_maps(maps: &[String], recent: &[&str]) -> Vec<String> {
    for n in (1..=recent.len()).rev() {
        let fresh: Vec<String> = maps.iter().filter(|m| !recent[..n].contains(&m.as_str())).cloned().collect();
        if !fresh.is_empty() {
            return fresh;
        }
    }
    maps.to_vec()
}

pub fn parse_players(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect()
}

/// A map line is anything but blanks and "#" comments.
pub fn is_map_line(line: &str) -> bool {
    let t = line.trim();
    !t.is_empty() && !t.starts_with('#')
}

pub fn parse_maps(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| is_map_line(l)).map(String::from).collect()
}

/// "(N)" and "(t)" tags found in a map line, in order.
fn tags(map: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(off) = map[i..].find('(') {
        let start = i + off;
        if let Some(len) = map[start + 1..].find(')') {
            let inner = &map[start + 1..start + 1 + len];
            let ok = inner.eq_ignore_ascii_case("t") || (!inner.is_empty() && inner.bytes().all(|b| b.is_ascii_digit()));
            if ok {
                out.push((start, start + len + 2, inner.to_ascii_lowercase()));
                i = start + len + 2;
                continue;
            }
        }
        i = start + 1;
    }
    out
}

/// Name without "(N)" / "(t)" tags: what gets spun, shown and stored.
pub fn map_name(map: &str) -> String {
    let mut s = String::new();
    let mut last = 0;
    for (a, b, _) in tags(map) {
        s.push_str(map[last..a].trim_end());
        last = b;
    }
    s.push_str(&map[last..]);
    s.trim().to_string()
}

/// Slot count (players + added Computer) and whether a Computer plays.
pub fn slots_for(players: &[String]) -> (usize, bool) {
    let adds = players.len() % 2 == 1;
    (players.len() + adds as usize, adds || players.iter().any(|p| p == COMPUTER))
}

/// "(N)" caps the slots, "(t)" maps can't host a Computer.
pub fn map_fits(map: &str, slots: usize, has_computer: bool) -> bool {
    let t = tags(map);
    if let Some((_, _, n)) = t.iter().find(|(_, _, n)| n != "t") {
        if n.parse::<usize>().unwrap_or(usize::MAX) < slots {
            return false;
        }
    }
    !(has_computer && t.iter().any(|(_, _, n)| n == "t"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn teams_balanced_with_computer() {
        let (teams, map) = generate(&s(&["a", "b", "c"]), &s(&["m"]), &[]);
        assert_eq!(teams[0].len(), 2);
        assert_eq!(teams[1].len(), 2);
        assert!(teams.iter().flatten().any(|p| p.name == COMPUTER));
        assert_eq!(map, "m");
    }

    #[test]
    fn listed_computer_plus_added_split_apart() {
        for _ in 0..50 {
            let [a, b] = distribute(&s(&["a", "b", COMPUTER]));
            assert_eq!((a.len(), b.len()), (2, 2));
            assert!(a.iter().any(|p| p == COMPUTER) && b.iter().any(|p| p == COMPUTER));
        }
    }

    #[test]
    fn first_four_races_unique() {
        let mut r = assign_races(4);
        r.sort();
        r.dedup();
        assert_eq!(r.len(), 4);
    }

    #[test]
    fn respin_changes_split() {
        let players = s(&["a", "b", "c", "d"]);
        let prev = vec![s(&["a", "b"]), s(&["c", "d"])];
        for _ in 0..20 {
            let (teams, _) = generate(&players, &s(&["m"]), &prev);
            assert!(!same_split(&teams, &prev));
        }
    }

    #[test]
    fn fresh_maps_falls_back() {
        let maps = s(&["A", "B"]);
        assert_eq!(fresh_maps(&maps, &["A", ""]), s(&["B"]));
        assert_eq!(fresh_maps(&maps, &["A", "B"]), s(&["B"]));
        assert_eq!(fresh_maps(&s(&["A"]), &["A"]), s(&["A"]));
    }

    #[test]
    fn map_tags() {
        assert_eq!(map_name("BloodBath (4)"), "BloodBath");
        assert_eq!(map_name("Destination (t) (8)"), "Destination");
        assert_eq!(map_name("Python"), "Python");
        assert!(!map_fits("BloodBath (4)", 6, false));
        assert!(map_fits("BloodBath (4)", 4, false));
        assert!(!map_fits("Destination (T)", 4, true));
        assert!(map_fits("Destination (t)", 4, false));
        assert_eq!(slots_for(&s(&["a", "b", "c"])), (4, true));
    }
}
