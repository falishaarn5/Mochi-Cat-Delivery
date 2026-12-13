pub mod markov;

use markov::{advance, sample, stationary, Distribution, Transition};
use serde::Serialize;
use wasm_bindgen::prelude::*;

const ENEMY_TRANSITION: Transition = [[0.8, 0.3], [0.2, 0.7]];
// The weather states are clear, cloudy, and rain in that order.
const WEATHER_TRANSITION: Transition<3> =
    [[0.70, 0.25, 0.10], [0.25, 0.50, 0.35], [0.05, 0.25, 0.55]];
const WEATHER_STATES: [Distribution<3>; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const ENEMY_ACTIONS: [Action; 2] = [Action::Attack, Action::Guard];

struct Combatant {
    max_hp: u8,
    attack: u8,
}

const STARTER_IDS: [u8; 2] = [0, 4];
const SLIMES: [Combatant; 5] = [
    Combatant {
        max_hp: 34,
        attack: 10,
    },
    Combatant {
        max_hp: 28,
        attack: 12,
    },
    Combatant {
        max_hp: 40,
        attack: 8,
    },
    Combatant {
        max_hp: 32,
        attack: 11,
    },
    Combatant {
        max_hp: 42,
        attack: 8,
    },
];

struct Encounter {
    enemy: Combatant,
    initial_probabilities: Distribution,
}

const ENCOUNTERS: [Encounter; 4] = [
    Encounter {
        enemy: Combatant {
            max_hp: 35,
            attack: 6,
        },
        initial_probabilities: [1.0, 0.0],
    },
    Encounter {
        enemy: Combatant {
            max_hp: 18,
            attack: 4,
        },
        initial_probabilities: [0.75, 0.25],
    },
    Encounter {
        enemy: Combatant {
            max_hp: 22,
            attack: 5,
        },
        initial_probabilities: [0.5, 0.5],
    },
    Encounter {
        enemy: Combatant {
            max_hp: 26,
            attack: 6,
        },
        initial_probabilities: [0.25, 0.75],
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Idle,
    Ongoing,
    Win,
    Loss,
    Captured,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Attack,
    Guard,
    Capture,
}

struct Battle {
    encounter: u8,
    turn_no: u32,
    player_hp: u8,
    enemy_hp: u8,
    probabilities: Distribution,
    outcome: Outcome,
}

#[derive(Serialize)]
struct Turn {
    turn_no: u32,
    encounter: u8,
    action: Action,
    enemy_action: Action,
    player_hp: u8,
    enemy_hp: u8,
    outcome: Outcome,
}

#[derive(Serialize)]
struct Snapshot<'a> {
    weather: u8,
    catches: &'a [u8],
    starters: [u8; 2],
    active_slime: u8,
    encounter: Option<u8>,
    turn_no: u32,
    player_hp: u8,
    enemy_hp: u8,
    probabilities: Distribution,
    weather_probabilities: Distribution<3>,
    outcome: Outcome,
}

#[wasm_bindgen]
pub struct Game {
    seed: u32,
    weather: u8,
    weather_probabilities: Distribution<3>,
    catches: Vec<u8>,
    active_slime: u8,
    battle: Option<Battle>,
}

#[wasm_bindgen]
impl Game {
    /// Starters are separate from wild encounters and saved captures (IDs 1 to 3).
    /// Weather IDs 0, 1, and 2 mean clear, cloudy, and rain. Unknown IDs start clear.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, weather: u8, catches: Vec<u8>) -> Self {
        let weather = if weather <= 2 { weather } else { 0 };
        let mut owned = Vec::new();
        for id in catches {
            if (1..=3).contains(&id) && !owned.contains(&id) {
                owned.push(id);
            }
        }
        Self {
            seed,
            weather,
            weather_probabilities: WEATHER_STATES[usize::from(weather)],
            catches: owned,
            active_slime: 0,
            battle: None,
        }
    }

    /// Select a starter or a captured slime between encounters.
    pub fn select_slime(&mut self, id: u8) -> bool {
        if self.battle_in_progress() || !(STARTER_IDS.contains(&id) || self.catches.contains(&id)) {
            return false;
        }
        self.active_slime = id;
        true
    }

    /// Start a fresh encounter with full HP. Encounter 0 is the Trainer.
    pub fn begin(&mut self, encounter: u8) -> bool {
        let Some(spec) = ENCOUNTERS.get(usize::from(encounter)) else {
            return false;
        };
        if self.battle_in_progress() {
            return false;
        }
        self.battle = Some(Battle {
            encounter,
            turn_no: 0,
            player_hp: SLIMES[usize::from(self.active_slime)].max_hp,
            enemy_hp: spec.enemy.max_hp,
            probabilities: spec.initial_probabilities,
            outcome: Outcome::Ongoing,
        });
        true
    }

    /// Play one turn. The recorded enemy action is its sampled intent.
    /// A defeated or captured enemy does not deal damage on that turn.
    pub fn act(&mut self, action: &str) -> String {
        let action = match action {
            "attack" => Action::Attack,
            "guard" => Action::Guard,
            "capture" => Action::Capture,
            _ => return String::new(),
        };
        let Some(battle) = self.battle.as_mut() else {
            return String::new();
        };
        if battle.outcome != Outcome::Ongoing
            || (action == Action::Capture && battle.encounter == 0)
        {
            return String::new();
        }

        let enemy = &ENCOUNTERS[usize::from(battle.encounter)].enemy;
        let player = &SLIMES[usize::from(self.active_slime)];
        battle.turn_no += 1;
        battle.probabilities = advance(ENEMY_TRANSITION, battle.probabilities);
        let (enemy_state, next_seed) = sample(battle.probabilities, self.seed);
        self.seed = next_seed;
        let enemy_action = ENEMY_ACTIONS[enemy_state];

        if action == Action::Attack {
            battle.enemy_hp = battle
                .enemy_hp
                .saturating_sub(damage(player.attack, enemy_action));
        }
        if battle.enemy_hp == 0 {
            battle.outcome = Outcome::Win;
        } else if action == Action::Capture && battle.enemy_hp <= enemy.max_hp / 2 {
            if !self.catches.contains(&battle.encounter) {
                self.catches.push(battle.encounter);
            }
            battle.outcome = Outcome::Captured;
        } else if enemy_action == Action::Attack {
            battle.player_hp = battle
                .player_hp
                .saturating_sub(damage(enemy.attack, action));
            if battle.player_hp == 0 {
                battle.outcome = Outcome::Loss;
            }
        }

        serde_json::to_string(&Turn {
            turn_no: battle.turn_no,
            encounter: battle.encounter,
            action,
            enemy_action,
            player_hp: battle.player_hp,
            enemy_hp: battle.enemy_hp,
            outcome: battle.outcome,
        })
        .expect("turn is serializable")
    }

    /// Return to exploration after the encounter reaches a terminal state.
    pub fn leave_battle(&mut self) -> bool {
        if self.battle.is_none() || self.battle_in_progress() {
            return false;
        }
        self.battle = None;
        true
    }

    pub fn snapshot(&self) -> String {
        let battle = self.battle.as_ref();
        serde_json::to_string(&Snapshot {
            weather: self.weather,
            catches: &self.catches,
            starters: STARTER_IDS,
            active_slime: self.active_slime,
            encounter: battle.map(|battle| battle.encounter),
            turn_no: battle.map_or(0, |battle| battle.turn_no),
            player_hp: battle.map_or(SLIMES[usize::from(self.active_slime)].max_hp, |battle| {
                battle.player_hp
            }),
            enemy_hp: battle.map_or(0, |battle| battle.enemy_hp),
            probabilities: battle.map_or([0.0, 0.0], |battle| battle.probabilities),
            weather_probabilities: self.weather_probabilities,
            outcome: battle.map_or(Outcome::Idle, |battle| battle.outcome),
        })
        .expect("snapshot is serializable")
    }

    /// Return the enemy chain's stationary distribution in [attack, guard] order.
    pub fn stationary_probabilities(&self) -> Vec<f64> {
        stationary(ENEMY_TRANSITION, [0.5, 0.5], 1e-12, 10_000).to_vec()
    }

    /// Advance from the current weather and retain the probabilities used for the draw.
    pub fn advance_weather(&mut self) -> u8 {
        let current = WEATHER_STATES[usize::from(self.weather)];
        self.weather_probabilities = advance(WEATHER_TRANSITION, current);
        let (weather, next_seed) = sample(self.weather_probabilities, self.seed);
        self.seed = next_seed;
        self.weather = weather as u8;
        self.weather
    }
}

impl Game {
    fn battle_in_progress(&self) -> bool {
        self.battle
            .as_ref()
            .is_some_and(|battle| battle.outcome == Outcome::Ongoing)
    }
}

fn damage(attack: u8, defense: Action) -> u8 {
    if defense == Action::Guard {
        attack.div_ceil(2)
    } else {
        attack
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLASSROOM: Transition = [[0.8, 0.3], [0.2, 0.7]];
    const REFERENCE: Transition = [[0.8, 0.6], [0.2, 0.4]];

    fn assert_distribution(actual: Distribution, expected: Distribution) {
        for (actual, expected) in actual.into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-12, "{actual} vs {expected}");
        }
    }

    #[test]
    fn advances_reference_distribution() {
        assert_distribution(advance(REFERENCE, [1.0, 0.0]), [0.8, 0.2]);
        assert_distribution(advance(REFERENCE, [0.8, 0.2]), [0.76, 0.24]);
        assert_distribution(advance(CLASSROOM, [0.8, 0.2]), [0.7, 0.3]);
    }

    #[test]
    fn reference_stationary_distribution_is_a_fixed_point() {
        let distribution = stationary(REFERENCE, [0.5, 0.5], 1e-12, 10_000);
        assert_distribution(distribution, [0.75, 0.25]);
        assert_distribution(advance(REFERENCE, distribution), distribution);

        let distribution = stationary(CLASSROOM, [0.5, 0.5], 1e-12, 10_000);
        assert_distribution(distribution, [0.6, 0.4]);
        assert_distribution(advance(CLASSROOM, distribution), distribution);
    }

    #[test]
    fn handles_absorbing_periodic_and_identity_chains() {
        assert_distribution(
            stationary([[1.0, 0.5], [0.0, 0.5]], [0.5, 0.5], 1e-12, 10_000),
            [1.0, 0.0],
        );

        assert_eq!(
            stationary([[1.0, 0.0], [0.0, 1.0]], [0.5, 0.5], 1e-12, 10_000),
            [0.5, 0.5]
        );

        assert_eq!(
            stationary([[0.0, 1.0], [1.0, 0.0]], [0.5, 0.5], 1e-12, 10_000),
            [0.5, 0.5]
        );
    }

    #[test]
    fn sampling_uses_the_distribution_and_threads_the_seed() {
        assert_eq!(sample([0.2, 0.8], 0), (1, 1_013_904_223));
        assert_eq!(sample([0.8, 0.2], 0), (0, 1_013_904_223));

        let (_, seed) = sample([0.0, 1.0], 0);
        assert_eq!(sample([1.0, 0.0], seed), (0, 1_196_435_762));
    }
}
