use macroquad::prelude::*;

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::garage::DellModel;
use crate::save::SaveData;
use crate::settings::Settings;
use crate::ui::{
    draw_rectangle_rounded, draw_rectangle_rounded_lines, plate, UiManager, INK, PAPER,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum UpgradeCategory {
    ThrowPower,
    ThrowSpeed,
    SpinControl,
    Bounce,
    CriticalImpact,
    ChargeEfficiency,
    ComboMultiplier,
    Accuracy,
    SpecialThrows,
    AutoThrower,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum AchievementCategory {
    Throwing,
    Distance,
    Score,
    Collection,
    Secrets,
    Installation,
    Repair,
    Defense,
    Misc,
}

#[derive(Clone, Debug)]
pub struct Upgrade {
    pub category: UpgradeCategory,
    pub name: &'static str,
    pub description: &'static str,
    pub max_level: u32,
    pub base_cost: u64,
    pub cost_multiplier: f32,
    pub effect_per_level: f32,
    pub icon: &'static str,
}

impl Upgrade {
    pub fn all() -> Vec<Upgrade> {
        vec![
            // ThrowPower is gone on purpose: extra force warped distance/score records.
            // the enum variant stays so older saves with a level still load.
            Upgrade {
                category: UpgradeCategory::ThrowSpeed,
                name: "Throw Speed",
                description: "Faster charge rate and release",
                max_level: 8,
                base_cost: 150,
                cost_multiplier: 1.6,
                effect_per_level: 0.15,
                icon: "⚡",
            },
            Upgrade {
                category: UpgradeCategory::SpinControl,
                name: "Spin Control",
                description: "Better angular velocity control",
                max_level: 6,
                base_cost: 200,
                cost_multiplier: 1.7,
                effect_per_level: 0.2,
                icon: "🔄",
            },
            Upgrade {
                category: UpgradeCategory::Bounce,
                name: "Bounce Enhancement",
                description: "Higher and more consistent bounces",
                max_level: 8,
                base_cost: 250,
                cost_multiplier: 1.5,
                effect_per_level: 0.1,
                icon: "U",
            },
            Upgrade {
                category: UpgradeCategory::CriticalImpact,
                name: "Critical Impact",
                description: "Increase critical hit chance and damage",
                max_level: 5,
                base_cost: 500,
                cost_multiplier: 2.0,
                effect_per_level: 0.25,
                icon: "!",
            },
            Upgrade {
                category: UpgradeCategory::ChargeEfficiency,
                name: "Charge Efficiency",
                description: "Get more power from less charge time",
                max_level: 6,
                base_cost: 300,
                cost_multiplier: 1.6,
                effect_per_level: 0.1,
                icon: "⚙️",
            },
            Upgrade {
                category: UpgradeCategory::ComboMultiplier,
                name: "Combo Mastery",
                description: "Higher combo score multipliers",
                max_level: 5,
                base_cost: 400,
                cost_multiplier: 1.8,
                effect_per_level: 0.15,
                icon: "X",
            },
            Upgrade {
                category: UpgradeCategory::Accuracy,
                name: "Precision Aim",
                description: "Tighter aim line and angle snap",
                max_level: 4,
                base_cost: 350,
                cost_multiplier: 1.7,
                effect_per_level: 0.2,
                icon: "🎯",
            },
            Upgrade {
                category: UpgradeCategory::SpecialThrows,
                name: "Special Throws",
                description: "Unlock alternative throw types",
                max_level: 3,
                base_cost: 1000,
                cost_multiplier: 2.5,
                effect_per_level: 1.0,
                icon: "*",
            },
            Upgrade {
                category: UpgradeCategory::AutoThrower,
                name: "Auto Thrower",
                description: "Automatically throw at intervals",
                max_level: 5,
                base_cost: 800,
                cost_multiplier: 2.0,
                effect_per_level: 0.5,
                icon: "M",
            },
        ]
    }

    pub fn cost_at_level(&self, level: u32) -> u64 {
        (self.base_cost as f32 * self.cost_multiplier.powi(level as i32)) as u64
    }

    pub fn effect_at_level(&self, level: u32) -> f32 {
        self.effect_per_level * level as f32
    }
}

#[derive(Clone, Debug)]
pub struct Achievement {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: AchievementCategory,
    pub requirement: f32,
    pub reward: u64,
    pub icon: &'static str,
    pub hidden: bool,
}

impl Achievement {
    pub fn all() -> Vec<Achievement> {
        vec![
            Achievement {
                id: "first_throw",
                name: "First Flight",
                description: "Make your first throw",
                category: AchievementCategory::Throwing,
                requirement: 1.0,
                reward: 50,
                icon: "1",
                hidden: false,
            },
            Achievement {
                id: "throw_100",
                name: "Centurion",
                description: "Make 100 throws",
                category: AchievementCategory::Throwing,
                requirement: 100.0,
                reward: 200,
                icon: "C",
                hidden: false,
            },
            Achievement {
                id: "throw_1000",
                name: "Throwing Machine",
                description: "Make 1000 throws",
                category: AchievementCategory::Throwing,
                requirement: 1000.0,
                reward: 1000,
                icon: "M",
                hidden: false,
            },
            Achievement {
                id: "distance_100",
                name: "Going Places",
                description: "Throw 100m in a single throw",
                category: AchievementCategory::Distance,
                requirement: 100.0,
                reward: 300,
                icon: "D",
                hidden: false,
            },
            Achievement {
                id: "distance_500",
                name: "Long Haul",
                description: "Throw 500m in a single throw",
                category: AchievementCategory::Distance,
                requirement: 500.0,
                reward: 1000,
                icon: "D",
                hidden: false,
            },
            Achievement {
                id: "distance_1000",
                name: "Orbital",
                description: "Throw 1000m in a single throw",
                category: AchievementCategory::Distance,
                requirement: 1000.0,
                reward: 2500,
                icon: "O",
                hidden: true,
            },
            Achievement {
                id: "score_10000",
                name: "High Scorer",
                description: "Score 10,000 in a single throw",
                category: AchievementCategory::Score,
                requirement: 10000.0,
                reward: 500,
                icon: "$",
                hidden: false,
            },
            Achievement {
                // stable legacy id from before the score economy was audited
                id: "score_100000",
                name: "Score Attack",
                description: "Score 25,000 in a single throw",
                category: AchievementCategory::Score,
                requirement: 25000.0,
                reward: 2000,
                icon: "$",
                hidden: true,
            },
            Achievement {
                id: "combo_10",
                name: "Combo Starter",
                description: "Reach a 10x combo",
                category: AchievementCategory::Throwing,
                requirement: 10.0,
                reward: 300,
                icon: "X",
                hidden: false,
            },
            Achievement {
                id: "combo_50",
                name: "Combo Master",
                description: "Reach a 50x combo",
                category: AchievementCategory::Throwing,
                requirement: 50.0,
                reward: 1500,
                icon: "X",
                hidden: true,
            },
            Achievement {
                id: "critical_10",
                name: "Crit Collector",
                description: "Land 10 critical hits",
                category: AchievementCategory::Throwing,
                requirement: 10.0,
                reward: 400,
                icon: "!",
                hidden: false,
            },
            Achievement {
                id: "perfect_5",
                name: "Perfectionist",
                description: "Land 5 perfect throws",
                category: AchievementCategory::Throwing,
                requirement: 5.0,
                reward: 1000,
                icon: "*",
                hidden: true,
            },
            Achievement {
                id: "not_the_os",
                name: "It's not the OS",
                description: "Finish the Haliade hardware recovery",
                category: AchievementCategory::Installation,
                requirement: 1.0,
                reward: 3000,
                icon: "OK",
                hidden: false,
            },
            Achievement {
                id: "install_complete",
                name: "Haliade Installed",
                description: "Complete the Haliade installation",
                category: AchievementCategory::Installation,
                requirement: 1.0,
                reward: 3000,
                icon: "CD",
                hidden: false,
            },
            Achievement {
                id: "collect_all_dells",
                name: "Dell Collector",
                description: "Unlock all Dell models",
                category: AchievementCategory::Collection,
                requirement: DellModel::all().len() as f32,
                reward: 5000,
                icon: "D",
                hidden: true,
            },
            Achievement {
                id: "max_upgrades",
                name: "Fully Loaded",
                description: "Max out all upgrades",
                category: AchievementCategory::Collection,
                requirement: 9.0,
                reward: 10000,
                icon: "U",
                hidden: true,
            },
            Achievement {
                id: "defense_wave_1",
                name: "Hold the Door",
                description: "Survive the first Dell Defense wave",
                category: AchievementCategory::Defense,
                requirement: 1.0,
                reward: 500,
                icon: "H",
                hidden: false,
            },
            Achievement {
                id: "defense_wave_10",
                name: "Closet Keeper",
                description: "Survive wave 10 of Dell Defense",
                category: AchievementCategory::Defense,
                requirement: 10.0,
                reward: 3000,
                icon: "H",
                hidden: true,
            },
            Achievement {
                id: "defense_kills_500",
                name: "Scrapyard Shift",
                description: "Scrap 500 Dells in Dell Defense",
                category: AchievementCategory::Defense,
                requirement: 500.0,
                reward: 4000,
                icon: "K",
                hidden: true,
            },
            Achievement {
                id: "first_repair",
                name: "Back in Business",
                description: "Repair your first Dell",
                category: AchievementCategory::Repair,
                requirement: 1.0,
                reward: 500,
                icon: "R",
                hidden: false,
            },
            Achievement {
                id: "repairs_50",
                name: "Shift Veteran",
                description: "Repair 50 Dells",
                category: AchievementCategory::Repair,
                requirement: 50.0,
                reward: 5000,
                icon: "R",
                hidden: true,
            },
            Achievement {
                id: "discard_10",
                name: "Beyond Economical Repair",
                description: "Throw away 10 irreparable Dells",
                category: AchievementCategory::Repair,
                requirement: 10.0,
                reward: 3000,
                icon: "T",
                hidden: true,
            },
            Achievement {
                id: "streak_10",
                name: "Unstoppable Technician",
                description: "Repair 10 Dells in a row",
                category: AchievementCategory::Repair,
                requirement: 10.0,
                reward: 4000,
                icon: "S",
                hidden: true,
            },
            Achievement {
                id: "diagnosed_25",
                name: "Diagnostics Enjoyer",
                description: "Correctly diagnose 25 faults",
                category: AchievementCategory::Repair,
                requirement: 25.0,
                reward: 2000,
                icon: "D",
                hidden: false,
            },
            Achievement {
                id: "visnux_tree",
                name: "Tree",
                description: "ITS NOT ARCH WITH A DIFFERENT OS-RELEASE!!1!11!!1!1!1!1",
                category: AchievementCategory::Secrets,
                requirement: 1.0,
                reward: 2500,
                icon: "T",
                hidden: true,
            },
            Achievement {
                id: "secret_dell",
                name: "???",
                description: "Discover the secret Dell",
                category: AchievementCategory::Secrets,
                requirement: 1.0,
                reward: 5000,
                icon: "?",
                hidden: true,
            },
        ]
    }
}

pub struct Progression {
    pub currency: u64,
    pub upgrades: HashMap<UpgradeCategory, u32>,
    pub achievements: HashMap<String, AchievementProgress>,
    pub statistics: Statistics,
    pub achievement_list: Vec<Achievement>,
    pub show_upgrades: bool,
    pub show_achievements: bool,
    pub show_statistics: bool,
    pub scroll_offset: f32,
    pub save_data: SaveData,
    // achievements unlocked this session, waiting for the UI notification
    pub pending_unlocks: std::collections::VecDeque<Achievement>,
}

#[derive(Clone, Debug)]
pub struct AchievementProgress {
    pub unlocked: bool,
    pub progress: f32,
    pub unlocked_at: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct Statistics {
    pub total_playtime: f64,
    pub total_throws: u64,
    pub best_distance: f32,
    pub best_score: u64,
    pub highest_combo: u32,
    pub critical_hits: u64,
    pub perfect_throws: u64,
    pub visnux_coins: u64,
    pub machines_repaired: u64,
    pub machines_discarded: u64,
    pub faults_diagnosed: u64,
    pub parts_consumed: u64,
    pub repair_streak: u32,
    pub best_repair_streak: u32,
    pub total_repair_seconds: f64,
    pub defense_best_wave: u64,
    pub defense_kills: u64,
    pub defense_placed: u64,
    pub defense_upgrades: u64,
    pub bolts_collected: u64,
    pub bolts_spent: u64,
    pub bosses_defeated: u32,
    pub enemies_destroyed: u64,
    pub damage_dealt: f64,
}

fn records_ui_scale() -> f32 {
    (screen_height() / 720.0).clamp(1.0, 2.6)
}

fn records_toggle_rect(panel_w: f32, panel_h: f32) -> Rect {
    let sc = records_ui_scale();
    let bw = 160.0 * sc;
    let bh = 44.0 * sc;
    let pad = 14.0 * sc;
    let gap = 10.0 * sc;
    let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
    Rect::new(
        center.x - panel_w / 2.0 + panel_w - pad - bw * 2.0 - gap,
        center.y - panel_h / 2.0 + pad,
        bw,
        bh,
    )
}

fn records_back_rect(panel_w: f32, panel_h: f32) -> Rect {
    let sc = records_ui_scale();
    let bw = 160.0 * sc;
    let bh = 44.0 * sc;
    let pad = 14.0 * sc;
    let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
    Rect::new(
        center.x - panel_w / 2.0 + panel_w - pad - bw,
        center.y - panel_h / 2.0 + pad,
        bw,
        bh,
    )
}

fn draw_records_toggle(ui: &UiManager, panel_w: f32, panel_h: f32, label: &str) {
    let sc = records_ui_scale();
    let fs = (18.0 * sc) as u16;
    let rect = records_toggle_rect(panel_w, panel_h);
    let hovered = rect.contains(mouse_pos());
    plate(rect, 10.0 * sc, if hovered { PAPER } else { INK }, 3.0);
    let dims = measure_text(label, ui.font("condensed-bold"), fs, 1.0);
    draw_text_ex(
        label,
        rect.center().x - dims.width / 2.0,
        rect.center().y + 6.0 * sc,
        TextParams {
            font: ui.font("condensed-bold"),
            font_size: fs,
            color: if hovered { INK } else { PAPER },
            ..Default::default()
        },
    );
    let back = records_back_rect(panel_w, panel_h);
    let hovered = back.contains(mouse_pos());
    plate(back, 10.0 * sc, if hovered { PAPER } else { INK }, 3.0);
    let dims = measure_text("Back", ui.font("condensed-bold"), fs, 1.0);
    draw_text_ex(
        "Back",
        back.center().x - dims.width / 2.0,
        back.center().y + 6.0 * sc,
        TextParams {
            font: ui.font("condensed-bold"),
            font_size: fs,
            color: if hovered { INK } else { PAPER },
            ..Default::default()
        },
    );
}

impl Progression {
    pub fn new() -> Self {
        let achievements = Achievement::all();
        let mut achievement_map = HashMap::new();
        for ach in &achievements {
            achievement_map.insert(
                ach.id.to_string(),
                AchievementProgress {
                    unlocked: false,
                    progress: 0.0,
                    unlocked_at: None,
                },
            );
        }

        Self {
            currency: 0,
            upgrades: HashMap::new(),
            achievements: achievement_map,
            statistics: Statistics::default(),
            achievement_list: achievements,
            show_upgrades: false,
            show_achievements: false,
            show_statistics: false,
            scroll_offset: 0.0,
            save_data: SaveData::default(),
            pending_unlocks: std::collections::VecDeque::new(),
        }
    }

    pub fn currency(&self) -> u64 {
        self.currency
    }

    pub fn add_currency(&mut self, amount: u64) {
        self.currency = self.currency.saturating_add(amount);
        self.statistics.bolts_collected = self.statistics.bolts_collected.saturating_add(amount);
        // keep the persisted copy in step or earnings evaporate on exit. again.
        self.save_data.add_currency(amount);
        self.save_data.currency = self.currency;
    }

    pub fn spend_currency(&mut self, amount: u64) -> bool {
        if self.currency >= amount {
            self.currency -= amount;
            self.statistics.bolts_spent = self.statistics.bolts_spent.saturating_add(amount);
            let _ = self.save_data.spend_currency(amount);
            self.save_data.currency = self.currency;
            true
        } else {
            false
        }
    }

    pub fn get_upgrade_level(&self, category: UpgradeCategory) -> u32 {
        *self.upgrades.get(&category).unwrap_or(&0)
    }

    pub fn can_afford_upgrade(&self, category: UpgradeCategory) -> bool {
        let Some(upgrade) = Upgrade::all().into_iter().find(|u| u.category == category) else {
            return false;
        };
        let level = self.get_upgrade_level(category);
        if level >= upgrade.max_level {
            return false;
        }
        self.currency >= upgrade.cost_at_level(level)
    }

    pub fn buy_upgrade(&mut self, category: UpgradeCategory, audio: &mut AudioManager) -> bool {
        let Some(upgrade) = Upgrade::all().into_iter().find(|u| u.category == category) else {
            return false;
        };
        let level = self.get_upgrade_level(category);
        if level >= upgrade.max_level {
            return false;
        }
        let cost = upgrade.cost_at_level(level);
        if self.spend_currency(cost) {
            *self.upgrades.entry(category).or_insert(0) += 1;
            audio.play_sound("upgrade");
            true
        } else {
            false
        }
    }

    pub fn get_charge_rate_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::ThrowSpeed)
    }

    pub fn get_spin_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::SpinControl)
    }

    pub fn get_bounce_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::Bounce)
    }

    pub fn get_critical_chance(&self) -> f32 {
        0.05 + self.get_effect(UpgradeCategory::CriticalImpact)
    }

    pub fn get_critical_damage_multiplier(&self) -> f32 {
        2.0 + self.get_effect(UpgradeCategory::CriticalImpact)
    }

    pub fn get_charge_efficiency(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::ChargeEfficiency)
    }

    pub fn get_combo_multiplier(&self) -> f32 {
        1.0 + self.get_effect(UpgradeCategory::ComboMultiplier)
    }

    pub fn get_accuracy_bonus(&self) -> f32 {
        self.get_effect(UpgradeCategory::Accuracy)
    }

    pub fn has_special_throws(&self) -> bool {
        self.get_upgrade_level(UpgradeCategory::SpecialThrows) > 0
    }

    pub fn get_auto_throw_interval(&self) -> f32 {
        let level = self.get_upgrade_level(UpgradeCategory::AutoThrower);
        if level == 0 {
            0.0
        } else {
            3.0 - level as f32 * 0.5
        }
    }

    fn get_effect(&self, category: UpgradeCategory) -> f32 {
        // removed categories (Throw Power) read as zero instead of panicking on old saves
        Upgrade::all()
            .into_iter()
            .find(|u| u.category == category)
            .map(|u| u.effect_at_level(self.get_upgrade_level(category)))
            .unwrap_or(0.0)
    }

    pub fn record_throw(&mut self, distance: f32, score: u64, combo: u32, throw_type: &str) {
        self.statistics.total_throws += 1;
        if distance > self.statistics.best_distance {
            self.statistics.best_distance = distance;
        }
        if score > self.statistics.best_score {
            self.statistics.best_score = score;
        }
        if combo > self.statistics.highest_combo {
            self.statistics.highest_combo = combo;
        }
        self.save_data
            .record_throw(distance, score, combo, throw_type);
    }

    pub fn record_critical(&mut self) {
        self.statistics.critical_hits += 1;
        self.save_data.record_critical();
    }

    pub fn record_perfect_throw(&mut self) {
        self.statistics.perfect_throws += 1;
        self.save_data.record_perfect_throw();
    }

    pub fn update_achievement_progress(
        &mut self,
        id: &str,
        progress: f32,
        audio: &mut AudioManager,
    ) {
        if let Some(ach) = self.achievements.get_mut(id) {
            let was_unlocked = ach.unlocked;
            ach.progress = progress.clamp(0.0, 1.0);
            if ach.progress >= 1.0 && !was_unlocked {
                ach.unlocked = true;
                ach.unlocked_at = Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                );
                if let Some(def) = self.achievement_list.iter().find(|a| a.id == id).cloned() {
                    self.add_currency(def.reward);
                    if id == "visnux_tree"
                        && !self
                            .save_data
                            .cosmetics
                            .contains(&crate::game::garage::Cosmetic::VisnuxTree)
                    {
                        self.save_data
                            .cosmetics
                            .push(crate::game::garage::Cosmetic::VisnuxTree);
                    }
                    audio.play_sound("achievement_unlock");
                    // the UI shows a Steam-style notification for this unlock
                    self.pending_unlocks.push_back(def);
                }
            }
        }
    }

    // single entry point: recompute every achievement condition from live
    // progression data and unlock anything that just reached its requirement
    pub fn evaluate_achievement_conditions(&mut self, audio: &mut AudioManager) {
        // the tree skin is the reward for the tree coin. old saves that already
        // hold the coin achievement get the skin granted here, exactly once.
        if self
            .achievements
            .get("visnux_tree")
            .map(|a| a.unlocked)
            .unwrap_or(false)
            && !self
                .save_data
                .cosmetics
                .contains(&crate::game::garage::Cosmetic::VisnuxTree)
        {
            self.save_data
                .cosmetics
                .push(crate::game::garage::Cosmetic::VisnuxTree);
        }
        let list: Vec<(&'static str, f32)> = self
            .achievement_list
            .iter()
            .map(|a| (a.id, self.computed_progress(a)))
            .collect();
        for (id, progress) in list {
            self.update_achievement_progress(id, progress, audio);
        }
    }

    fn computed_progress(&self, ach: &Achievement) -> f32 {
        let sd = &self.save_data;
        match ach.id {
            "first_throw" => (sd.total_throws as f32).min(1.0),
            "throw_100" => (sd.total_throws as f32 / 100.0).min(1.0),
            "throw_1000" => (sd.total_throws as f32 / 1000.0).min(1.0),
            // best_distance is stored in horizontal pixels; requirements are metres
            "distance_100" | "distance_500" | "distance_1000" => {
                (sd.best_distance / crate::physics::PX_PER_METER / ach.requirement).clamp(0.0, 1.0)
            }
            "score_10000" => (sd.best_score as f32 / ach.requirement).min(1.0),
            "score_100000" => (sd.best_score as f32 / ach.requirement).min(1.0),
            "combo_10" => (sd.highest_combo as f32 / ach.requirement).min(1.0),
            "combo_50" => (sd.highest_combo as f32 / ach.requirement).min(1.0),
            "critical_10" => (sd.statistics.critical_hits as f32 / ach.requirement).min(1.0),
            "perfect_5" => (sd.statistics.perfect_throws as f32 / ach.requirement).min(1.0),
            "visnux_tree" => (sd.statistics.visnux_coins as f32 / ach.requirement).min(1.0),
            "first_repair" => (sd.statistics.machines_repaired as f32).min(1.0),
            "repairs_50" => (sd.statistics.machines_repaired as f32 / ach.requirement).min(1.0),
            "discard_10" => (sd.statistics.machines_discarded as f32 / ach.requirement).min(1.0),
            "streak_10" => (sd.statistics.best_repair_streak as f32 / ach.requirement).min(1.0),
            "diagnosed_25" => (sd.statistics.faults_diagnosed as f32 / ach.requirement).min(1.0),
            "defense_wave_1" => (sd.statistics.defense_best_wave as f32).min(1.0),
            "defense_wave_10" => {
                (sd.statistics.defense_best_wave as f32 / ach.requirement).min(1.0)
            }
            "defense_kills_500" => (sd.statistics.defense_kills as f32 / ach.requirement).min(1.0),
            // genuine completions only: skipping sets installation_complete
            // without touching the counter, and must never unlock these
            "not_the_os" | "install_complete" => {
                if sd.installations_completed >= 1 {
                    1.0
                } else {
                    0.0
                }
            }
            "collect_all_dells" => {
                let total = DellModel::all().len() as f32;
                (sd.unlocked_dells.len() as f32 / total).clamp(0.0, 1.0)
            }
            "max_upgrades" => {
                let total = Upgrade::all().len() as f32;
                let maxed = Upgrade::all()
                    .iter()
                    .filter(|u| self.get_upgrade_level(u.category) >= u.max_level)
                    .count() as f32;
                (maxed / total).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    // pure clamp: scroll range is derived from real content vs viewport
    fn clamp_records_scroll(offset: f32, content_h: f32, viewport_h: f32) -> f32 {
        let max = (content_h - viewport_h).max(0.0);
        offset.clamp(0.0, max)
    }

    // height of the achievements list exactly as draw_achievements lays it out
    fn achievements_content_height(&self, sc: f32) -> f32 {
        let categories: Vec<_> = self.achievement_list.iter().map(|a| a.category).collect();
        let mut seen = std::collections::HashSet::new();
        let unique: Vec<_> = categories.into_iter().filter(|c| seen.insert(*c)).collect();
        let mut h = 0.0;
        for category in unique {
            h += 25.0 * sc; // category header
            for ach in &self.achievement_list {
                if ach.category != category {
                    continue;
                }
                if ach.hidden
                    && !self
                        .achievements
                        .get(ach.id)
                        .map(|p| p.unlocked)
                        .unwrap_or(false)
                {
                    continue;
                }
                h += 60.0; // entry row + gap
            }
            h += 10.0; // category gap
        }
        h
    }

    // the statistics rows, single source of truth for draw + scroll bounds
    fn statistics_rows(&self) -> Vec<(&'static str, String)> {
        vec![
            (
                "Total Playtime",
                format!("{:.1}h", self.statistics.total_playtime / 3600.0),
            ),
            ("Total Throws", self.statistics.total_throws.to_string()),
            (
                "Best Distance",
                format!("{:.1}m", self.statistics.best_distance / 10.0),
            ),
            ("Best Score", self.statistics.best_score.to_string()),
            (
                "Highest Combo",
                format!("x{}", self.statistics.highest_combo),
            ),
            ("Critical Hits", self.statistics.critical_hits.to_string()),
            ("Perfect Throws", self.statistics.perfect_throws.to_string()),
            (
                "Bolts Collected",
                self.statistics.bolts_collected.to_string(),
            ),
            ("Bolts Spent", self.statistics.bolts_spent.to_string()),
            (
                "Enemies Destroyed",
                self.statistics.enemies_destroyed.to_string(),
            ),
            (
                "Dells Repaired",
                self.statistics.machines_repaired.to_string(),
            ),
            (
                "Dells Discarded",
                self.statistics.machines_discarded.to_string(),
            ),
            (
                "Best Repair Streak",
                self.statistics.best_repair_streak.to_string(),
            ),
            (
                "Faults Diagnosed",
                self.statistics.faults_diagnosed.to_string(),
            ),
            ("Parts Used", self.statistics.parts_consumed.to_string()),
            (
                "Best Defense Wave",
                self.statistics.defense_best_wave.to_string(),
            ),
            ("Defense Kills", self.statistics.defense_kills.to_string()),
            (
                "Defenses Placed",
                self.statistics.defense_placed.to_string(),
            ),
            (
                "Damage Dealt",
                format!("{:.0}", self.statistics.damage_dealt),
            ),
        ]
    }

    fn handle_records_scroll(&mut self, dt: f32, content_h: f32, panel_h: f32, top_pad: f32) {
        // viewport runs from the list top to 16px above the panel bottom
        let viewport_h = panel_h - top_pad - 16.0;
        let wheel = mouse_wheel();
        if wheel.1 != 0.0 {
            self.scroll_offset -= wheel.1 * 40.0;
        }
        if is_key_down(KeyCode::Up) {
            self.scroll_offset -= 500.0 * dt;
        }
        if is_key_down(KeyCode::Down) {
            self.scroll_offset += 500.0 * dt;
        }
        self.scroll_offset = Self::clamp_records_scroll(self.scroll_offset, content_h, viewport_h);
    }

    pub fn update_achievements(&mut self, dt: f32, settings: &Settings) {
        let sc = records_ui_scale();
        let panel_w = (800.0 * sc).min(screen_width() - 24.0);
        let panel_h = (650.0 * sc).min(screen_height() - 24.0);
        let rect = records_toggle_rect(panel_w, panel_h);
        if rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
            self.show_statistics = true;
            self.scroll_offset = 0.0;
            return;
        }
        let back = records_back_rect(panel_w, panel_h);
        if back.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
            self.show_achievements = false;
            return;
        }
        self.handle_records_scroll(
            dt,
            self.achievements_content_height(sc),
            panel_h,
            105.0 * sc,
        );
        if settings.controls.menu_key.pressed() {
            self.show_achievements = false;
        }
    }

    pub fn should_return_from_achievements(&self) -> bool {
        !self.show_achievements
    }

    pub fn update_statistics(&mut self, dt: f32, settings: &Settings) {
        let sc = records_ui_scale();
        let panel_w = (600.0 * sc).min(screen_width() - 24.0);
        let panel_h = (650.0 * sc).min(screen_height() - 24.0);
        let rect = records_toggle_rect(panel_w, panel_h);
        if rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
            self.show_achievements = true;
            self.scroll_offset = 0.0;
            return;
        }
        let back = records_back_rect(panel_w, panel_h);
        if back.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
            self.show_statistics = false;
            return;
        }
        let content_h = self.statistics_rows().len() as f32 * 40.0 * sc;
        self.handle_records_scroll(dt, content_h, panel_h, 100.0 * sc);
        if settings.controls.menu_key.pressed() {
            self.show_statistics = false;
        }
    }

    pub fn should_return_from_statistics(&self) -> bool {
        !self.show_statistics
    }

    pub fn draw_achievements(&self, _assets: &AssetManager, ui: &UiManager) {
        let sc = (screen_height() / 720.0).clamp(1.0, 2.6);
        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
        let panel_w = (800.0 * sc).min(screen_width() - 24.0);
        let panel_h = (650.0 * sc).min(screen_height() - 24.0);
        let x = center.x - panel_w / 2.0;
        let y = center.y - panel_h / 2.0;

        draw_rectangle_rounded(
            Rect::new(x, y, panel_w, panel_h),
            0.05,
            16,
            ui.theme.surface,
        );
        draw_rectangle_rounded_lines(
            Rect::new(x, y, panel_w, panel_h),
            0.05,
            16,
            2.0,
            ui.theme.border,
        );

        let title = "ACHIEVEMENTS";
        draw_text_ex(
            title,
            x + 30.0 * sc,
            y + 50.0 * sc,
            TextParams {
                font: ui.font("bold"),
                font_size: (32.0 * sc) as u16,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        draw_records_toggle(ui, panel_w, panel_h, "Statistics");

        let unlocked_count = self.achievements.values().filter(|a| a.unlocked).count();
        let total_count = self.achievements.len();
        let progress_text = format!("{}/{} UNLOCKED", unlocked_count, total_count);
        draw_text_ex(
            &progress_text,
            x + 30.0 * sc,
            y + 82.0 * sc,
            TextParams {
                font: ui.font("regular"),
                font_size: (16.0 * sc) as u16,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );

        let categories: Vec<_> = self.achievement_list.iter().map(|a| a.category).collect();
        let mut seen = std::collections::HashSet::new();
        let unique_categories: Vec<_> =
            categories.into_iter().filter(|c| seen.insert(*c)).collect();

        let clip_top = y + 105.0 * sc;
        let clip_bottom = y + panel_h - 16.0 * sc;
        let mut draw_y = clip_top - self.scroll_offset;
        for category in unique_categories {
            // skip categories whose entries are all hidden/locked
            let has_visible = self.achievement_list.iter().any(|a| {
                a.category == category
                    && !(a.hidden
                        && !self
                            .achievements
                            .get(a.id)
                            .map(|p| p.unlocked)
                            .unwrap_or(false))
            });
            if !has_visible {
                continue;
            }
            let cat_name = format!("{:?}", category).to_uppercase();
            if draw_y + 20.0 * sc >= clip_top && draw_y <= clip_bottom {
                draw_text_ex(
                    &cat_name,
                    x + 30.0 * sc,
                    draw_y,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: (16.0 * sc) as u16,
                        color: ui.theme.primary,
                        ..Default::default()
                    },
                );
            }
            draw_y += 25.0 * sc;

            for ach in &self.achievement_list {
                if ach.category != category {
                    continue;
                }
                if ach.hidden
                    && !self
                        .achievements
                        .get(ach.id)
                        .map(|p| p.unlocked)
                        .unwrap_or(false)
                {
                    continue;
                }

                // cull rows outside the scroll viewport, but keep laying out.
                // a row whose top crossed the header line is skipped whole:
                // no scissor rect in this immediate-mode ui, so no overlap.
                if draw_y < clip_top || draw_y > clip_bottom {
                    draw_y += 60.0 * sc;
                    continue;
                }

                let progress = self.achievements.get(ach.id).cloned().unwrap_or_default();
                let unlocked = progress.unlocked;

                let bg_color = if unlocked {
                    ui.theme.success
                } else {
                    ui.theme.surface
                };
                draw_rectangle_rounded(
                    Rect::new(x + 30.0 * sc, draw_y, panel_w - 60.0 * sc, 55.0 * sc),
                    0.2,
                    10,
                    bg_color,
                );
                draw_rectangle_rounded_lines(
                    Rect::new(x + 30.0 * sc, draw_y, panel_w - 60.0 * sc, 55.0 * sc),
                    0.2,
                    10,
                    1.0,
                    if unlocked {
                        ui.theme.success
                    } else {
                        ui.theme.border
                    },
                );

                let icon_color = if unlocked {
                    ui.theme.text_primary
                } else {
                    ui.theme.text_disabled
                };
                draw_text_ex(
                    ach.icon,
                    x + 40.0 * sc,
                    draw_y + 30.0 * sc,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: (24.0 * sc) as u16,
                        color: icon_color,
                        ..Default::default()
                    },
                );

                let name_color = if unlocked {
                    INK
                } else {
                    ui.theme.text_secondary
                };
                draw_text_ex(
                    ach.name,
                    x + 80.0 * sc,
                    draw_y + 22.0 * sc,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: (16.0 * sc) as u16,
                        color: name_color,
                        ..Default::default()
                    },
                );

                let desc_color = if unlocked {
                    Color::new(INK.r, INK.g, INK.b, 0.72)
                } else {
                    ui.theme.text_disabled
                };
                draw_text_ex(
                    ach.description,
                    x + 80.0 * sc,
                    draw_y + 42.0 * sc,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: (12.0 * sc) as u16,
                        color: desc_color,
                        ..Default::default()
                    },
                );

                if !unlocked && !ach.hidden {
                    let prog_text = format!("{:.0}%", progress.progress * 100.0);
                    draw_text_ex(
                        &prog_text,
                        x + panel_w - 100.0 * sc,
                        draw_y + 30.0 * sc,
                        TextParams {
                            font: ui.font("bold"),
                            font_size: (16.0 * sc) as u16,
                            color: ui.theme.warning,
                            ..Default::default()
                        },
                    );
                } else if unlocked {
                    draw_text_ex(
                        "UNLOCKED",
                        x + panel_w - 130.0 * sc,
                        draw_y + 30.0 * sc,
                        TextParams {
                            font: ui.font("bold"),
                            font_size: (14.0 * sc) as u16,
                            color: INK,
                            ..Default::default()
                        },
                    );
                }

                draw_y += 60.0 * sc;
            }
            draw_y += 10.0 * sc;
        }
    }

    pub fn draw_statistics(&self, _assets: &AssetManager, ui: &UiManager) {
        let sc = (screen_height() / 720.0).clamp(1.0, 2.6);
        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
        let panel_w = (600.0 * sc).min(screen_width() - 24.0);
        let panel_h = (650.0 * sc).min(screen_height() - 24.0);
        let x = center.x - panel_w / 2.0;
        let y = center.y - panel_h / 2.0;

        draw_rectangle_rounded(
            Rect::new(x, y, panel_w, panel_h),
            0.05,
            16,
            ui.theme.surface,
        );
        draw_rectangle_rounded_lines(
            Rect::new(x, y, panel_w, panel_h),
            0.05,
            16,
            2.0,
            ui.theme.border,
        );

        let title = "STATISTICS";
        draw_text_ex(
            title,
            x + 30.0 * sc,
            y + 50.0 * sc,
            TextParams {
                font: ui.font("bold"),
                font_size: (32.0 * sc) as u16,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        draw_records_toggle(ui, panel_w, panel_h, "Achievements");

        let stats = self.statistics_rows();
        let clip_top = y + 100.0 * sc;
        let clip_bottom = y + panel_h - 16.0 * sc;

        for (i, (label, value)) in stats.iter().enumerate() {
            let row_y = clip_top - self.scroll_offset + i as f32 * 40.0 * sc;
            if row_y < clip_top || row_y > clip_bottom {
                continue;
            }
            let _label_dims = measure_text(label, ui.font("regular"), (18.0 * sc) as u16, 1.0);
            draw_text_ex(
                label,
                x + 40.0 * sc,
                row_y + 22.0 * sc,
                TextParams {
                    font: ui.font("regular"),
                    font_size: (18.0 * sc) as u16,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );

            let value_dims = measure_text(value, ui.font("bold"), (18.0 * sc) as u16, 1.0);
            draw_text_ex(
                value,
                x + panel_w - 40.0 * sc - value_dims.width,
                row_y + 22.0 * sc,
                TextParams {
                    font: ui.font("bold"),
                    font_size: (18.0 * sc) as u16,
                    color: ui.theme.primary,
                    ..Default::default()
                },
            );

            if i < stats.len() - 1 {
                draw_line(
                    x + 40.0 * sc,
                    row_y + 35.0 * sc,
                    x + panel_w - 40.0 * sc,
                    row_y + 35.0 * sc,
                    1.0,
                    ui.theme.border,
                );
            }
        }
    }
}

impl Default for Statistics {
    fn default() -> Self {
        Self {
            total_playtime: 0.0,
            total_throws: 0,
            best_distance: 0.0,
            best_score: 0,
            highest_combo: 0,
            critical_hits: 0,
            perfect_throws: 0,
            visnux_coins: 0,
            machines_repaired: 0,
            machines_discarded: 0,
            faults_diagnosed: 0,
            parts_consumed: 0,
            repair_streak: 0,
            best_repair_streak: 0,
            total_repair_seconds: 0.0,
            defense_best_wave: 0,
            defense_kills: 0,
            defense_placed: 0,
            defense_upgrades: 0,
            bolts_collected: 0,
            bolts_spent: 0,
            bosses_defeated: 0,
            enemies_destroyed: 0,
            damage_dealt: 0.0,
        }
    }
}

impl Default for AchievementProgress {
    fn default() -> Self {
        Self {
            unlocked: false,
            progress: 0.0,
            unlocked_at: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_cost_grows_with_level() {
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == UpgradeCategory::ThrowSpeed)
            .unwrap();
        let c0 = upgrade.cost_at_level(0);
        let c1 = upgrade.cost_at_level(1);
        let c2 = upgrade.cost_at_level(2);
        assert_eq!(c0, upgrade.base_cost);
        assert!(c1 > c0 && c2 > c1);
    }

    #[test]
    fn buy_upgrade_spends_and_levels() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == UpgradeCategory::ThrowSpeed)
            .unwrap();
        let cost = upgrade.cost_at_level(0);

        assert!(!prog.buy_upgrade(UpgradeCategory::ThrowSpeed, &mut audio)); // broke
        prog.add_currency(cost);
        assert!(prog.buy_upgrade(UpgradeCategory::ThrowSpeed, &mut audio));
        assert_eq!(prog.get_upgrade_level(UpgradeCategory::ThrowSpeed), 1);
        assert_eq!(prog.currency(), 0);
        assert!(prog.get_charge_rate_multiplier() > 1.0);
        // removed upgrade: not buyable anymore, and old save levels read as no effect
        assert!(!prog.buy_upgrade(UpgradeCategory::ThrowPower, &mut audio));
        assert_eq!(prog.get_effect(UpgradeCategory::ThrowPower), 0.0);
    }

    #[test]
    fn buy_at_max_level_fails() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let upgrade = Upgrade::all()
            .into_iter()
            .find(|u| u.category == UpgradeCategory::Bounce)
            .unwrap();
        prog.upgrades
            .insert(UpgradeCategory::Bounce, upgrade.max_level);
        prog.add_currency(1_000_000);
        assert!(!prog.buy_upgrade(UpgradeCategory::Bounce, &mut audio));
        assert!(!prog.can_afford_upgrade(UpgradeCategory::Bounce));
    }

    #[test]
    fn achievements_evaluate_from_progress_data() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        prog.save_data.total_throws = 1;
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(prog.achievements.get("first_throw").unwrap().unlocked);
        // repeated evaluation must not unlock again or duplicate the queue
        prog.evaluate_achievement_conditions(&mut audio);
        assert_eq!(prog.pending_unlocks.len(), 1);
    }

    #[test]
    fn achievements_cover_gameplay_thresholds() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        prog.save_data.total_throws = 100;
        // best_distance is horizontal pixels: 5000px == 500m
        prog.save_data.best_distance = 5000.0;
        prog.save_data.highest_combo = 10;
        prog.save_data.statistics.critical_hits = 10;
        prog.save_data.statistics.perfect_throws = 5;
        prog.evaluate_achievement_conditions(&mut audio);
        for id in [
            "first_throw",
            "throw_100",
            "distance_500",
            "combo_10",
            "critical_10",
            "perfect_5",
        ] {
            assert!(
                prog.achievements.get(id).unwrap().unlocked,
                "{id} should unlock"
            );
        }
    }

    #[test]
    fn install_achievements_unlock_on_installation_complete() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        prog.save_data.set_installation_complete();
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(prog.achievements.get("not_the_os").unwrap().unlocked);
        assert!(prog.achievements.get("install_complete").unwrap().unlocked);
    }

    #[test]
    fn distance_achievements_use_metres_not_pixels() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        // 999 px is 99.9m: not enough for the 100m achievement
        prog.save_data.best_distance = 999.0;
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(!prog.achievements.get("distance_100").unwrap().unlocked);
        // 1000 px is exactly 100m
        prog.save_data.best_distance = 1000.0;
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(prog.achievements.get("distance_100").unwrap().unlocked);
    }

    #[test]
    fn completed_installation_unlocks_install_achievements_once() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        prog.save_data.set_installation_complete();
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(prog.achievements.get("install_complete").unwrap().unlocked);
        assert!(prog.achievements.get("not_the_os").unwrap().unlocked);
        let queued = prog.pending_unlocks.len();
        assert_eq!(queued, 2, "both install achievements queue exactly once");
        // a second evaluation must not queue or re-grant anything
        prog.evaluate_achievement_conditions(&mut audio);
        assert_eq!(prog.pending_unlocks.len(), queued);
    }

    #[test]
    fn skipped_installation_does_not_unlock_install_achievements() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        prog.save_data.set_installation_skipped();
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(!prog.achievements.get("install_complete").unwrap().unlocked);
        assert!(!prog.achievements.get("not_the_os").unwrap().unlocked);
    }

    #[test]
    fn visnux_coin_unlocks_tree_and_grants_skin() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        prog.save_data.statistics.visnux_coins = 1;
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(prog.achievements.get("visnux_tree").unwrap().unlocked);
        assert!(prog
            .save_data
            .cosmetics
            .contains(&crate::game::garage::Cosmetic::VisnuxTree));
        // no duplicates on later evaluations
        prog.evaluate_achievement_conditions(&mut audio);
        assert_eq!(
            prog.save_data
                .cosmetics
                .iter()
                .filter(|c| **c == crate::game::garage::Cosmetic::VisnuxTree)
                .count(),
            1
        );
    }

    #[test]
    fn collect_all_dells_unlocks_when_all_models_owned() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        prog.save_data.unlocked_dells = DellModel::all();
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(prog.achievements.get("collect_all_dells").unwrap().unlocked);
    }

    #[test]
    fn max_upgrades_unlocks_when_all_upgrades_maxed() {
        let mut prog = Progression::new();
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        for u in Upgrade::all() {
            prog.upgrades.insert(u.category, u.max_level);
        }
        prog.evaluate_achievement_conditions(&mut audio);
        assert!(prog.achievements.get("max_upgrades").unwrap().unlocked);
    }

    #[test]
    fn records_scroll_clamps_to_content_bounds() {
        // content shorter than the viewport: no scrolling at all
        assert_eq!(Progression::clamp_records_scroll(500.0, 100.0, 400.0), 0.0);
        // content taller: offset clamps to the exact overflow
        assert_eq!(
            Progression::clamp_records_scroll(9999.0, 900.0, 500.0),
            400.0
        );
        // negative offsets snap back to the top
        assert_eq!(Progression::clamp_records_scroll(-50.0, 900.0, 500.0), 0.0);
    }

    #[test]
    fn achievements_content_height_matches_visible_rows() {
        let prog = Progression::new();
        let h = prog.achievements_content_height(1.0);
        // 11 visible achievements + 6 category headers/gaps, all positive
        assert!(h > 11.0 * 60.0);
        assert_eq!(prog.statistics_rows().len(), 19);
    }
}
