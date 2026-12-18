//! Spin rules, kept free of GUI code so they can be unit-tested.
//!
//! Every spin belongs to one player: each player draws on their own, so one
//! player's luck never decides another player's weapon.

use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::weapons::WEAPON_COUNT;

#[derive(Clone, Debug)]
pub struct Player {
    pub name: String,
    /// Weapon index won on each spin, in order.
    pub results: Vec<usize>,
    /// Weapons this player has had since their last full cycle (for "no repeats").
    cycle: Vec<usize>,
}

impl Player {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            results: Vec::new(),
            cycle: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.results.clear();
        self.cycle.clear();
    }
}

/// Saved between runs; a field missing from an older save takes its default.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub spins_per_player: usize,
    /// A player does not get the same weapon again until they have had every enabled weapon.
    pub no_repeat: bool,
    /// Within one round (spin 1, spin 2, ...) no two players get the same weapon, when possible.
    pub unique_per_round: bool,
    pub enabled: [bool; WEAPON_COUNT],
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            spins_per_player: 1,
            no_repeat: true,
            unique_per_round: false,
            enabled: [true; WEAPON_COUNT],
        }
    }
}

impl Settings {
    /// Enabled weapons, in wheel order.
    pub fn pool(&self) -> Vec<usize> {
        (0..WEAPON_COUNT).filter(|&w| self.enabled[w]).collect()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Session {
    pub players: Vec<Player>,
    pub settings: Settings,
}

impl Session {
    pub fn can_spin(&self, player: usize) -> bool {
        self.players
            .get(player)
            .is_some_and(|p| p.results.len() < self.settings.spins_per_player)
            && self.settings.enabled.iter().any(|&e| e)
    }

    /// Picks the weapon for this player's next spin. The rules are relaxed in steps
    /// when they cannot all be met (for example, more players than weapons).
    pub fn pick(&self, player: usize, rng: &mut impl Rng) -> Option<usize> {
        let pool = self.settings.pool();
        let p = self.players.get(player)?;
        let round = p.results.len();

        let taken: Vec<usize> = if self.settings.unique_per_round {
            self.players
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != player)
                .filter_map(|(_, other)| other.results.get(round).copied())
                .collect()
        } else {
            Vec::new()
        };
        let cycle: &[usize] = if self.settings.no_repeat { &p.cycle } else { &[] };

        let fresh = |w: &usize| !cycle.contains(w);
        let free = |w: &usize| !taken.contains(w);
        let tiers: [Vec<usize>; 4] = [
            pool.iter().copied().filter(|w| fresh(w) && free(w)).collect(),
            pool.iter().copied().filter(|w| free(w)).collect(),
            pool.iter().copied().filter(|w| fresh(w)).collect(),
            pool.clone(),
        ];
        tiers.iter().find(|t| !t.is_empty())?.choose(rng).copied()
    }

    pub fn record(&mut self, player: usize, weapon: usize) {
        let pool = self.settings.pool();
        let Some(p) = self.players.get_mut(player) else {
            return;
        };
        p.results.push(weapon);
        if p.cycle.contains(&weapon) {
            p.cycle.clear();
        }
        p.cycle.push(weapon);
        if pool.iter().all(|w| p.cycle.contains(w)) {
            p.cycle.clear();
        }
    }

    /// Every spin still to do, round by round: everyone's spin 1, then everyone's spin 2, ...
    pub fn queue_all(&self) -> Vec<usize> {
        let mut queue = Vec::new();
        for round in 0..self.settings.spins_per_player {
            for (i, p) in self.players.iter().enumerate() {
                if p.results.len() <= round {
                    queue.push(i);
                }
            }
        }
        queue
    }

    pub fn clear_results(&mut self) {
        self.players.iter_mut().for_each(Player::clear);
    }

    /// Number of result columns to show.
    pub fn rounds_shown(&self) -> usize {
        self.players
            .iter()
            .map(|p| p.results.len())
            .max()
            .unwrap_or(0)
            .max(self.settings.spins_per_player)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use std::collections::HashSet;

    fn session(players: usize, spins: usize) -> Session {
        let mut s = Session::default();
        s.settings.spins_per_player = spins;
        s.players = (0..players).map(|i| Player::new(format!("P{i}"))).collect();
        s
    }

    fn run_all(s: &mut Session, rng: &mut StdRng) {
        for p in s.queue_all() {
            let w = s.pick(p, rng).expect("a weapon");
            s.record(p, w);
        }
    }

    #[test]
    fn no_repeat_gives_every_weapon_before_repeating() {
        let mut rng = StdRng::seed_from_u64(1);
        let mut s = session(1, WEAPON_COUNT * 3);
        run_all(&mut s, &mut rng);
        for chunk in s.players[0].results.chunks(WEAPON_COUNT) {
            let distinct: HashSet<_> = chunk.iter().collect();
            assert_eq!(distinct.len(), WEAPON_COUNT);
        }
    }

    #[test]
    fn unique_per_round_gives_different_weapons_in_a_round() {
        let mut rng = StdRng::seed_from_u64(2);
        let mut s = session(4, 10);
        s.settings.unique_per_round = true;
        run_all(&mut s, &mut rng);
        for round in 0..10 {
            let got: HashSet<_> = s.players.iter().map(|p| p.results[round]).collect();
            assert_eq!(got.len(), 4, "round {round}");
        }
    }

    #[test]
    fn more_players_than_weapons_still_works() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut s = session(WEAPON_COUNT + 3, 2);
        s.settings.unique_per_round = true;
        run_all(&mut s, &mut rng);
        assert!(s.players.iter().all(|p| p.results.len() == 2));
    }

    #[test]
    fn disabled_weapons_are_never_picked() {
        let mut rng = StdRng::seed_from_u64(4);
        let mut s = session(3, 20);
        s.settings.enabled = [false; WEAPON_COUNT];
        for w in [0, 5, 13] {
            s.settings.enabled[w] = true;
        }
        run_all(&mut s, &mut rng);
        for p in &s.players {
            assert!(p.results.iter().all(|w| [0, 5, 13].contains(w)));
        }
    }

    #[test]
    fn nothing_enabled_means_no_spin() {
        let mut s = session(1, 1);
        s.settings.enabled = [false; WEAPON_COUNT];
        assert!(!s.can_spin(0));
        assert_eq!(s.pick(0, &mut StdRng::seed_from_u64(5)), None);
    }

    #[test]
    fn queue_goes_round_by_round_and_skips_done_spins() {
        let mut s = session(2, 3);
        assert_eq!(s.queue_all(), vec![0, 1, 0, 1, 0, 1]);
        s.record(0, 0);
        assert_eq!(s.queue_all(), vec![1, 0, 1, 0, 1]);
    }
}
