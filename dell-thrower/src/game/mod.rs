pub mod defense;
pub mod garage;
pub mod installation;
pub mod menu;
pub mod modes;
pub mod progression;
pub mod repair;
pub mod surfers;
pub mod throwing;
pub use throwing::{ThrowingGameplay, SANDBOX_GROUND_Y};

use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::save::{AchievementSave, SaveData, SaveExport, UpgradeSave};
use crate::settings::Settings;
use crate::ui::*;
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Splash,
    MainMenu,
    Gameplay,
    Garage,
    Achievements,
    Statistics,
    Settings,
    Credits,
    InstallationMission,
    GameModeSelect,
    Sandbox,
    ThrowingRange,
    Surfers,
    RepairDells,
    DellDefense,
    Exit,
}

pub struct Game {
    state: GameState,
    prev_state: GameState,
    settings: Settings,
    save_data: SaveData,
    audio: AudioManager,
    assets: AssetManager,
    ui: UiManager,
    menu: menu::MainMenu,
    throwing: throwing::ThrowingGameplay,
    progression: progression::Progression,
    garage: garage::Garage,
    installation: installation::InstallationMission,
    modes: modes::GameModes,
    surfers: surfers::DellerSurfers,
    repair: repair::RepairDells,
    defense: defense::DefenseMode,
    pending_manage: bool,
    transition: Transition,
    show_continue: bool,
    achievement_unlock_queue: std::collections::VecDeque<crate::game::progression::Achievement>,
    achievement_unlock: Option<AchievementUnlockNotification>,
    touch: crate::input::TouchUi,
    sync_identity: crate::sync::SyncIdentity,
    sync_status: crate::sync::SyncStatus,
    sync_message: String,
    sync_last_unix: Option<u64>,
    sync_conflict: Option<crate::sync::SyncConflict>,
    sync_job: Option<std::sync::mpsc::Receiver<Result<SyncJobResult, String>>>,
}

enum SyncJobResult {
    Linked(crate::sync::AuthSession),
    Synced(crate::sync::SyncOutcome, Option<u64>),
}

// Steam-style unlock notification: enters from the right edge, settles,
// stays for a while, then fades out.
struct AchievementUnlockNotification {
    ach: crate::game::progression::Achievement,
    t: f32,
    lifetime: f32,
}

const NOTIF_LIFETIME: f32 = 3.0;
const NOTIF_ENTER: f32 = 0.4;
const NOTIF_EXIT: f32 = 0.4;

struct Transition {
    active: bool,
    progress: f32,
    to: GameState,
    speed: f32,
    applied: bool,
}

impl Game {
    pub async fn new() -> Self {
        let settings = Settings::load().await;
        let save_data = SaveData::load().await;
        let audio = AudioManager::new(&settings.audio).await;
        let assets = AssetManager::new().await;
        let ui = UiManager::new(&assets, &settings).await;

        let show_continue = save_data.has_progress();
        let equipped_dell = save_data.equipped_dell;

        let sync_identity = crate::sync::load_identity(crate::sync::SyncIdentity::new(
            settings.sync.device_id.clone(),
            settings.sync.device_name.clone(),
            settings.sync.server_url.clone(),
        ));
        let sync_status = if crate::sync::has_session() {
            crate::sync::SyncStatus::Connected
        } else {
            crate::sync::SyncStatus::NotConnected
        };
        let mut game = Self {
            state: GameState::Splash,
            prev_state: GameState::Splash,
            settings,
            save_data,
            audio,
            assets,
            ui,
            menu: menu::MainMenu::new(),
            throwing: throwing::ThrowingGameplay::new(),
            progression: progression::Progression::new(),
            garage: garage::Garage::new(),
            installation: installation::InstallationMission::new(),
            modes: modes::GameModes::new(),
            surfers: surfers::DellerSurfers::new(equipped_dell),
            repair: repair::RepairDells::new(),
            defense: defense::DefenseMode::new(),
            pending_manage: false,
            transition: Transition::new(),
            show_continue,
            achievement_unlock_queue: std::collections::VecDeque::new(),
            achievement_unlock: None,
            touch: crate::input::TouchUi::new(),
            sync_identity,
            sync_status,
            sync_message: "Local save only.".to_string(),
            sync_last_unix: None,
            sync_conflict: None,
            sync_job: None,
        };

        // progression mirrors the loaded save so earnings/equips persist
        game.progression.currency = game.save_data.currency;
        game.progression.save_data = game.save_data.clone();
        for u in &game.save_data.upgrades {
            game.progression.upgrades.insert(u.category, u.level);
        }
        for a in &game.save_data.achievements {
            if let Some(p) = game.progression.achievements.get_mut(&a.id) {
                p.unlocked = a.unlocked;
                p.progress = a.progress;
                p.unlocked_at = a.unlocked_at;
            }
        }
        {
            let s = &game.save_data.statistics;
            let p = &mut game.progression.statistics;
            p.total_playtime = s.total_playtime;
            p.total_throws = game.save_data.total_throws;
            p.best_distance = game.save_data.best_distance;
            p.best_score = game.save_data.best_score;
            p.highest_combo = game.save_data.highest_combo;
            p.visnux_coins = s.visnux_coins;
            p.machines_repaired = s.machines_repaired;
            p.machines_discarded = s.machines_discarded;
            p.faults_diagnosed = s.faults_diagnosed;
            p.parts_consumed = s.parts_consumed;
            p.repair_streak = s.repair_streak;
            p.best_repair_streak = s.best_repair_streak;
            p.total_repair_seconds = s.total_repair_seconds;
            p.defense_best_wave = s.defense_best_wave;
            p.defense_kills = s.defense_kills;
            p.defense_placed = s.defense_placed;
            p.defense_upgrades = s.defense_upgrades;
            p.critical_hits = s.critical_hits;
            p.perfect_throws = s.perfect_throws;
            p.bolts_collected = s.bolts_collected;
            p.bolts_spent = s.bolts_spent;
            p.bosses_defeated = s.bosses_defeated;
            p.enemies_destroyed = s.enemies_destroyed;
            p.damage_dealt = s.damage_dealt;
        }

        game.ensure_cursor_visible();
        game.apply_settings();
        game
    }

    fn ensure_cursor_visible(&self) {
        show_mouse(true);
        set_cursor_grab(false);
    }

    // progression owns the live save data during a session; self.save_data is only
    // refreshed into it on exit, so gameplay must never read the equipped dell from there
    fn equipped_dell(&self) -> crate::game::garage::DellModel {
        self.progression.save_data.equipped_dell
    }

    fn tutorial_prompt_needed(&self) -> bool {
        !self.progression.save_data.tutorial_seen && !self.progression.save_data.tutorial_completed
    }

    fn tutorial_prompt_rects(&self) -> (Rect, Rect, Rect) {
        let view = crate::ui::View::new(
            self.settings.ui_scale()
                * if self.settings.larger_text() {
                    1.2
                } else {
                    1.0
                },
        );
        let panel = Rect::new((view.w - 520.0) / 2.0, (view.h - 210.0) / 2.0, 520.0, 210.0);
        let start = Rect::new(panel.x + 36.0, panel.y + 126.0, 208.0, 54.0);
        let skip = Rect::new(panel.x + 276.0, panel.y + 126.0, 208.0, 54.0);
        (panel, start, skip)
    }

    fn mark_tutorial_seen(&mut self) {
        self.progression.save_data.tutorial_seen = true;
        self.save_data.tutorial_seen = true;
    }

    fn mark_tutorial_completed(&mut self) {
        self.progression.save_data.tutorial_seen = true;
        self.progression.save_data.tutorial_completed = true;
        self.save_data.tutorial_seen = true;
        self.save_data.tutorial_completed = true;
    }

    fn sync_progression_to_save(&mut self) {
        let mut s = self.progression.save_data.clone();
        s.currency = self.progression.currency;
        s.upgrades = self
            .progression
            .upgrades
            .iter()
            .map(|(category, level)| UpgradeSave {
                category: *category,
                level: *level,
                purchased: *level > 0,
            })
            .collect();
        s.achievements = self
            .progression
            .achievements
            .iter()
            .map(|(id, p)| AchievementSave {
                id: id.clone(),
                unlocked: p.unlocked,
                progress: p.progress,
                unlocked_at: p.unlocked_at,
            })
            .collect();
        let p = &self.progression.statistics;
        s.statistics.total_playtime = p.total_playtime;
        s.statistics.damage_dealt = p.damage_dealt;
        s.statistics.enemies_destroyed = p.enemies_destroyed;
        s.statistics.bosses_defeated = p.bosses_defeated;
        s.statistics.bolts_collected = p.bolts_collected;
        s.statistics.bolts_spent = p.bolts_spent;
        s.statistics.critical_hits = p.critical_hits;
        s.statistics.perfect_throws = p.perfect_throws;
        s.statistics.visnux_coins = p.visnux_coins;
        s.statistics.machines_repaired = p.machines_repaired;
        s.statistics.machines_discarded = p.machines_discarded;
        s.statistics.faults_diagnosed = p.faults_diagnosed;
        s.statistics.parts_consumed = p.parts_consumed;
        s.statistics.repair_streak = p.repair_streak;
        s.statistics.best_repair_streak = p.best_repair_streak;
        s.statistics.total_repair_seconds = p.total_repair_seconds;
        s.statistics.defense_best_wave = p.defense_best_wave;
        s.statistics.defense_kills = p.defense_kills;
        s.statistics.defense_placed = p.defense_placed;
        s.statistics.defense_upgrades = p.defense_upgrades;
        self.save_data = s;
    }

    fn apply_settings(&mut self) {
        self.audio
            .set_master_volume(self.settings.audio.master_volume);
        self.audio
            .set_music_volume(self.settings.audio.music_volume);
        self.audio.set_sfx_volume(self.settings.audio.sfx_volume);
        self.audio.set_mute(self.settings.audio.mute);
    }

    pub async fn run(&mut self) {
        loop {
            let dt = get_frame_time();

            crate::settings::begin_input_frame();
            self.touch.begin_frame(&self.settings);
            self.handle_transitions(dt);
            self.update(dt).await;
            self.draw().await;

            if self.state == GameState::Exit {
                break;
            }

            next_frame().await;
        }

        self.sync_progression_to_save();
        self.save_data.save().await;
        self.settings.save().await;
    }

    fn handle_transitions(&mut self, dt: f32) {
        if self.transition.active {
            self.transition.progress += dt * self.transition.speed;
            if !self.transition.applied && self.transition.progress >= 0.5 {
                self.transition.applied = true;
                self.state = self.transition.to;
                self.on_state_enter(self.state);
            }
            if self.transition.progress >= 1.0 {
                self.transition.progress = 1.0;
                self.transition.active = false;
            }
        }
    }

    fn change_state(&mut self, new_state: GameState) {
        if new_state == self.state {
            return;
        }
        self.prev_state = self.state;
        self.transition = Transition::new_with(self.state, new_state, 6.7);
        self.on_state_exit(self.state);
    }

    fn on_state_enter(&mut self, state: GameState) {
        self.ensure_cursor_visible();
        match state {
            GameState::MainMenu => {
                self.menu.on_entered();
                self.audio.play_music("menu");
            }
            GameState::GameModeSelect => self.modes.reset_on_entry(),
            GameState::Achievements => self.progression.show_achievements = true,
            GameState::Statistics => self.progression.show_statistics = true,
            GameState::Settings => self.ui.reset_settings_screen(),
            GameState::InstallationMission => {
                if self.pending_manage {
                    // manage flow prepared its mission before the transition
                    self.pending_manage = false;
                } else {
                    self.installation = installation::InstallationMission::new();
                }
                self.audio.play_music("installation");
            }
            GameState::Gameplay => self.audio.play_music("gameplay"),
            GameState::Surfers => self.audio.play_music("gameplay"),
            GameState::RepairDells => {
                self.repair.reset(&self.progression);
                self.audio.play_music("gameplay");
            }
            GameState::DellDefense => self.audio.play_music("gameplay"),
            _ => {}
        }
    }

    fn on_state_exit(&mut self, state: GameState) {
        match state {
            GameState::DellDefense => self.audio.stop_looped(),
            GameState::Gameplay => self.throwing.cleanup(),
            GameState::InstallationMission => self.installation.cleanup(),
            _ => {}
        }
    }

    async fn update(&mut self, dt: f32) {
        if self.transition.active {
            return;
        }
        // centralized achievement evaluation from live progression data
        self.progression
            .evaluate_achievement_conditions(&mut self.audio);
        // move newly unlocked achievements into the display queue
        while let Some(ach) = self.progression.pending_unlocks.pop_front() {
            self.achievement_unlock_queue.push_back(ach);
        }
        // sequential: start the next queued notification when none is showing
        if self.achievement_unlock.is_none() {
            if let Some(ach) = self.achievement_unlock_queue.pop_front() {
                self.achievement_unlock = Some(AchievementUnlockNotification {
                    ach,
                    t: 0.0,
                    lifetime: NOTIF_LIFETIME,
                });
            }
        }
        if let Some(n) = self.achievement_unlock.as_mut() {
            n.t += dt;
            if n.t >= n.lifetime {
                self.achievement_unlock = None;
            }
        }

        match self.state {
            GameState::Splash => {
                self.menu.update_splash(dt);
                if self.menu.splash_done() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::MainMenu => {
                if self.tutorial_prompt_needed() {
                    let view = crate::ui::View::new(
                        self.settings.ui_scale()
                            * if self.settings.larger_text() {
                                1.2
                            } else {
                                1.0
                            },
                    );
                    let mouse = view.mouse();
                    let (_panel, start, skip) = self.tutorial_prompt_rects();
                    if start.contains(mouse) && is_mouse_button_released(MouseButton::Left) {
                        self.mark_tutorial_seen();
                        self.save_data.save().await;
                        self.surfers = surfers::DellerSurfers::new_tutorial(self.equipped_dell());
                        self.audio.play_sound("menu_select");
                        self.change_state(GameState::Surfers);
                    } else if skip.contains(mouse) && is_mouse_button_released(MouseButton::Left) {
                        self.mark_tutorial_seen();
                        self.save_data.save().await;
                        self.audio.play_sound("menu_navigate");
                    }
                } else {
                    self.menu
                        .update(dt, &mut self.show_continue, &self.settings);
                    if let Some(action) = self.menu.get_action() {
                        self.handle_menu_action(action).await;
                    }
                }
            }
            GameState::Gameplay => {
                self.throwing.update(
                    dt,
                    &mut self.progression,
                    &mut self.audio,
                    &self.settings,
                    &self.touch,
                );
                if self.throwing.should_return_to_menu() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Garage => {
                self.garage
                    .update(dt, &mut self.progression, &mut self.audio, &self.settings);
                if self.garage.should_return() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Achievements => {
                self.progression.update_achievements(dt, &self.settings);
                if self.progression.show_statistics {
                    self.progression.show_achievements = false;
                    self.change_state(GameState::Statistics);
                } else if self.progression.should_return_from_achievements() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Statistics => {
                self.progression.update_statistics(dt, &self.settings);
                if self.progression.show_achievements {
                    self.progression.show_statistics = false;
                    self.change_state(GameState::Achievements);
                } else if self.progression.should_return_from_statistics() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Settings => {
                self.ui.sync_status = self.sync_status.label().to_string();
                self.ui.sync_message = self.sync_message.clone();
                self.ui.sync_last = self
                    .sync_last_unix
                    .map(|t| format!("unix {t}"))
                    .unwrap_or_else(|| "never".to_string());
                self.ui.sync_account = self
                    .sync_identity
                    .account_label
                    .clone()
                    .unwrap_or_else(|| "none".to_string());
                self.ui.sync_conflict = self.sync_conflict.is_some();
                self.ui
                    .update_settings(dt, &mut self.settings, &mut self.audio, &mut self.assets);
                if let Some(action) = self.ui.take_sync_action() {
                    self.handle_sync_action(action).await;
                }
                self.poll_sync_job().await;
                if self.ui.take_reset_requested() {
                    self.save_data = SaveData::default();
                    self.progression = progression::Progression::new();
                    self.show_continue = false;
                    self.save_data.save().await;
                }
                if self.ui.take_settings_dirty() {
                    self.apply_settings();
                    self.settings.save().await;
                }
                if self.ui.should_return_from_settings() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Credits => {
                if self.ui.update_credits(dt) {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::InstallationMission => {
                // the installer writes into the live progression save. writing
                // the startup snapshot instead meant installation_complete
                // never reached the achievement evaluator during the session.
                self.installation.update(
                    dt,
                    &mut self.audio,
                    &mut self.progression.save_data,
                    &self.settings,
                );
                self.save_data.installation_complete =
                    self.progression.save_data.installation_complete;
                self.save_data.installation_phase = self.progression.save_data.installation_phase;
                self.save_data.installations_completed =
                    self.progression.save_data.installations_completed;
                self.save_data.installed_hostname =
                    self.progression.save_data.installed_hostname.clone();
                self.save_data.installed_init = self.progression.save_data.installed_init;
                self.save_data.installed_constructs =
                    self.progression.save_data.installed_constructs.clone();
                self.save_data.installed_bootloader =
                    self.progression.save_data.installed_bootloader.clone();
                self.save_data.installed_timezone =
                    self.progression.save_data.installed_timezone.clone();
                self.save_data.haliade_generations =
                    self.progression.save_data.haliade_generations.clone();
                self.save_data.generation_current = self.progression.save_data.generation_current;
                self.save_data.unlocked_modes = self.progression.save_data.unlocked_modes.clone();
                self.save_data.unlocked_dells = self.progression.save_data.unlocked_dells.clone();
                if self.installation.should_return() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::GameModeSelect => {
                self.modes.sync_unlocks(&self.save_data.unlocked_modes);
                self.modes
                    .set_installed(self.progression.save_data.installations_completed > 0);
                self.modes.update(dt, &mut self.audio, &self.settings);
                if self.modes.take_defense_selected() {
                    self.start_game_mode(modes::GameMode::DellDefense);
                } else if self.modes.take_tutorial_selected() {
                    self.surfers = surfers::DellerSurfers::new_tutorial(self.equipped_dell());
                    self.change_state(GameState::Surfers);
                } else if self.modes.take_repair_selected() {
                    self.start_game_mode(modes::GameMode::RepairDells);
                } else if self.modes.take_manage_selected() {
                    let sd = &self.progression.save_data;
                    self.installation = installation::InstallationMission::new_manage(
                        sd.installed_hostname.clone(),
                        sd.installed_init
                            .unwrap_or(crate::game::installation::InitSystem::Openrc),
                        sd.installed_constructs.clone(),
                        sd.installed_bootloader.clone(),
                    );
                    self.pending_manage = true;
                    self.change_state(GameState::InstallationMission);
                } else if self.modes.take_install_selected() {
                    self.change_state(GameState::InstallationMission);
                } else if self.modes.take_surfer_selected() {
                    self.start_game_mode(modes::GameMode::Surfers);
                } else if let Some(mode) = self.modes.get_selected_mode() {
                    self.start_game_mode(mode);
                } else if self.modes.should_return() {
                    self.change_state(GameState::MainMenu);
                }
            }
            GameState::Surfers => {
                self.surfers.update(
                    dt,
                    &mut self.progression,
                    &mut self.audio,
                    &self.settings,
                    &mut self.save_data,
                    &self.touch,
                );
                if self.surfers.tutorial_finished()
                    && !self.progression.save_data.tutorial_completed
                {
                    self.mark_tutorial_completed();
                    self.save_data.save().await;
                }
                if self.surfers.should_return_to_hub() {
                    self.change_state(GameState::GameModeSelect);
                }
            }
            GameState::Sandbox => {
                self.modes.update_sandbox(
                    dt,
                    &mut self.throwing,
                    &mut self.audio,
                    &self.settings,
                    &self.touch,
                );
                if self.throwing.should_return_to_menu() {
                    self.throwing.clear_return_request();
                    self.change_state(GameState::GameModeSelect);
                } else if self.modes.should_return_from_sandbox() {
                    self.change_state(GameState::GameModeSelect);
                }
            }
            GameState::ThrowingRange => {
                self.modes.update_throwing_range(
                    dt,
                    &mut self.throwing,
                    &mut self.progression,
                    &mut self.audio,
                    &self.settings,
                    &self.touch,
                );
                // pause overlay Quit raises the thrower's own return request
                if self.throwing.should_return_to_menu() {
                    self.throwing.clear_return_request();
                    self.change_state(GameState::GameModeSelect);
                } else if self.modes.should_return_from_range() {
                    self.change_state(GameState::GameModeSelect);
                }
            }
            GameState::RepairDells => {
                self.repair.update(
                    dt,
                    &mut self.progression,
                    &mut self.audio,
                    &self.settings,
                    &self.touch,
                );
                if self.repair.should_return() {
                    self.change_state(GameState::GameModeSelect);
                }
            }
            GameState::DellDefense => {
                self.defense.update(
                    dt,
                    &mut self.progression,
                    &mut self.audio,
                    &self.settings,
                    &self.touch,
                );
                if self.defense.should_return() {
                    self.change_state(GameState::GameModeSelect);
                }
            }
            GameState::Exit => {}
        }

        self.ui.update(dt);
    }

    async fn handle_menu_action(&mut self, action: menu::MenuAction) {
        match action {
            menu::MenuAction::Quit => self.audio.play_sound("menu_navigate"),
            _ => self.audio.play_sound("menu_select"),
        }
        match action {
            menu::MenuAction::Play => self.change_state(GameState::GameModeSelect),
            menu::MenuAction::Continue => {
                if self.save_data.has_gameplay_progress() {
                    self.throwing.dell_model = self.equipped_dell();
                    self.throwing.reset_for_story();
                    self.change_state(GameState::Gameplay);
                } else {
                    self.change_state(GameState::GameModeSelect);
                }
            }
            menu::MenuAction::Story => self.change_state(GameState::InstallationMission),
            menu::MenuAction::Workshop => self.change_state(GameState::Garage),
            menu::MenuAction::Records => {
                self.progression.show_achievements = true;
                self.progression.show_statistics = false;
                self.change_state(GameState::Achievements);
            }
            menu::MenuAction::Settings => self.change_state(GameState::Settings),
            menu::MenuAction::Credits => self.change_state(GameState::Credits),
            menu::MenuAction::Quit => self.state = GameState::Exit,
        }
    }

    fn start_game_mode(&mut self, mode: modes::GameMode) {
        match mode {
            modes::GameMode::Story => {
                self.throwing.dell_model = self.equipped_dell();
                self.throwing.reset_for_story();
                self.change_state(GameState::Gameplay);
            }
            modes::GameMode::Endless => {
                self.throwing.dell_model = self.equipped_dell();
                self.throwing.reset_for_endless();
                self.change_state(GameState::Gameplay);
            }
            modes::GameMode::Sandbox => {
                self.throwing.dell_model = self.equipped_dell();
                self.throwing.reset_for_story();
                self.change_state(GameState::Sandbox)
            }
            modes::GameMode::InstallationChallenge => {
                self.change_state(GameState::InstallationMission)
            }
            modes::GameMode::ThrowingRange => {
                self.throwing.dell_model = self.equipped_dell();
                self.throwing.reset_for_story();
                self.change_state(GameState::ThrowingRange)
            }
            modes::GameMode::Surfers => {
                self.surfers.reset(self.equipped_dell());
                self.change_state(GameState::Surfers);
            }
            modes::GameMode::RepairDells => {
                self.repair.reset(&self.progression);
                self.change_state(GameState::RepairDells);
            }
            modes::GameMode::DellDefense => {
                self.defense.reset_run();
                self.change_state(GameState::DellDefense);
            }
        }
    }

    async fn draw(&mut self) {
        clear_background(self.ui.theme.background);

        match self.state {
            GameState::Splash => self.menu.draw_splash(&self.assets, &self.ui),
            GameState::MainMenu => {
                self.menu.draw(
                    &self.assets,
                    &self.ui,
                    self.show_continue,
                    self.progression.currency(),
                    &self.settings,
                );
                if self.tutorial_prompt_needed() {
                    use crate::ui::{plate, INK, PAPER};
                    draw_rectangle(
                        0.0,
                        0.0,
                        screen_width(),
                        screen_height(),
                        Color::new(INK.r, INK.g, INK.b, 0.45),
                    );
                    let view = crate::ui::View::new(
                        self.settings.ui_scale()
                            * if self.settings.larger_text() {
                                1.2
                            } else {
                                1.0
                            },
                    );
                    let (panel_v, start_v, skip_v) = self.tutorial_prompt_rects();
                    let (panel, start, skip) =
                        (view.rect(panel_v), view.rect(start_v), view.rect(skip_v));
                    let s = view.s;
                    plate(panel, 16.0 * s, crate::ui::PANEL, 3.0 * s);
                    let title = "New around here?";
                    let td = measure_text(
                        title,
                        self.ui.font("condensed-bold"),
                        (34.0 * s) as u16,
                        1.0,
                    );
                    draw_text_ex(
                        title,
                        panel.center().x - td.width / 2.0,
                        panel.y + 58.0 * s,
                        TextParams {
                            font: self.ui.font("condensed-bold"),
                            font_size: (34.0 * s) as u16,
                            color: PAPER,
                            ..Default::default()
                        },
                    );
                    let sub = "Learn how to control your Dell before heading out.";
                    let sd = measure_text(sub, self.ui.font("regular"), (17.0 * s) as u16, 1.0);
                    draw_text_ex(
                        sub,
                        panel.center().x - sd.width / 2.0,
                        panel.y + 88.0 * s,
                        TextParams {
                            font: self.ui.font("regular"),
                            font_size: (17.0 * s) as u16,
                            color: self.ui.theme.text_secondary,
                            ..Default::default()
                        },
                    );
                    let mouse = view.mouse();
                    for (rect_v, rect, label, primary) in [
                        (start_v, start, "Start tutorial", true),
                        (skip_v, skip, "Skip for now", false),
                    ] {
                        let hovered = rect_v.contains(mouse);
                        let bg = if primary {
                            if hovered {
                                PAPER
                            } else {
                                self.ui.theme.primary
                            }
                        } else if hovered {
                            PAPER
                        } else {
                            INK
                        };
                        plate(rect, 12.0 * s, bg, 3.0 * s);
                        let ld = measure_text(
                            label,
                            self.ui.font("condensed-bold"),
                            (20.0 * s) as u16,
                            1.0,
                        );
                        draw_text_ex(
                            label,
                            rect.center().x - ld.width / 2.0,
                            rect.center().y + 7.0 * s,
                            TextParams {
                                font: self.ui.font("condensed-bold"),
                                font_size: (20.0 * s) as u16,
                                color: if bg == PAPER { INK } else { PAPER },
                                ..Default::default()
                            },
                        );
                    }
                }
            }
            GameState::Gameplay => {
                self.throwing
                    .draw(&self.assets, &self.ui, &self.progression);
                self.touch.draw("THROW", "");
            }
            GameState::Garage => self.garage.draw(&self.assets, &self.ui, &self.progression),
            GameState::Achievements => self.progression.draw_achievements(&self.assets, &self.ui),
            GameState::Statistics => self.progression.draw_statistics(&self.assets, &self.ui),
            GameState::Settings => self.ui.draw_settings(&self.assets, &self.settings),
            GameState::Credits => self.ui.draw_credits(&self.assets),
            GameState::InstallationMission => self.installation.draw(&self.assets, &self.ui),
            GameState::GameModeSelect => self.modes.draw(&self.assets, &self.ui, &self.settings),
            GameState::Sandbox => {
                self.modes
                    .draw_sandbox(&self.assets, &self.ui, &self.throwing);
                self.touch.draw("THROW", "");
            }
            GameState::ThrowingRange => {
                self.modes.draw_throwing_range(
                    &self.assets,
                    &self.ui,
                    &self.throwing,
                    &self.progression,
                );
                self.touch.draw("THROW", "");
            }
            GameState::Surfers => {
                self.surfers
                    .draw(&self.assets, &self.ui, &self.settings, &self.progression);
                self.touch.draw("JUMP", "SLIDE");
            }
            GameState::RepairDells => {
                let model = self.equipped_dell();
                self.repair
                    .draw(&self.assets, &self.ui, &self.progression, model);
                self.touch.draw("TAP", "");
            }
            GameState::DellDefense => {
                self.defense.draw(&self.assets, &self.ui);
                self.touch.draw("TAP", "");
            }
            GameState::Exit => {}
        }

        self.draw_achievement_notification();

        if self.transition.active {
            self.draw_transition().await;
        }

        self.ui.draw_tooltips();
    }

    fn draw_achievement_notification(&self) {
        let Some(n) = &self.achievement_unlock else {
            return;
        };
        let reduced = self.settings.reduced_motion();
        // fade in over the entrance, fade out over the exit
        let alpha = if reduced {
            1.0
        } else if n.t < NOTIF_ENTER {
            (n.t / NOTIF_ENTER).clamp(0.0, 1.0)
        } else if n.t > n.lifetime - NOTIF_EXIT {
            ((n.lifetime - n.t) / NOTIF_EXIT).clamp(0.0, 1.0)
        } else {
            1.0
        };
        // Steam-style card lives bottom-right so it never covers the top HUD
        let panel_w = 430.0;
        let panel_h = 96.0;
        let base_x = screen_width() - panel_w - 24.0;
        let base_y = screen_height() - panel_h - 24.0;
        let enter_e = if reduced || n.t >= NOTIF_ENTER {
            1.0
        } else {
            let u = (n.t / NOTIF_ENTER).clamp(0.0, 1.0);
            u * u * (3.0 - 2.0 * u)
        };
        let x = base_x + (1.0 - enter_e) * (panel_w + 60.0);
        let rect = Rect::new(x, base_y, panel_w, panel_h);
        let bg = Color::new(
            self.ui.theme.surface_elevated.r,
            self.ui.theme.surface_elevated.g,
            self.ui.theme.surface_elevated.b,
            alpha,
        );
        draw_rectangle_rounded(rect, 0.06, 10, bg);
        let border = Color::new(
            self.ui.theme.primary.r,
            self.ui.theme.primary.g,
            self.ui.theme.primary.b,
            alpha * 0.9,
        );
        draw_rectangle_rounded_lines(rect, 0.06, 10, 2.0, border);

        // icon badge
        let badge = Rect::new(rect.x + 14.0, rect.y + 20.0, 56.0, 56.0);
        let badge_bg = Color::new(
            self.ui.theme.primary.r,
            self.ui.theme.primary.g,
            self.ui.theme.primary.b,
            alpha,
        );
        draw_rectangle_rounded(badge, 0.18, 8, badge_bg);
        let icon = n.ach.icon;
        let id = measure_text(icon, self.ui.font("condensed-bold"), 26, 1.0);
        draw_text_ex(
            icon,
            badge.center().x - id.width / 2.0,
            badge.center().y - id.height / 2.0 + id.offset_y,
            TextParams {
                font: self.ui.font("condensed-bold"),
                font_size: 26,
                color: Color::new(INK.r, INK.g, INK.b, alpha),
                ..Default::default()
            },
        );

        let tx = rect.x + 84.0;
        // name
        draw_text_ex(
            n.ach.name,
            tx,
            rect.y + 36.0,
            TextParams {
                font: self.ui.font("bold"),
                font_size: 20,
                color: Color::new(
                    self.ui.theme.text_primary.r,
                    self.ui.theme.text_primary.g,
                    self.ui.theme.text_primary.b,
                    alpha,
                ),
                ..Default::default()
            },
        );
        // description
        draw_text_ex(
            &n.ach.description,
            tx,
            rect.y + 56.0,
            TextParams {
                font: self.ui.font("regular"),
                font_size: 14,
                color: Color::new(
                    self.ui.theme.text_secondary.r,
                    self.ui.theme.text_secondary.g,
                    self.ui.theme.text_secondary.b,
                    alpha,
                ),
                ..Default::default()
            },
        );
        // unlocked tag
        draw_text_ex(
            "UNLOCKED",
            tx,
            rect.y + 80.0,
            TextParams {
                font: self.ui.font("condensed-bold"),
                font_size: 14,
                color: Color::new(
                    self.ui.theme.success.r,
                    self.ui.theme.success.g,
                    self.ui.theme.success.b,
                    alpha,
                ),
                ..Default::default()
            },
        );
    }

    async fn handle_sync_action(&mut self, action: crate::ui::SyncAction) {
        match action {
            crate::ui::SyncAction::ExportSave => {
                self.sync_progression_to_save();
                match self.save_data.export_to(&SaveData::export_path()) {
                    Ok(path) => {
                        self.sync_message = format!("Exported save to {}", path.display());
                    }
                    Err(e) => {
                        self.sync_status = crate::sync::SyncStatus::SyncFailed;
                        self.sync_message = format!("Export failed: {e}");
                    }
                }
            }
            crate::ui::SyncAction::ImportSave => {
                let path = SaveData::export_path();
                match SaveExport::read_import(&path) {
                    Ok(export) => {
                        // never silently overwrite a newer save
                        if export.save.revision < self.save_data.revision {
                            self.sync_message = format!(
                                "Import file is older (rev {}) than local save (rev {}). Move the newer file aside or rename it, then import again.",
                                export.save.revision, self.save_data.revision
                            );
                            return;
                        }
                        let summary_local = self.save_data.summary();
                        let summary_new = export.save.summary();
                        match self.save_data.apply_imported(export.save).await {
                            Ok(backup) => {
                                self.progression.currency = self.save_data.currency;
                                self.progression.save_data = self.save_data.clone();
                                self.show_continue = self.save_data.has_progress();
                                self.sync_message = format!(
                                    "Imported save. Backup: {}. Replaced: {} -> {}",
                                    backup.display(),
                                    summary_local,
                                    summary_new
                                );
                                self.sync_status = crate::sync::SyncStatus::NotConnected;
                            }
                            Err(e) => {
                                self.sync_status = crate::sync::SyncStatus::SyncFailed;
                                self.sync_message = format!("Import failed: {e}");
                            }
                        }
                    }
                    Err(e) => {
                        self.sync_status = crate::sync::SyncStatus::SyncFailed;
                        self.sync_message = format!("Import failed: {e}");
                    }
                }
            }
            crate::ui::SyncAction::ConnectAccount => {
                let server = self.settings.sync.server_url.trim().to_string();
                if server.is_empty() {
                    self.sync_status = crate::sync::SyncStatus::SyncFailed;
                    self.sync_message =
                        "Set a sync server URL first (settings.json: sync.server_url).".to_string();
                    return;
                }
                self.sync_status = crate::sync::SyncStatus::Connecting;
                self.sync_message = "Requesting device link code...".to_string();
                let device_id = self.settings.sync.device_id.clone();
                let device_name = self.settings.sync.device_name.clone();
                let (tx, rx) = std::sync::mpsc::channel();
                self.sync_job = Some(rx);
                std::thread::spawn(move || {
                    let res = (|| {
                        let start =
                            crate::sync::start_device_link(&server, &device_id, &device_name)?;
                        // for a local/mock backend the code may be approved instantly; poll a few times
                        for _ in 0..30 {
                            let poll = crate::sync::poll_device_link(&server, &start.device_code)?;
                            if poll.status == "approved" {
                                if let Some(session) = poll.session {
                                    return Ok(SyncJobResult::Linked(session));
                                }
                            }
                            if poll.status == "expired" {
                                return Err("link code expired".to_string());
                            }
                            std::thread::sleep(std::time::Duration::from_secs(2));
                        }
                        Err(format!(
                            "waiting for approval: enter code {} at {}",
                            start.user_code, start.verify_url
                        ))
                    })();
                    let _ = tx.send(res);
                });
            }
            crate::ui::SyncAction::DisconnectAccount => {
                crate::sync::clear_session();
                self.sync_identity.account_id = None;
                self.sync_identity.account_label = None;
                self.sync_status = crate::sync::SyncStatus::NotConnected;
                self.sync_message =
                    "Account disconnected on this device. Local save kept.".to_string();
                crate::sync::save_identity(&self.sync_identity);
            }
            crate::ui::SyncAction::SyncNow => {
                self.start_sync_job().await;
            }
            crate::ui::SyncAction::ResolveKeepLocal => {
                if let Some(conflict) = self.sync_conflict.take() {
                    // keep local: upload on next sync by bumping revision
                    self.save_data.revision = self
                        .save_data
                        .revision
                        .max(conflict.remote.revision)
                        .saturating_add(1);
                    self.save_data.save().await;
                    self.sync_status = crate::sync::SyncStatus::Connected;
                    self.sync_message = "Kept local save. Press Sync now to upload it.".to_string();
                }
            }
            crate::ui::SyncAction::ResolveKeepRemote => {
                if let Some(conflict) = self.sync_conflict.take() {
                    let backup = SaveData::backup_current().ok().flatten();
                    self.save_data = conflict.remote;
                    self.progression.currency = self.save_data.currency;
                    self.progression.save_data = self.save_data.clone();
                    self.save_data.save().await;
                    self.show_continue = self.save_data.has_progress();
                    self.sync_status = crate::sync::SyncStatus::Connected;
                    self.sync_message = format!(
                        "Kept remote save. Local backup: {}",
                        backup
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| "none".to_string())
                    );
                }
            }
        }
    }

    async fn start_sync_job(&mut self) {
        let Some(session) = crate::sync::load_session() else {
            self.sync_status = crate::sync::SyncStatus::NotConnected;
            self.sync_message = "Connect an account first.".to_string();
            return;
        };
        let server = self.settings.sync.server_url.trim().to_string();
        if server.is_empty() {
            self.sync_status = crate::sync::SyncStatus::SyncFailed;
            self.sync_message = "No sync server configured.".to_string();
            return;
        }
        self.sync_progression_to_save();
        let local = self.save_data.clone();
        let device_id = self.settings.sync.device_id.clone();
        let last_seen = self.sync_identity.last_remote_revision;
        self.sync_status = crate::sync::SyncStatus::Syncing;
        self.sync_message = "Syncing...".to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        self.sync_job = Some(rx);
        std::thread::spawn(move || {
            let res = (|| {
                let remote = crate::sync::fetch_remote(&server, &session.access_token)?;
                match crate::sync::decide(&local, remote.as_ref(), last_seen) {
                    crate::sync::SyncOutcome::Uploaded { revision } => {
                        crate::sync::upload_save(
                            &server,
                            &session.access_token,
                            &local,
                            &device_id,
                        )?;
                        Ok(SyncJobResult::Synced(
                            crate::sync::SyncOutcome::Uploaded { revision },
                            Some(revision),
                        ))
                    }
                    crate::sync::SyncOutcome::Downloaded { save, revision } => {
                        Ok(SyncJobResult::Synced(
                            crate::sync::SyncOutcome::Downloaded { save, revision },
                            Some(revision),
                        ))
                    }
                    crate::sync::SyncOutcome::Conflict(c) => Ok(SyncJobResult::Synced(
                        crate::sync::SyncOutcome::Conflict(c),
                        remote.map(|r| r.revision),
                    )),
                    crate::sync::SyncOutcome::Noop => Ok(SyncJobResult::Synced(
                        crate::sync::SyncOutcome::Noop,
                        remote.map(|r| r.revision),
                    )),
                }
            })();
            let _ = tx.send(res);
        });
    }

    async fn poll_sync_job(&mut self) {
        let Some(rx) = &self.sync_job else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(SyncJobResult::Linked(session))) => {
                self.sync_identity.account_id = Some(session.account_id.clone());
                self.sync_identity.account_label = Some(session.account_label.clone());
                crate::sync::save_session(&session);
                crate::sync::save_identity(&self.sync_identity);
                self.sync_status = crate::sync::SyncStatus::Connected;
                self.sync_message = "Account connected.".to_string();
                self.sync_job = None;
            }
            Ok(Ok(SyncJobResult::Synced(outcome, seen))) => {
                self.sync_identity.last_remote_revision =
                    seen.or(self.sync_identity.last_remote_revision);
                self.sync_last_unix = Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0),
                );
                match outcome {
                    crate::sync::SyncOutcome::Uploaded { .. } => {
                        self.sync_status = crate::sync::SyncStatus::Connected;
                        self.sync_message = "Local save uploaded.".to_string();
                    }
                    crate::sync::SyncOutcome::Downloaded { save, .. } => {
                        self.save_data = save;
                        self.progression.currency = self.save_data.currency;
                        self.progression.save_data = self.save_data.clone();
                        self.save_data.save().await;
                        self.show_continue = self.save_data.has_progress();
                        self.sync_status = crate::sync::SyncStatus::Connected;
                        self.sync_message = "Remote save downloaded.".to_string();
                    }
                    crate::sync::SyncOutcome::Conflict(c) => {
                        self.sync_conflict = Some(c);
                        self.sync_status = crate::sync::SyncStatus::ConflictDetected;
                        self.sync_message =
                            "Conflict: keep local or keep remote. Both copies are preserved."
                                .to_string();
                    }
                    crate::sync::SyncOutcome::Noop => {
                        self.sync_status = crate::sync::SyncStatus::Connected;
                        self.sync_message = "Already in sync.".to_string();
                    }
                }
                crate::sync::save_identity(&self.sync_identity);
                self.sync_job = None;
            }
            Ok(Err(e)) => {
                if e.starts_with("waiting for approval") {
                    self.sync_status = crate::sync::SyncStatus::Connecting;
                    self.sync_message = e;
                } else {
                    self.sync_status =
                        if e.contains("http") || e.contains("timed out") || e.contains("failed") {
                            crate::sync::SyncStatus::Offline
                        } else {
                            crate::sync::SyncStatus::SyncFailed
                        };
                    self.sync_message = e;
                }
                self.sync_job = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.sync_status = crate::sync::SyncStatus::SyncFailed;
                self.sync_message = "Sync worker stopped.".to_string();
                self.sync_job = None;
            }
        }
    }

    async fn draw_transition(&self) {
        // 150 ms crossfade through ink (fade out, switch at midpoint, fade in)
        let t = self.transition.progress;
        let alpha = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 } * 0.92;
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, alpha),
        );
    }
}

impl Transition {
    fn new() -> Self {
        Self {
            active: false,
            progress: 0.0,
            to: GameState::Splash,
            speed: 6.7,
            applied: false,
        }
    }

    fn new_with(_from: GameState, to: GameState, speed: f32) -> Self {
        Self {
            active: true,
            progress: 0.0,
            to,
            speed,
            applied: false,
        }
    }
}
