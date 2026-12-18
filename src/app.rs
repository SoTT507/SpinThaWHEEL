use std::collections::VecDeque;
use std::f32::consts::TAU;

use eframe::egui::{self, Color32, RichText};
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::logic::{Player, Session, Settings};
use crate::weapons::WEAPONS;
use crate::wheel;

/// Pause between two queued spins, so each result can be read.
const PAUSE_BETWEEN_SPINS: f64 = 1.0;

/// What is kept between runs: the party and the settings, not the spin results.
/// eframe writes it to %APPDATA%\Spin The Wheel\data\app.ron on close and every few seconds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct SavedState {
    players: Vec<String>,
    settings: Settings,
    spin_seconds: f32,
    instant: bool,
}

impl Default for SavedState {
    fn default() -> Self {
        SpinApp::default().snapshot()
    }
}

struct SpinAnim {
    player: usize,
    weapon: usize,
    from: f32,
    to: f32,
    start: f64,
    duration: f64,
}

pub struct SpinApp {
    session: Session,
    rotation: f32,
    anim: Option<SpinAnim>,
    /// Players waiting for their own spin, in order.
    queue: VecDeque<usize>,
    next_spin_at: f64,
    new_name: String,
    spin_seconds: f32,
    instant: bool,
    /// (player, weapon) of the last finished spin.
    last: Option<(usize, usize)>,
}

impl Default for SpinApp {
    fn default() -> Self {
        let mut session = Session::default();
        session.players.push(Player::new("Player 1"));
        session.players.push(Player::new("Player 2"));
        Self {
            session,
            rotation: 0.0,
            anim: None,
            queue: VecDeque::new(),
            next_spin_at: 0.0,
            new_name: String::new(),
            spin_seconds: 4.0,
            instant: false,
            last: None,
        }
    }
}

impl SpinApp {
    /// Starts with the players and settings saved last time, if any.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self::default();
        if let Some(saved) = cc
            .storage
            .and_then(|s| eframe::get_value::<SavedState>(s, eframe::APP_KEY))
        {
            app.restore(saved);
        }
        app
    }

    fn snapshot(&self) -> SavedState {
        SavedState {
            players: self.session.players.iter().map(|p| p.name.clone()).collect(),
            settings: self.session.settings.clone(),
            spin_seconds: self.spin_seconds,
            instant: self.instant,
        }
    }

    fn restore(&mut self, saved: SavedState) {
        self.session.players = saved.players.into_iter().map(Player::new).collect();
        self.session.settings = saved.settings;
        self.session.settings.spins_per_player = self.session.settings.spins_per_player.clamp(1, 30);
        self.spin_seconds = saved.spin_seconds.clamp(1.0, 10.0);
        self.instant = saved.instant;
        self.last = None;
    }

    fn busy(&self) -> bool {
        self.anim.is_some() || !self.queue.is_empty()
    }

    fn start_spin(&mut self, player: usize, now: f64) {
        if !self.session.can_spin(player) {
            return;
        }
        let mut rng = rand::thread_rng();
        let Some(weapon) = self.session.pick(player, &mut rng) else {
            return;
        };
        let pool = self.session.settings.pool();
        let segment = pool.iter().position(|&w| w == weapon).unwrap_or(0);
        let jitter = rng.gen_range(-0.35..0.35);
        let turns = rng.gen_range(4.0..6.5);
        let to = wheel::target_rotation(self.rotation, segment, pool.len(), jitter, turns);

        if self.instant {
            self.rotation = to.rem_euclid(TAU);
            self.finish(player, weapon);
        } else {
            self.anim = Some(SpinAnim {
                player,
                weapon,
                from: self.rotation,
                to,
                start: now,
                duration: self.spin_seconds as f64,
            });
        }
    }

    fn finish(&mut self, player: usize, weapon: usize) {
        self.session.record(player, weapon);
        self.last = Some((player, weapon));
    }

    fn tick(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);

        if let Some(a) = &self.anim {
            let t = ((now - a.start) / a.duration).clamp(0.0, 1.0) as f32;
            let eased = 1.0 - (1.0 - t).powi(3);
            self.rotation = a.from + (a.to - a.from) * eased;
            if t >= 1.0 {
                let (player, weapon, to) = (a.player, a.weapon, a.to);
                self.anim = None;
                self.rotation = to.rem_euclid(TAU);
                self.finish(player, weapon);
                self.next_spin_at = now + PAUSE_BETWEEN_SPINS;
            }
            ctx.request_repaint();
        }

        if self.anim.is_none() {
            if self.instant {
                while let Some(p) = self.queue.pop_front() {
                    self.start_spin(p, now);
                }
            } else if now >= self.next_spin_at {
                if let Some(p) = self.queue.pop_front() {
                    self.start_spin(p, now);
                }
            }
        }

        if !self.queue.is_empty() {
            ctx.request_repaint();
        }
    }

    fn spin_all(&mut self) {
        self.queue = self.session.queue_all().into();
    }

    fn add_player(&mut self) {
        let name = self.new_name.trim();
        let name = if name.is_empty() {
            format!("Player {}", self.session.players.len() + 1)
        } else {
            name.to_owned()
        };
        self.session.players.push(Player::new(name));
        self.new_name.clear();
    }

    fn players_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Players");
        let spins = self.session.settings.spins_per_player;
        let mut remove = None;
        let mut spin = None;
        for (i, p) in self.session.players.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(120.0));
                ui.label(format!("{}/{}", p.results.len().min(spins), spins));
                if ui
                    .add_enabled(p.results.len() < spins, egui::Button::new("Spin"))
                    .on_hover_text("Spin only for this player")
                    .clicked()
                {
                    spin = Some(i);
                }
                if ui.button("✖").on_hover_text("Remove player").clicked() {
                    remove = Some(i);
                }
            });
        }
        if let Some(i) = spin {
            self.queue.push_back(i);
        }
        if let Some(i) = remove {
            self.session.players.remove(i);
            self.last = None;
        }

        ui.horizontal(|ui| {
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.new_name)
                    .hint_text("New player name")
                    .desired_width(150.0),
            );
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button("➕ Add").clicked() || enter {
                self.add_player();
                edit.request_focus();
            }
        });
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.session.settings;
        ui.heading("Spins");
        ui.horizontal(|ui| {
            ui.label("Spins per player");
            ui.add(egui::DragValue::new(&mut s.spins_per_player).range(1..=30));
        });
        ui.checkbox(&mut s.no_repeat, "No repeats per player").on_hover_text(
            "A player gets every enabled weapon once before any weapon can come up again for them.",
        );
        ui.checkbox(&mut s.unique_per_round, "Different weapon for each player in a round")
            .on_hover_text(
                "In the same spin number, no two players get the same weapon (when there are enough weapons).",
            );
        ui.add_space(6.0);
        ui.label("Animation");
        ui.add_enabled(
            !self.instant,
            egui::Slider::new(&mut self.spin_seconds, 1.0..=10.0).suffix(" s"),
        );
        ui.checkbox(&mut self.instant, "Instant results (no animation)");
    }

    fn pool_ui(&mut self, ui: &mut egui::Ui) {
        let enabled = &mut self.session.settings.enabled;
        ui.heading("Weapon pool");
        ui.horizontal(|ui| {
            if ui.button("All").clicked() {
                enabled.iter_mut().for_each(|e| *e = true);
            }
            if ui.button("Melee").clicked() {
                for (e, w) in enabled.iter_mut().zip(&WEAPONS) {
                    *e = !w.ranged;
                }
            }
            if ui.button("Ranged").clicked() {
                for (e, w) in enabled.iter_mut().zip(&WEAPONS) {
                    *e = w.ranged;
                }
            }
        });
        for (e, w) in enabled.iter_mut().zip(&WEAPONS) {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 3.0, w.color);
                ui.checkbox(e, w.name);
            });
        }
        if !enabled.iter().any(|&e| e) {
            ui.colored_label(Color32::LIGHT_RED, "Enable at least one weapon.");
        }
    }

    fn results_text(&self) -> String {
        self.session
            .players
            .iter()
            .map(|p| {
                let weapons: Vec<&str> = p.results.iter().map(|&w| WEAPONS[w].name).collect();
                format!("{}: {}", p.name, weapons.join(", "))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn results_ui(&mut self, ui: &mut egui::Ui, busy: bool) {
        ui.horizontal(|ui| {
            ui.heading("Results");
            let any = self.session.players.iter().any(|p| !p.results.is_empty());
            if ui.add_enabled(!busy && any, egui::Button::new("Clear results")).clicked() {
                self.session.clear_results();
                self.last = None;
            }
            if ui.add_enabled(any, egui::Button::new("Copy as text")).clicked() {
                ui.ctx().copy_text(self.results_text());
            }
        });
        ui.separator();

        let rounds = self.session.rounds_shown();
        let spinning = self.anim.as_ref().map(|a| a.player);
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("results_grid")
                .striped(true)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    ui.strong("Player");
                    for r in 0..rounds {
                        ui.strong(format!("Spin {}", r + 1));
                    }
                    ui.end_row();

                    for (i, p) in self.session.players.iter().enumerate() {
                        if spinning == Some(i) {
                            ui.label(RichText::new(format!("▶ {}", p.name)).strong());
                        } else {
                            ui.label(&p.name);
                        }
                        for r in 0..rounds {
                            match p.results.get(r) {
                                Some(&w) => ui.label(
                                    RichText::new(format!(" {} ", WEAPONS[w].name))
                                        .color(Color32::WHITE)
                                        .background_color(WEAPONS[w].color),
                                ),
                                None => ui.weak("—"),
                            };
                        }
                        ui.end_row();
                    }
                });
        });
    }

    fn wheel_ui(&mut self, ui: &mut egui::Ui, busy: bool) {
        let players = &self.session.players;
        let spins = self.session.settings.spins_per_player;
        let pending = self.session.queue_all().len();

        let clicked = ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            let (text, enabled) = if busy {
                ("STOP", true)
            } else {
                ("SPIN ALL", pending > 0)
            };
            let button = egui::Button::new(RichText::new(text).size(24.0).strong())
                .min_size(egui::vec2(240.0, 46.0));
            let clicked = ui.add_enabled(enabled, button).clicked();

            ui.add_space(6.0);
            let status = if let Some(a) = &self.anim {
                RichText::new(format!(
                    "Spinning for {}  (spin {}/{})",
                    players[a.player].name,
                    players[a.player].results.len() + 1,
                    spins
                ))
                .size(20.0)
            } else if let Some((p, w)) = self.last.filter(|(p, _)| *p < players.len()) {
                RichText::new(format!("{} got {}!", players[p].name, WEAPONS[w].name))
                    .size(22.0)
                    .strong()
                    .color(Color32::from_rgb(255, 215, 90))
            } else if players.is_empty() {
                RichText::new("Add a player to start.").size(20.0)
            } else if pending == 0 {
                RichText::new("All spins done. Clear the results or raise the spins per player.")
                    .size(18.0)
            } else {
                RichText::new(format!("{pending} spin(s) to go. Each player spins their own wheel."))
                    .size(18.0)
            };
            ui.label(status);

            let hub = match (&self.anim, self.last) {
                (Some(a), _) => players[a.player].name.clone(),
                (None, Some((p, _))) if p < players.len() => players[p].name.clone(),
                _ => "SPIN".to_owned(),
            };
            let size = ui.available_size();
            let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
            let pool = self.session.settings.pool();
            let highlight = self.anim.is_none() && self.last.is_some();
            wheel::paint(ui.painter(), rect, self.rotation, &pool, highlight, &hub);
            let wheel_clicked = !busy && pending > 0 && response.on_hover_text("Click to spin").clicked();
            clicked || wheel_clicked
        })
        .inner;

        if clicked && busy {
            self.queue.clear();
        } else if clicked {
            self.spin_all();
        }
    }
}

impl eframe::App for SpinApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.snapshot());
    }

    /// Save often, so a crash or a killed process loses at most a few seconds of changes.
    fn auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick(ctx);
        let busy = self.busy();

        egui::SidePanel::left("setup")
            .resizable(true)
            .default_width(310.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        self.players_ui(ui);
                        ui.separator();
                        self.settings_ui(ui);
                        ui.separator();
                        self.pool_ui(ui);
                    });
                });
            });

        egui::TopBottomPanel::bottom("results")
            .resizable(true)
            .default_height(220.0)
            .show(ctx, |ui| self.results_ui(ui, busy));

        egui::CentralPanel::default().show(ctx, |ui| self.wheel_ui(ui, busy));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// In-memory stand-in for eframe's file storage.
    #[derive(Default)]
    struct MemStorage(HashMap<String, String>);

    impl eframe::Storage for MemStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.to_owned(), value);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn players_and_settings_survive_save_and_load() {
        let mut app = SpinApp::default();
        app.session.players = vec![Player::new("Nergigante Fan"), Player::new("Palico")];
        app.session.players[0].results.push(3);
        app.session.settings.spins_per_player = 4;
        app.session.settings.unique_per_round = true;
        app.session.settings.enabled[12] = false;
        app.spin_seconds = 2.5;
        app.instant = true;

        let mut storage = MemStorage::default();
        eframe::App::save(&mut app, &mut storage);
        let loaded: SavedState = eframe::get_value(&storage, eframe::APP_KEY).expect("saved state");

        let mut restored = SpinApp::default();
        restored.restore(loaded);
        assert_eq!(restored.snapshot(), app.snapshot());
        // Results are not kept between runs.
        assert!(restored.session.players.iter().all(|p| p.results.is_empty()));
    }

    #[test]
    fn a_partial_save_fills_in_defaults() {
        let mut storage = MemStorage::default();
        eframe::Storage::set_string(&mut storage, eframe::APP_KEY, r#"(players: ["Solo"])"#.to_owned());
        let loaded: SavedState = eframe::get_value(&storage, eframe::APP_KEY).expect("parses");
        assert_eq!(loaded.players, vec!["Solo".to_owned()]);
        assert_eq!(loaded.settings, Settings::default());
    }
}
