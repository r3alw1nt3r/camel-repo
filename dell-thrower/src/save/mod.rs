pub use crate::game::garage::{Cosmetic, DellModel, Equipment};
pub use crate::game::installation::{InitSystem, InstallationPhase, SavedGeneration};
pub use crate::game::progression::UpgradeCategory;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub trait Saveable {
    fn save_path() -> PathBuf;
}

pub const CURRENT_VERSION: u32 = 9;
pub const EXPORT_FORMAT: &str = "dell-thrower-2-save";
pub const EXPORT_FORMAT_VERSION: u32 = 1;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SaveData {
    pub version: u32,
    // bumped on every save. sync compares against the last agreed revision to
    // spot both-sides-edited conflicts, import warns before downgrading you.
    #[serde(default)]
    pub revision: u64,
    pub currency: u64,
    pub lifetime_currency: u64,
    pub total_throws: u64,
    pub best_distance: f32,
    pub best_score: u64,
    pub highest_combo: u32,
    pub upgrades: Vec<UpgradeSave>,
    pub unlocked_dells: Vec<DellModel>,
    pub equipped_dell: DellModel,
    pub equipment: Vec<Equipment>,
    pub equipped_equipment: Vec<Equipment>,
    pub cosmetics: Vec<Cosmetic>,
    pub equipped_cosmetics: Vec<Cosmetic>,
    pub achievements: Vec<AchievementSave>,
    pub statistics: Statistics,
    pub unlocked_modes: Vec<GameModeSave>,
    pub completed_bosses: Vec<BossType>,
    pub story_progress: StoryProgress,
    pub installation_complete: bool,
    // number of genuinely completed Haliade installations; skipped runs do not count
    #[serde(default)]
    pub installations_completed: u64,
    pub installation_phase: InstallationPhase,
    pub settings_version: u32,
    #[serde(default)]
    pub best_surfer_run: u64,
    // first-launch tutorial prompt: seen = the player already answered once
    #[serde(default)]
    pub tutorial_seen: bool,
    #[serde(default)]
    pub tutorial_completed: bool,
    // spare parts for the repair bench. starts stocked, bought with bolts
    #[serde(default)]
    pub repair_parts: u32,
    // the installed HaliadeSYS system, once installation really completed
    #[serde(default = "default_installed_hostname")]
    pub installed_hostname: String,
    #[serde(default)]
    pub installed_init: Option<InitSystem>,
    #[serde(default)]
    pub installed_constructs: Vec<String>,
    #[serde(default = "default_installed_bootloader")]
    pub installed_bootloader: String,
    #[serde(default = "default_installed_timezone")]
    pub installed_timezone: String,
    #[serde(default)]
    pub haliade_generations: Vec<SavedGeneration>,
    #[serde(default = "default_generation_current")]
    pub generation_current: usize,
}

fn default_installed_timezone() -> String {
    "UTC".to_string()
}

fn default_generation_current() -> usize {
    1
}

fn default_installed_bootloader() -> String {
    "limine".to_string()
}

fn default_installed_hostname() -> String {
    "haliade".to_string()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct UpgradeSave {
    pub category: UpgradeCategory,
    pub level: u32,
    pub purchased: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AchievementSave {
    pub id: String,
    pub unlocked: bool,
    pub progress: f32,
    pub unlocked_at: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Statistics {
    pub total_playtime: f64,
    pub throws_by_type: Vec<(String, u64)>,
    pub damage_dealt: f64,
    pub enemies_destroyed: u64,
    pub bosses_defeated: u32,
    pub times_died: u32,
    pub bolts_collected: u64,
    pub bolts_spent: u64,
    pub critical_hits: u64,
    pub perfect_throws: u64,
    #[serde(default)]
    pub visnux_coins: u64,
    #[serde(default)]
    pub machines_repaired: u64,
    #[serde(default)]
    pub machines_discarded: u64,
    #[serde(default)]
    pub faults_diagnosed: u64,
    #[serde(default)]
    pub parts_consumed: u64,
    #[serde(default)]
    pub repair_streak: u32,
    #[serde(default)]
    pub best_repair_streak: u32,
    #[serde(default)]
    pub total_repair_seconds: f64,
    #[serde(default)]
    pub defense_best_wave: u64,
    #[serde(default)]
    pub defense_kills: u64,
    #[serde(default)]
    pub defense_placed: u64,
    #[serde(default)]
    pub defense_upgrades: u64,
}

// kept only so pre-removal saves still load. the fights are gone, the data stays.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum BossType {
    BiosGuardian,
    UpdateLoop,
    DependencyHydra,
    BlueScreen,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum GameModeSave {
    Story,
    Endless,
    BossRush,
    Sandbox,
    InstallationChallenge,
    ThrowingRange,
    Surfers,
    RepairDells,
    DellDefense,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StoryProgress {
    pub current_chapter: u32,
    pub completed_chapters: Vec<u32>,
    pub current_mission: Option<String>,
    pub mission_progress: f32,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: CURRENT_VERSION,
            revision: 0,
            currency: 0,
            lifetime_currency: 0,
            total_throws: 0,
            best_distance: 0.0,
            best_score: 0,
            highest_combo: 0,
            upgrades: Vec::new(),
            unlocked_dells: vec![DellModel::Classic],
            equipped_dell: DellModel::Classic,
            equipment: Vec::new(),
            equipped_equipment: Vec::new(),
            cosmetics: Vec::new(),
            equipped_cosmetics: Vec::new(),
            achievements: Vec::new(),
            statistics: Statistics::default(),
            unlocked_modes: vec![
                GameModeSave::Story,
                GameModeSave::Endless,
                GameModeSave::Sandbox,
                GameModeSave::ThrowingRange,
                GameModeSave::Surfers,
                GameModeSave::RepairDells,
                GameModeSave::DellDefense,
            ],
            completed_bosses: Vec::new(),
            story_progress: StoryProgress::default(),
            installation_complete: false,
            installations_completed: 0,
            installation_phase: InstallationPhase::NotStarted,
            settings_version: 1,
            best_surfer_run: 0,
            tutorial_seen: false,
            tutorial_completed: false,
            repair_parts: 6,
            installed_hostname: default_installed_hostname(),
            installed_init: None,
            installed_constructs: Vec::new(),
            installed_bootloader: default_installed_bootloader(),
            installed_timezone: default_installed_timezone(),
            haliade_generations: Vec::new(),
            generation_current: 1,
        }
    }
}

impl Default for Statistics {
    fn default() -> Self {
        Self {
            total_playtime: 0.0,
            throws_by_type: Vec::new(),
            damage_dealt: 0.0,
            enemies_destroyed: 0,
            bosses_defeated: 0,
            times_died: 0,
            bolts_collected: 0,
            bolts_spent: 0,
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
        }
    }
}

impl Default for StoryProgress {
    fn default() -> Self {
        Self {
            current_chapter: 1,
            completed_chapters: Vec::new(),
            current_mission: None,
            mission_progress: 0.0,
        }
    }
}

impl SaveData {
    pub async fn load() -> Self {
        let path = Self::save_path();
        if path.exists() {
            if let Ok(data) = std::fs::read_to_string(&path) {
                if let Ok(mut save) = serde_json::from_str::<SaveData>(&data) {
                    save.migrate();
                    return save;
                }
            }
        }
        Self::default()
    }

    pub async fn save(&mut self) {
        self.revision = self.revision.saturating_add(1);
        let path = Self::save_path();
        if let Ok(data) = serde_json::to_string_pretty(self) {
            crate::platform::write_atomic(&path, &data).ok();
        }
    }

    fn save_path() -> PathBuf {
        crate::platform::data_dir().join("save.json")
    }

    pub(crate) fn migrate(&mut self) {
        if self.version < 1 {
            self.version = 1;
        }
        if self.version < 2 {
            self.version = 2;
            if !self.unlocked_modes.contains(&GameModeSave::Surfers) {
                self.unlocked_modes.push(GameModeSave::Surfers);
            }
        }
        if self.version < 3 {
            self.version = 3;
            // anyone with real progress already knows the ropes:
            // never ambush an existing player with the first-launch question
            if self.total_throws > 0 || self.lifetime_currency > 0 || self.installation_complete {
                self.tutorial_seen = true;
            }
        }
        if self.version < 4 {
            self.version = 4;
            if !self.unlocked_modes.contains(&GameModeSave::RepairDells) {
                self.unlocked_modes.push(GameModeSave::RepairDells);
            }
            if self.repair_parts == 0 {
                self.repair_parts = 6;
            }
            // legacy saves finished the story before counters existed
            if self.installation_complete && self.installations_completed == 0 {
                self.installations_completed = 1;
            }
        }
        if self.version < 5 {
            self.version = 5;
            if self.installed_hostname.is_empty() {
                self.installed_hostname = default_installed_hostname();
            }
        }
        if self.version < 7 {
            self.version = 7;
            if !self.unlocked_modes.contains(&GameModeSave::DellDefense) {
                self.unlocked_modes.push(GameModeSave::DellDefense);
            }
        }
        if self.version < 8 {
            // v8 is the android/sync era: same payload, revision counter added
            self.version = 8;
        }
        if self.version < 6 {
            self.version = 6;
            if self.installed_timezone.is_empty() {
                self.installed_timezone = default_installed_timezone();
            }
            if self.haliade_generations.is_empty() && self.installations_completed > 0 {
                self.haliade_generations
                    .push(crate::game::installation::SavedGeneration {
                        hostname: self.installed_hostname.clone(),
                        init: self.installed_init.unwrap_or(InitSystem::Openrc),
                        bootloader: self.installed_bootloader.clone(),
                    });
                self.generation_current = 1;
            }
        }
        if self.version < 9 {
            // alpha: endless + sandbox are for everyone now, old saves included
            self.version = 9;
            for mode in [GameModeSave::Endless, GameModeSave::Sandbox] {
                if !self.unlocked_modes.contains(&mode) {
                    self.unlocked_modes.push(mode);
                }
            }
        }
    }

    pub fn has_progress(&self) -> bool {
        self.lifetime_currency > 0 || self.total_throws > 0 || self.installation_complete
    }

    pub fn has_gameplay_progress(&self) -> bool {
        self.story_progress.current_chapter > 1 || !self.completed_bosses.is_empty()
    }

    pub fn add_currency(&mut self, amount: u64) {
        self.currency = self.currency.saturating_add(amount);
        self.lifetime_currency = self.lifetime_currency.saturating_add(amount);
        self.statistics.bolts_collected = self.statistics.bolts_collected.saturating_add(amount);
    }

    pub fn spend_currency(&mut self, amount: u64) -> bool {
        if self.currency >= amount {
            self.currency -= amount;
            self.statistics.bolts_spent = self.statistics.bolts_spent.saturating_add(amount);
            true
        } else {
            false
        }
    }

    pub fn record_throw(&mut self, distance: f32, score: u64, combo: u32, throw_type: &str) {
        self.total_throws += 1;
        if distance > self.best_distance {
            self.best_distance = distance;
        }
        if score > self.best_score {
            self.best_score = score;
        }
        if combo > self.highest_combo {
            self.highest_combo = combo;
        }

        if let Some(entry) = self
            .statistics
            .throws_by_type
            .iter_mut()
            .find(|(t, _)| t == throw_type)
        {
            entry.1 += 1;
        } else {
            self.statistics
                .throws_by_type
                .push((throw_type.to_string(), 1));
        }
    }

    pub fn record_critical(&mut self) {
        self.statistics.critical_hits += 1;
    }

    pub fn record_perfect_throw(&mut self) {
        self.statistics.perfect_throws += 1;
    }

    pub fn record_damage(&mut self, damage: f64) {
        self.statistics.damage_dealt += damage;
    }

    pub fn record_enemy_destroyed(&mut self) {
        self.statistics.enemies_destroyed += 1;
    }

    pub fn record_boss_defeated(&mut self, boss: BossType) {
        self.statistics.bosses_defeated += 1;
        if !self.completed_bosses.contains(&boss) {
            self.completed_bosses.push(boss);
        }
    }

    pub fn record_death(&mut self) {
        self.statistics.times_died += 1;
    }

    pub fn unlock_dell(&mut self, model: DellModel) {
        if !self.unlocked_dells.contains(&model) {
            self.unlocked_dells.push(model);
        }
    }

    pub fn unlock_equipment(&mut self, equipment: Equipment) {
        if !self.equipment.contains(&equipment) {
            self.equipment.push(equipment);
        }
    }

    pub fn unlock_cosmetic(&mut self, cosmetic: Cosmetic) {
        if !self.cosmetics.contains(&cosmetic) {
            self.cosmetics.push(cosmetic);
        }
    }

    pub fn equip_dell(&mut self, model: DellModel) {
        if self.unlocked_dells.contains(&model) {
            self.equipped_dell = model;
        }
    }

    pub fn equip_equipment(&mut self, equipment: Equipment) {
        if self.equipment.contains(&equipment) && !self.equipped_equipment.contains(&equipment) {
            self.equipped_equipment.push(equipment);
        }
    }

    pub fn unequip_equipment(&mut self, equipment: Equipment) {
        self.equipped_equipment.retain(|e| *e != equipment);
    }

    pub fn equip_cosmetic(&mut self, cosmetic: Cosmetic) {
        if self.cosmetics.contains(&cosmetic) && !self.equipped_cosmetics.contains(&cosmetic) {
            self.equipped_cosmetics.push(cosmetic);
        }
    }

    pub fn unequip_cosmetic(&mut self, cosmetic: Cosmetic) {
        self.equipped_cosmetics.retain(|c| *c != cosmetic);
    }

    pub fn unlock_mode(&mut self, mode: GameModeSave) {
        if !self.unlocked_modes.contains(&mode) {
            self.unlocked_modes.push(mode);
        }
    }

    pub fn update_achievement_progress(&mut self, id: &str, progress: f32) {
        if let Some(ach) = self.achievements.iter_mut().find(|a| a.id == id) {
            ach.progress = progress.clamp(0.0, 1.0);
            if ach.progress >= 1.0 && !ach.unlocked {
                ach.unlocked = true;
                ach.unlocked_at = Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                );
            }
        }
    }

    pub fn unlock_achievement(&mut self, id: &str) {
        if let Some(ach) = self.achievements.iter_mut().find(|a| a.id == id) {
            ach.unlocked = true;
            ach.progress = 1.0;
            ach.unlocked_at = Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
            );
        }
    }

    pub fn is_achievement_unlocked(&self, id: &str) -> bool {
        self.achievements.iter().any(|a| a.id == id && a.unlocked)
    }

    pub fn set_installation_complete(&mut self) {
        // duplicate protection: a completed installation counts exactly once
        if !self.installation_complete {
            self.installations_completed += 1;
        }
        self.installation_complete = true;
        self.installation_phase = InstallationPhase::Complete;
        self.unlock_mode(GameModeSave::InstallationChallenge);
        self.unlock_dell(DellModel::HaliadeEdition);
        self.unlock_dell(DellModel::Precision);
    }

    // skipping the whole story opens the menu without story rewards
    pub fn installation_count(&self) -> u64 {
        self.installations_completed
    }

    pub fn set_installation_skipped(&mut self) {
        self.installation_complete = true;
        self.installation_phase = InstallationPhase::Complete;
        self.unlock_mode(GameModeSave::InstallationChallenge);
    }

    pub fn record_surfer_run(&mut self, score: u64) {
        if score > self.best_surfer_run {
            self.best_surfer_run = score;
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn summary(&self) -> String {
        format!(
            "throws {} - bolts {} - installations {} - revision {}",
            self.total_throws, self.currency, self.installations_completed, self.revision
        )
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version > CURRENT_VERSION {
            return Err(format!(
                "save version {} is newer than this game understands ({CURRENT_VERSION})",
                self.version
            ));
        }
        if !self.best_distance.is_finite() || self.best_distance < 0.0 {
            return Err("save has an invalid best distance".to_string());
        }
        if self.installed_hostname.is_empty() || self.installed_hostname.len() > 63 {
            return Err("save has an invalid installed hostname".to_string());
        }
        Ok(())
    }

    // where exports land. settings shows this verbatim, keep it accurate.
    pub fn export_path() -> PathBuf {
        crate::platform::shared_dir().join("dell-thrower-2-save.json")
    }

    pub fn export_to(&self, path: &std::path::Path) -> Result<PathBuf, String> {
        let export = SaveExport::new(self);
        let text =
            serde_json::to_string_pretty(&export).map_err(|e| format!("serialize export: {e}"))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        std::fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))?;
        Ok(path.to_path_buf())
    }

    pub fn backup_current() -> Result<Option<PathBuf>, String> {
        Self::backup_at(&Self::save_path())
    }

    fn backup_at(path: &std::path::Path) -> Result<Option<PathBuf>, String> {
        if !path.exists() {
            return Ok(None);
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let backup = path.with_extension(format!("json.bak-{stamp}"));
        std::fs::copy(path, &backup).map_err(|e| format!("backup {}: {e}", backup.display()))?;
        Ok(Some(backup))
    }

    // swap in an imported save. the caller shows both summaries first; we
    // still take a backup here, an import must never eat the only copy.
    pub async fn apply_imported(&mut self, imported: SaveData) -> Result<PathBuf, String> {
        let backup = Self::backup_current()?.unwrap_or_else(|| Self::save_path());
        let landed = imported.revision.max(self.revision).saturating_add(1);
        *self = imported;
        self.revision = landed;
        self.save().await;
        Ok(backup)
    }
}

// export/import wrapper around the save. plain save.json imports too, why not.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SaveExport {
    pub format: String,
    pub format_version: u32,
    pub exported_at_unix: u64,
    pub revision: u64,
    pub save: SaveData,
}

impl SaveExport {
    pub fn new(save: &SaveData) -> Self {
        Self {
            format: EXPORT_FORMAT.to_string(),
            format_version: EXPORT_FORMAT_VERSION,
            exported_at_unix: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            revision: save.revision,
            save: save.clone(),
        }
    }

    pub fn payload_json(&self) -> String {
        serde_json::to_string(&self.save).unwrap_or_default()
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        if let Ok(export) = serde_json::from_str::<SaveExport>(text) {
            if export.format != EXPORT_FORMAT {
                return Err(format!("not a {EXPORT_FORMAT} export"));
            }
            if export.format_version > EXPORT_FORMAT_VERSION {
                return Err(format!(
                    "export format v{} is newer than this game understands (v{EXPORT_FORMAT_VERSION})",
                    export.format_version
                ));
            }
            let mut export = export;
            export.save.migrate();
            export.save.validate()?;
            return Ok(export);
        }
        // bare save.json from the data dir is a fine import too
        let mut save: SaveData =
            serde_json::from_str(text).map_err(|e| format!("not a valid save file: {e}"))?;
        save.migrate();
        save.validate()?;
        Ok(SaveExport::new(&save))
    }

    pub fn read_import(path: &std::path::Path) -> Result<Self, String> {
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        Self::parse(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_roundtrips_through_json() {
        let mut save = SaveData::default();
        save.add_currency(250);
        save.record_throw(12.5, 300, 2, "standard");
        save.unlock_dell(DellModel::XPS);
        save.equip_dell(DellModel::XPS);

        let json = serde_json::to_string(&save).unwrap();
        let loaded: SaveData = serde_json::from_str(&json).unwrap();

        assert_eq!(loaded.currency, 250);
        assert_eq!(loaded.lifetime_currency, 250);
        assert_eq!(loaded.total_throws, 1);
        assert_eq!(loaded.best_distance, 12.5);
        assert_eq!(loaded.best_score, 300);
        assert_eq!(loaded.equipped_dell, DellModel::XPS);
        assert!(loaded.unlocked_dells.contains(&DellModel::XPS));
    }

    #[test]
    fn currency_spend_and_stats() {
        let mut save = SaveData::default();
        assert!(!save.spend_currency(1));
        save.add_currency(100);
        assert!(save.spend_currency(40));
        assert_eq!(save.currency, 60);
        assert_eq!(save.statistics.bolts_spent, 40);

        save.record_damage(25.0);
        save.record_critical();
        save.record_perfect_throw();
        assert_eq!(save.statistics.damage_dealt, 25.0);
        assert_eq!(save.statistics.critical_hits, 1);
        assert_eq!(save.statistics.perfect_throws, 1);
    }

    #[test]
    fn migrate_bumps_old_version() {
        let mut save = SaveData::default();
        save.version = 0;
        save.migrate();
        assert_eq!(save.version, CURRENT_VERSION);
        assert_eq!(save.installed_hostname, "haliade");
        assert!(save.unlocked_modes.contains(&GameModeSave::RepairDells));
        assert!(save.unlocked_modes.contains(&GameModeSave::Endless));
        assert!(save.unlocked_modes.contains(&GameModeSave::Sandbox));
        assert_eq!(save.repair_parts, 6);
        assert!(save.unlocked_modes.contains(&GameModeSave::Surfers));
        // a save with no progress yet still gets the first-launch question
        assert!(!save.tutorial_seen);

        // a save with real progress is never ambushed by it again
        let mut veteran = SaveData::default();
        veteran.version = 2;
        veteran.total_throws = 12;
        veteran.migrate();
        assert_eq!(veteran.version, CURRENT_VERSION);
        assert!(veteran.tutorial_seen);
        assert!(!veteran.tutorial_completed);
    }

    #[test]
    fn installation_counter_counts_exactly_once() {
        let mut save = SaveData::default();
        assert_eq!(save.installation_count(), 0);
        save.set_installation_complete();
        assert_eq!(save.installation_count(), 1);
        // repeated completion callbacks must not double count
        save.set_installation_complete();
        assert_eq!(save.installation_count(), 1);
        assert!(save.installation_complete);
    }

    #[test]
    fn export_envelope_roundtrips_and_validates() {
        let mut save = SaveData::default();
        save.add_currency(42);
        save.revision = 9;
        let export = SaveExport::new(&save);
        let text = serde_json::to_string(&export).unwrap();
        let parsed = SaveExport::parse(&text).unwrap();
        assert_eq!(parsed.format, EXPORT_FORMAT);
        assert_eq!(parsed.revision, 9);
        assert_eq!(parsed.save.currency, 42);

        // bare save.json is accepted as well
        let bare = serde_json::to_string(&save).unwrap();
        assert_eq!(SaveExport::parse(&bare).unwrap().save.currency, 42);
    }

    #[test]
    fn export_parse_rejects_garbage_and_future_formats() {
        assert!(SaveExport::parse("hello").is_err());
        assert!(SaveExport::parse("{}").is_err());
        let mut save = SaveData::default();
        save.version = CURRENT_VERSION + 5;
        let text = serde_json::to_string(&SaveExport::new(&save)).unwrap();
        assert!(SaveExport::parse(&text).is_err());
        let mut save = SaveData::default();
        save.best_distance = f32::NAN;
        let text = serde_json::to_string(&SaveExport::new(&save)).unwrap();
        assert!(SaveExport::parse(&text).is_err());
    }

    #[test]
    fn backup_at_copies_existing_save_only() {
        let dir =
            std::env::temp_dir().join(format!("dell-thrower-backup-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("save.json");
        assert!(SaveData::backup_at(&path).unwrap().is_none());
        std::fs::write(&path, "{}").unwrap();
        let backup = SaveData::backup_at(&path).unwrap().expect("backup made");
        assert!(backup.exists());
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), "{}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn skipped_installation_does_not_count() {
        let mut save = SaveData::default();
        save.set_installation_skipped();
        // skipping is not a successful completion, so it must not count
        assert_eq!(save.installation_count(), 0);
    }

    #[test]
    fn installation_complete_unlocks_rewards() {
        let mut save = SaveData::default();
        save.set_installation_complete();
        assert!(save.installation_complete);
        assert!(save
            .unlocked_modes
            .contains(&GameModeSave::InstallationChallenge));
        assert!(save.unlocked_dells.contains(&DellModel::HaliadeEdition));
    }
}
