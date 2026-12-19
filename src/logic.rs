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

/// "Computer", "Computer 2", ...: numbered because a stored team can't hold a name twice.
pub fn is_computer(name: &str) -> bool {
    name.strip_prefix(COMPUTER)
        .is_some_and(|n| n.is_empty() || n.strip_prefix(' ').is_some_and(|n| n.parse::<u32>().is_ok()))
}

/// The listed players plus `extra` Computers; Computers typed into the list count too.
pub fn with_computers(players: &[String], extra: usize) -> Vec<String> {
    let (computers, mut all): (Vec<String>, Vec<String>) = players.iter().cloned().partition(|p| is_computer(p));
    for n in 1..=computers.len() + extra {
        all.push(if n == 1 { COMPUTER.into() } else { format!("{COMPUTER} {n}") });
    }
    all
}

/// Split players into two teams as equal as possible, all Computers on the same one.
/// With an odd count the Computers' team gets the extra slot.
fn distribute(players: &[String]) -> [Vec<String>; 2] {
    let mut rng = rand::rng();
    let (mut first, mut humans): (Vec<String>, Vec<String>) = players.iter().cloned().partition(|p| is_computer(p));
    humans.shuffle(&mut rng);
    let fill = players.len().div_ceil(2).saturating_sub(first.len());
    let second = humans.split_off(fill);
    first.append(&mut humans);
    first.shuffle(&mut rng);
    let mut teams = [first, second];
    teams.shuffle(&mut rng);
    teams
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

/// Slot count and whether a Computer plays.
pub fn slots_for(players: &[String]) -> (usize, bool) {
    (players.len(), players.iter().any(|p| is_computer(p)))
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
    fn computers_share_a_team() {
        // humans, computers -> sizes of the Computers' team and the other one
        for (humans, computers, want) in
            [(3, 1, (2, 2)), (4, 1, (3, 2)), (4, 2, (3, 3)), (5, 3, (4, 4)), (2, 3, (3, 2)), (1, 3, (3, 1)), (3, 0, (2, 1))]
        {
            let names: Vec<String> = (0..humans).map(|i| format!("p{i}")).collect();
            let all = with_computers(&names, computers);
            for _ in 0..50 {
                let mut teams = distribute(&all);
                teams.sort_by_key(|t| (t.iter().filter(|p| is_computer(p)).count(), t.len()));
                let [b, a] = teams;
                assert_eq!(a.iter().filter(|p| is_computer(p)).count(), computers);
                assert_eq!((a.len(), b.len()), want);
            }
        }
    }

    #[test]
    fn computer_names() {
        assert_eq!(with_computers(&s(&["a", COMPUTER, "b"]), 2), s(&["a", "b", "Computer", "Computer 2", "Computer 3"]));
        assert!(!is_computer("Computerman") && !is_computer("Computer X"));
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
        assert_eq!(parse_maps("A\n#B\n  # C\n\nD"), s(&["A", "D"]));
        assert_eq!(map_name("BloodBath (4)"), "BloodBath");
        assert_eq!(map_name("Destination (t) (8)"), "Destination");
        assert_eq!(map_name("Python"), "Python");
        assert!(!map_fits("BloodBath (4)", 6, false));
        assert!(map_fits("BloodBath (4)", 4, false));
        assert!(!map_fits("Destination (T)", 4, true));
        assert!(map_fits("Destination (t)", 4, false));
        assert_eq!(slots_for(&with_computers(&s(&["a", "b", "c"]), 1)), (4, true));
    }
}
