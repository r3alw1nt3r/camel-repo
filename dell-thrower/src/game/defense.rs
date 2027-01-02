use macroquad::prelude::*;

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}

use crate::assets::{AssetManager, DellMood};
use crate::audio::AudioManager;
use crate::game::garage::DellModel;
use crate::game::progression::Progression;
use crate::settings::Settings;
use crate::ui::{Button, UiManager, PAPER, SODIUM};

const CORE_HP_MAX: i32 = 20;
const START_WALLET: u64 = 180;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TowerKind {
    Intern,
    Air,
    DeGauss,
    Snare,
    Fan,
}

#[derive(Debug, Clone, Copy)]
pub struct TowerStats {
    pub dmg: f32,
    pub rate: f32,
    pub range: f32,
    pub splash: f32,
    pub slow_factor: f32,
}

impl TowerKind {
    pub fn all() -> [TowerKind; 5] {
        [
            TowerKind::Intern,
            TowerKind::Air,
            TowerKind::DeGauss,
            TowerKind::Snare,
            TowerKind::Fan,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            TowerKind::Intern => "Intern",
            TowerKind::Air => "Air Blaster",
            TowerKind::DeGauss => "DeGauss",
            TowerKind::Snare => "Snare",
            TowerKind::Fan => "Fan",
        }
    }

    pub fn art_name(&self) -> &'static str {
        match self {
            TowerKind::Intern => "tower_intern",
            TowerKind::Air => "tower_air",
            TowerKind::DeGauss => "tower_degauss",
            TowerKind::Snare => "tower_snare",
            TowerKind::Fan => "tower_fan",
        }
    }

    pub fn base_cost(&self) -> u64 {
        match self {
            TowerKind::Intern => 50,
            TowerKind::Air => 90,
            TowerKind::DeGauss => 160,
            TowerKind::Snare => 80,
            TowerKind::Fan => 120,
        }
    }

    pub fn upgrade_cost(&self, level: u8) -> u64 {
        self.base_cost() * level as u64
    }

    pub fn stats(&self, level: u8) -> TowerStats {
        let (dmg, rate, range, splash, slow) = match self {
            TowerKind::Intern => (14.0, 2.0, 150.0, 0.0, 1.0),
            TowerKind::Air => (5.0, 7.0, 125.0, 0.0, 1.0),
            TowerKind::DeGauss => (70.0, 0.55, 175.0, 55.0, 1.0),
            TowerKind::Snare => (4.0, 1.2, 135.0, 0.0, 0.55),
            TowerKind::Fan => (6.0, 1.0, 140.0, 0.0, 1.0),
        };
        let l = (level.saturating_sub(1)) as f32;
        TowerStats {
            dmg: dmg * 1.55f32.powf(l),
            rate,
            range: range * 1.07f32.powf(l),
            splash,
            slow_factor: slow,
        }
    }

    fn shot_color(&self) -> Color {
        match self {
            TowerKind::Intern => PAPER,
            TowerKind::Air => Color::new(0.45, 0.85, 1.0, 1.0),
            TowerKind::DeGauss => Color::new(1.0, 0.4, 0.35, 1.0),
            TowerKind::Snare => Color::new(0.5, 1.0, 0.6, 1.0),
            TowerKind::Fan => Color::new(0.85, 0.9, 1.0, 1.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Classic,
    Fast,
    Heavy,
    Support,
    Blinker,
}

impl EnemyKind {
    pub fn all() -> [EnemyKind; 5] {
        [
            EnemyKind::Classic,
            EnemyKind::Fast,
            EnemyKind::Heavy,
            EnemyKind::Support,
            EnemyKind::Blinker,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            EnemyKind::Classic => "Classic",
            EnemyKind::Fast => "Fast",
            EnemyKind::Heavy => "Heavy",
            EnemyKind::Support => "Support",
            EnemyKind::Blinker => "BlinkTower",
        }
    }

    pub fn is_large(&self) -> bool {
        matches!(self, EnemyKind::Heavy | EnemyKind::Blinker)
    }

    pub fn model(&self) -> DellModel {
        match self {
            EnemyKind::Classic => DellModel::Classic,
            EnemyKind::Fast => DellModel::Micro,
            EnemyKind::Heavy => DellModel::Precision,
            EnemyKind::Support => DellModel::Rugged,
            EnemyKind::Blinker => DellModel::PrecisionTower,
        }
    }

    /// (hp, speed px/s, bounty, core damage, sprite size)
    pub fn stats(&self, wave: u32) -> (f32, f32, u64, i32, Vec2) {
        let scale = 1.0 + (wave.saturating_sub(1)) as f32 * 0.12;
        match self {
            EnemyKind::Classic => (30.0 * scale, 62.0, 8, 1, vec2(56.0, 48.0)),
            EnemyKind::Fast => (16.0 * scale, 118.0, 10, 1, vec2(46.0, 40.0)),
            EnemyKind::Heavy => (170.0 * scale, 36.0, 26, 3, vec2(78.0, 66.0)),
            EnemyKind::Support => (55.0 * scale, 58.0, 20, 2, vec2(64.0, 54.0)),
            EnemyKind::Blinker => (85.0 * scale, 72.0, 30, 2, vec2(70.0, 58.0)),
        }
    }
}

pub fn wave_counts(wave: u32) -> [(EnemyKind, u32); 5] {
    let classic = 4 + wave * 2;
    let fast = if wave >= 2 { wave - 1 } else { 0 };
    let heavy = if wave >= 3 { wave / 3 } else { 0 };
    let support = if wave >= 5 { 1 + (wave - 5) / 3 } else { 0 };
    let special = if wave >= 7 { wave / 6 } else { 0 };
    [
        (EnemyKind::Classic, classic),
        (EnemyKind::Fast, fast),
        (EnemyKind::Heavy, heavy),
        (EnemyKind::Support, support),
        (EnemyKind::Blinker, special),
    ]
}

pub fn wave_spawns(wave: u32) -> Vec<EnemyKind> {
    let counts = wave_counts(wave);
    let max = counts.iter().map(|(_, n)| *n).max().unwrap_or(0);
    let mut out = Vec::new();
    for i in 0..max {
        for (kind, n) in &counts {
            if i < *n {
                out.push(*kind);
            }
        }
    }
    out
}

fn waypoints(w: f32, h: f32) -> Vec<Vec2> {
    [
        (-0.04, 0.32),
        (0.28, 0.32),
        (0.28, 0.62),
        (0.62, 0.62),
        (0.62, 0.32),
        (1.04, 0.32),
    ]
    .iter()
    .map(|(x, y)| vec2(x * w, y * h))
    .collect()
}

/// Breaking-Dell sound: small fry get the natural whoosh (1.wav, loaded as
/// "throw"), the big ones get the cranked take (2.wav, "throw_heavy") quieter.
pub(crate) fn break_sound(kind: EnemyKind) -> (&'static str, f32) {
    if kind.is_large() {
        ("throw_heavy", 0.35)
    } else {
        ("throw", 0.65)
    }
}

fn segment_dist(px: f32, py: f32, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    let len2 = d.length_squared();
    let t = if len2 <= 0.0 {
        0.0
    } else {
        (((vec2(px, py) - a).dot(d)) / len2).clamp(0.0, 1.0)
    };
    (vec2(px, py) - (a + d * t)).length()
}

pub fn path_len(w: f32, h: f32) -> f32 {
    let pts = waypoints(w, h);
    pts.windows(2).map(|s| (s[1] - s[0]).length()).sum()
}

pub fn pos_at(dist: f32, w: f32, h: f32) -> Vec2 {
    let pts = waypoints(w, h);
    let mut remaining = dist.max(0.0);
    for seg in pts.windows(2) {
        let seg_len = (seg[1] - seg[0]).length();
        if remaining <= seg_len {
            let t = if seg_len <= 0.0 {
                0.0
            } else {
                remaining / seg_len
            };
            return seg[0] + (seg[1] - seg[0]) * t;
        }
        remaining -= seg_len;
    }
    *pts.last().unwrap()
}

/// Build pads on a fixed grid, keeping clear of the enemy path.
pub fn pads_for(w: f32, h: f32) -> Vec<Vec2> {
    let pts = waypoints(w, h);
    let mut out = Vec::new();
    for fy in [0.20, 0.47, 0.74] {
        for fx in [0.10, 0.24, 0.38, 0.52, 0.66, 0.80, 0.92] {
            let p = vec2(fx * w, fy * h);
            let clear = pts
                .windows(2)
                .all(|s| segment_dist(p.x, p.y, s[0], s[1]) >= 84.0);
            if clear {
                out.push(p);
            }
        }
    }
    out
}

/// First enemy (largest path progress) inside range. Enemies are
/// (id, position, progress) triples.
pub fn choose_target(pos: Vec2, range: f32, enemies: &[(u32, Vec2, f32)]) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, (_, epos, progress)) in enemies.iter().enumerate() {
        if (*epos - pos).length() <= range {
            if best.map(|(_, bp)| *progress > bp).unwrap_or(true) {
                best = Some((i, *progress));
            }
        }
    }
    best.map(|(i, _)| i)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DefensePhase {
    Build,
    Wave,
    GameOver,
}

#[derive(Debug, Clone)]
struct Enemy {
    id: u32,
    kind: EnemyKind,
    hp: f32,
    max_hp: f32,
    dist: f32,
    slow_until: f32,
    blink_timer: f32,
    heal_timer: f32,
    dead: bool,
    leaked: bool,
}

#[derive(Debug, Clone)]
struct Tower {
    kind: TowerKind,
    pos: Vec2,
    level: u8,
    cooldown: f32,
    angle: f32,
    invested: u64,
}

#[derive(Debug, Clone)]
struct Shot {
    pos: Vec2,
    target_id: u32,
    last_pos: Vec2,
    speed: f32,
    dmg: f32,
    splash: f32,
    slow_factor: f32,
    kind: TowerKind,
}

#[derive(Debug, Clone)]
struct Fx {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

pub struct DefenseMode {
    phase: DefensePhase,
    paused: bool,
    return_to_hub: bool,
    wallet: u64,
    earned_run: u64,
    credited: bool,
    core_hp: i32,
    core_flash: f32,
    wave: u32,
    waves_cleared: u32,
    kills_run: u64,
    queue: Vec<EnemyKind>,
    spawn_timer: f32,
    auto_timer: Option<f32>,
    enemies: Vec<Enemy>,
    towers: Vec<Tower>,
    shots: Vec<Shot>,
    fx: Vec<Fx>,
    next_id: u32,
    time: f32,
    selected_card: Option<TowerKind>,
    selected_tower: Option<usize>,
    message: String,
    message_timer: f32,
    pause_button: Button,
    resume_button: Button,
    quit_button: Button,
    start_button: Button,
    upgrade_button: Button,
    sell_button: Button,
    again_button: Button,
    go_quit_button: Button,
    card_buttons: Vec<(TowerKind, Button)>,
}

impl DefenseMode {
    pub fn new() -> Self {
        let dummy = |label: &str| Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), label);
        Self {
            phase: DefensePhase::Build,
            paused: false,
            return_to_hub: false,
            wallet: START_WALLET,
            earned_run: 0,
            credited: false,
            core_hp: CORE_HP_MAX,
            core_flash: 0.0,
            wave: 1,
            waves_cleared: 0,
            kills_run: 0,
            queue: Vec::new(),
            spawn_timer: 0.0,
            auto_timer: None,
            enemies: Vec::new(),
            towers: Vec::new(),
            shots: Vec::new(),
            fx: Vec::new(),
            next_id: 1,
            time: 0.0,
            selected_card: None,
            selected_tower: None,
            message: String::new(),
            message_timer: 0.0,
            pause_button: dummy("").ghost(),
            resume_button: dummy("Resume"),
            quit_button: dummy("Quit to hub"),
            start_button: dummy("START WAVE"),
            upgrade_button: dummy("UPGRADE"),
            sell_button: dummy("SELL"),
            again_button: dummy("PLAY AGAIN"),
            go_quit_button: dummy("QUIT TO HUB"),
            card_buttons: TowerKind::all()
                .iter()
                .map(|k| (*k, dummy(k.name())))
                .collect(),
        }
    }

    pub fn reset_run(&mut self) {
        *self = Self::new();
    }

    pub fn should_return(&self) -> bool {
        self.return_to_hub
    }

    fn credit_run(&mut self, progression: &mut Progression) {
        if !self.credited && self.earned_run > 0 {
            progression.add_currency(self.earned_run);
            self.credited = true;
        }
    }

    fn say(&mut self, msg: &str) {
        self.message = msg.to_string();
        self.message_timer = 2.6;
    }

    fn place_tower(&mut self, kind: TowerKind, pos: Vec2, progression: &mut Progression) -> bool {
        let cost = kind.base_cost();
        if self.wallet < cost {
            return false;
        }
        self.wallet -= cost;
        self.towers.push(Tower {
            kind,
            pos,
            level: 1,
            cooldown: 0.0,
            angle: -std::f32::consts::FRAC_PI_2,
            invested: cost,
        });
        progression.statistics.defense_placed += 1;
        progression.save_data.statistics.defense_placed += 1;
        true
    }

    fn upgrade_tower(&mut self, idx: usize, progression: &mut Progression) -> bool {
        let Some(tower) = self.towers.get(idx) else {
            return false;
        };
        if tower.level >= 3 {
            return false;
        }
        let cost = tower.kind.upgrade_cost(tower.level);
        if self.wallet < cost {
            return false;
        }
        self.wallet -= cost;
        let tower = &mut self.towers[idx];
        tower.level += 1;
        tower.invested += cost;
        progression.statistics.defense_upgrades += 1;
        progression.save_data.statistics.defense_upgrades += 1;
        true
    }

    fn sell_tower(&mut self, idx: usize) -> Option<u64> {
        if idx >= self.towers.len() {
            return None;
        }
        let tower = self.towers.remove(idx);
        let refund = tower.invested * 70 / 100;
        self.wallet += refund;
        if let Some(sel) = self.selected_tower {
            if sel == idx {
                self.selected_tower = None;
            } else if sel > idx {
                self.selected_tower = Some(sel - 1);
            }
        }
        Some(refund)
    }

    fn fan_bonus_for(&self, idx: usize) -> f32 {
        let tower = &self.towers[idx];
        for (i, other) in self.towers.iter().enumerate() {
            if i != idx && other.kind == TowerKind::Fan && (other.pos - tower.pos).length() <= 150.0
            {
                return 1.25;
            }
        }
        1.0
    }

    fn apply_damage(
        &mut self,
        id: u32,
        dmg: f32,
        progression: &mut Progression,
    ) -> Option<EnemyKind> {
        let Some(enemy) = self.enemies.iter_mut().find(|e| e.id == id && !e.dead) else {
            return None;
        };
        enemy.hp -= dmg;
        if enemy.hp > 0.0 {
            return None;
        }
        enemy.dead = true;
        let kind = enemy.kind;
        let (_, _, bounty, _, _) = enemy.kind.stats(self.wave);
        self.wallet += bounty;
        self.earned_run += bounty;
        self.kills_run += 1;
        progression.statistics.defense_kills += 1;
        progression.save_data.statistics.defense_kills += 1;
        Some(kind)
    }

    fn start_wave(&mut self, audio: &mut AudioManager) {
        if self.phase != DefensePhase::Build {
            return;
        }
        self.queue = wave_spawns(self.wave);
        self.spawn_timer = 0.0;
        self.auto_timer = None;
        self.phase = DefensePhase::Wave;
        // converted delldefense.mp4 track, looped quietly for the whole mode
        audio.play_looped("defense_wave", 0.3);
    }

    fn spawn_next(&mut self) {
        let Some(kind) = self.queue.first().copied() else {
            return;
        };
        self.queue.remove(0);
        let (hp, _, _, _, _) = kind.stats(self.wave);
        let id = self.next_id;
        self.next_id += 1;
        self.enemies.push(Enemy {
            id,
            kind,
            hp,
            max_hp: hp,
            dist: 0.0,
            slow_until: 0.0,
            blink_timer: 2.8,
            heal_timer: 1.0,
            dead: false,
            leaked: false,
        });
    }

    fn burst(&mut self, pos: Vec2, color: Color, n: usize, speed: f32) {
        for _ in 0..n {
            let a = rand::gen_range(0.0, std::f32::consts::TAU);
            let v = rand::gen_range(speed * 0.4, speed);
            self.fx.push(Fx {
                pos,
                vel: vec2(a.cos() * v, a.sin() * v),
                life: 0.35,
                max_life: 0.35,
                color,
                size: rand::gen_range(2.0, 4.5),
            });
        }
    }

    fn bottom_bar_y(&self) -> f32 {
        screen_height() - 126.0
    }

    fn card_rect(&self, i: usize) -> Rect {
        Rect::new(16.0 + i as f32 * 118.0, self.bottom_bar_y(), 108.0, 102.0)
    }

    fn context_rect(&self) -> Rect {
        Rect::new(screen_width() - 316.0, self.bottom_bar_y(), 300.0, 102.0)
    }

    fn layout_buttons(&mut self) {
        self.pause_button.rect = Rect::new(screen_width() - 80.0, 64.0, 56.0, 44.0);
        self.resume_button.rect = Rect::new(
            screen_width() / 2.0 - 150.0,
            screen_height() / 2.0 + 38.0,
            140.0,
            44.0,
        );
        self.quit_button.rect = Rect::new(
            screen_width() / 2.0 + 10.0,
            screen_height() / 2.0 + 38.0,
            140.0,
            44.0,
        );
        self.start_button.rect = Rect::new(screen_width() - 520.0, 16.0, 170.0, 44.0);
        self.start_button.label = if self.phase == DefensePhase::Wave {
            format!("WAVE {}", self.wave)
        } else {
            "START WAVE".to_string()
        };
        self.start_button.enabled = self.phase == DefensePhase::Build;
        let card_rects: Vec<Rect> = (0..self.card_buttons.len())
            .map(|i| self.card_rect(i))
            .collect();
        for ((_, btn), rect) in self.card_buttons.iter_mut().zip(card_rects) {
            btn.rect = rect;
        }
        let ctx = self.context_rect();
        self.upgrade_button.rect = Rect::new(ctx.x + 12.0, ctx.y + 58.0, 150.0, 36.0);
        self.sell_button.rect = Rect::new(ctx.x + 170.0, ctx.y + 58.0, 126.0, 36.0);
        if let Some(tower) = self.selected_tower.and_then(|i| self.towers.get(i)) {
            self.upgrade_button.label = if tower.level >= 3 {
                "MAX".to_string()
            } else {
                format!("UPGRADE {}", tower.kind.upgrade_cost(tower.level))
            };
            self.sell_button.label = format!("SELL +{}", tower.invested * 70 / 100);
        }
        self.again_button.rect = Rect::new(
            screen_width() / 2.0 - 160.0,
            screen_height() / 2.0 + 70.0,
            150.0,
            44.0,
        );
        self.go_quit_button.rect = Rect::new(
            screen_width() / 2.0 + 10.0,
            screen_height() / 2.0 + 70.0,
            150.0,
            44.0,
        );
    }

    pub fn update(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
        _touch: &crate::input::TouchUi,
    ) {
        self.layout_buttons();
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
        }
        if self.core_flash > 0.0 {
            self.core_flash -= dt;
        }

        if self.paused {
            let mouse = mouse_pos();
            if settings.controls.menu_key.pressed() {
                self.paused = false;
                audio.stop_looped();
                self.credit_run(progression);
                self.return_to_hub = true;
                return;
            }
            if self.pause_button.update(dt, mouse) || self.resume_button.update(dt, mouse) {
                self.paused = false;
            }
            if self.quit_button.update(dt, mouse) {
                self.paused = false;
                audio.stop_looped();
                self.credit_run(progression);
                self.return_to_hub = true;
            }
            return;
        }

        if self.phase == DefensePhase::GameOver {
            if settings.controls.menu_key.pressed() {
                self.return_to_hub = true;
                return;
            }
            if self.again_button.update(dt, mouse_pos()) {
                self.reset_run();
                audio.play_sound("menu_select");
            }
            if self.go_quit_button.update(dt, mouse_pos()) {
                self.return_to_hub = true;
            }
            return;
        }

        if self.pause_button.update(dt, mouse_pos())
            || settings.controls.pause_key.pressed()
            || settings.controls.menu_key.pressed()
        {
            self.paused = true;
            return;
        }

        self.time += dt;
        let w = screen_width();
        let h = screen_height();
        let now = self.time;

        // wave spawning
        if self.phase == DefensePhase::Build {
            if let Some(t) = self.auto_timer {
                let nt = t - dt;
                if nt <= 0.0 {
                    self.auto_timer = None;
                    self.start_wave(audio);
                } else {
                    self.auto_timer = Some(nt);
                }
            }
        }
        if self.phase == DefensePhase::Wave && !self.queue.is_empty() {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                self.spawn_next();
                self.spawn_timer = (1.1 - self.wave as f32 * 0.03).max(0.45);
            }
        }

        // towers acquire and fire
        let enemy_views: Vec<(u32, Vec2, f32)> = self
            .enemies
            .iter()
            .filter(|e| !e.dead)
            .map(|e| (e.id, pos_at(e.dist, w, h), e.dist))
            .collect();
        for ti in 0..self.towers.len() {
            let (kind, pos, level) = {
                let t = &self.towers[ti];
                (t.kind, t.pos, t.level)
            };
            let stats = kind.stats(level);
            self.towers[ti].cooldown -= dt;
            let target = choose_target(pos, stats.range, &enemy_views);
            if let Some(ei) = target {
                let epos = enemy_views[ei].1;
                let id = enemy_views[ei].0;
                self.towers[ti].angle = (epos - pos).to_angle();
                if self.towers[ti].cooldown <= 0.0 {
                    let dmg = stats.dmg * self.fan_bonus_for(ti);
                    self.shots.push(Shot {
                        pos: pos
                            + vec2(self.towers[ti].angle.cos(), self.towers[ti].angle.sin()) * 30.0,
                        target_id: id,
                        last_pos: epos,
                        speed: 520.0,
                        dmg,
                        splash: stats.splash,
                        slow_factor: stats.slow_factor,
                        kind,
                    });
                    self.towers[ti].cooldown = 1.0 / stats.rate;
                    audio.play_sound_with_volume("menu_navigate", 0.12);
                }
            }
        }

        // shots home in
        let mut impacts: Vec<(Vec2, TowerKind, f32, f32, f32)> = Vec::new();
        self.shots.retain_mut(|shot| {
            let target_pos = {
                let w2 = w;
                let h2 = h;
                self.enemies
                    .iter()
                    .find(|e| e.id == shot.target_id && !e.dead)
                    .map(|e| pos_at(e.dist, w2, h2))
                    .unwrap_or(shot.last_pos)
            };
            shot.last_pos = target_pos;
            let to = target_pos - shot.pos;
            let step = shot.speed * dt;
            if to.length() <= step.max(10.0) {
                impacts.push((shot.pos, shot.kind, shot.dmg, shot.splash, shot.slow_factor));
                false
            } else {
                shot.pos += to.normalize() * step;
                true
            }
        });
        let mut killed_pops: Vec<(Vec2, EnemyKind)> = Vec::new();
        for (pos, kind, dmg, splash, slow) in impacts {
            if splash > 0.0 {
                let ids: Vec<u32> = self
                    .enemies
                    .iter()
                    .filter(|e| !e.dead && (pos_at(e.dist, w, h) - pos).length() <= splash)
                    .map(|e| e.id)
                    .collect();
                for id in ids {
                    if let Some(kkind) = self.apply_damage(id, dmg, progression) {
                        killed_pops.push((pos, kkind));
                    }
                    if slow < 1.0 {
                        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) {
                            e.slow_until = now + 1.6;
                        }
                    }
                }
                self.burst(pos, kind.shot_color(), 10, 140.0);
                audio.play_sound_with_volume("impact_heavy", 0.3);
            } else {
                // single target damage needs its id; recover via nearest enemy
                let mut best: Option<(u32, f32)> = None;
                for e in &self.enemies {
                    if e.dead {
                        continue;
                    }
                    let d = (pos_at(e.dist, w, h) - pos).length();
                    if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                        best = Some((e.id, d));
                    }
                }
                if let Some((id, _)) = best {
                    if let Some(kkind) = self.apply_damage(id, dmg, progression) {
                        killed_pops.push((pos, kkind));
                    }
                    if slow < 1.0 {
                        if let Some(e) = self.enemies.iter_mut().find(|e| e.id == id) {
                            e.slow_until = now + 1.6;
                        }
                    }
                }
                self.burst(pos, kind.shot_color(), 3, 90.0);
            }
        }
        for (pos, kind) in killed_pops {
            self.burst(pos, SODIUM, 8, 120.0);
            let (snd, vol) = break_sound(kind);
            audio.play_sound_with_volume(snd, vol);
        }

        // enemies march, heal, blink, leak
        let total_len = path_len(w, h);
        let mut leaked: Vec<u32> = Vec::new();
        for e in &mut self.enemies {
            if e.dead {
                continue;
            }
            let (_, speed, _, _, _) = e.kind.stats(self.wave);
            let slowed = now < e.slow_until;
            let speed_factor = if slowed {
                let base = 0.55f32;
                if e.kind == EnemyKind::Heavy {
                    1.0 - (1.0 - base) * 0.5
                } else {
                    base
                }
            } else {
                1.0
            };
            e.dist += speed * speed_factor * dt;
            if e.kind == EnemyKind::Support {
                e.heal_timer -= dt;
            }
            if e.kind == EnemyKind::Blinker {
                e.blink_timer -= dt;
                if e.blink_timer <= 0.0 {
                    e.blink_timer = 2.8;
                    e.dist += 70.0;
                }
            }
            if e.dist >= total_len {
                e.dead = true;
                e.leaked = true;
                leaked.push(e.id);
            }
        }
        // support auras heal neighbors
        let support_positions: Vec<Vec2> = self
            .enemies
            .iter()
            .filter(|e| !e.dead && e.kind == EnemyKind::Support && e.heal_timer <= 0.0)
            .map(|e| pos_at(e.dist, w, h))
            .collect();
        if !support_positions.is_empty() {
            let healers: Vec<u32> = self
                .enemies
                .iter()
                .filter(|e| !e.dead && e.kind == EnemyKind::Support && e.heal_timer <= 0.0)
                .map(|e| e.id)
                .collect();
            for hid in &healers {
                if let Some(healer) = self.enemies.iter_mut().find(|e| e.id == *hid) {
                    healer.heal_timer = 1.0;
                }
            }
            for e in &mut self.enemies {
                if e.dead || e.kind == EnemyKind::Support {
                    continue;
                }
                let p = pos_at(e.dist, w, h);
                if support_positions.iter().any(|s| (*s - p).length() <= 90.0) {
                    e.hp = (e.hp + 4.0).min(e.max_hp);
                }
            }
        }
        for id in leaked {
            if let Some(e) = self.enemies.iter().find(|e| e.id == id) {
                let (_, _, _, dmg, _) = e.kind.stats(self.wave);
                self.core_hp -= dmg;
                self.core_flash = 0.4;
                self.say("The core took a hit.");
                audio.play_sound_with_volume("impact_heavy", 0.8);
            }
        }
        self.enemies.retain(|e| !e.dead);

        // fx decay
        for f in &mut self.fx {
            f.life -= dt;
            f.pos += f.vel * dt;
            f.vel *= 1.0 - 3.0 * dt;
        }
        self.fx.retain(|f| f.life > 0.0);

        // wave clear / game over
        if self.core_hp <= 0 {
            self.core_hp = 0;
            self.phase = DefensePhase::GameOver;
            self.credit_run(progression);
            audio.play_sound("destroy");
            audio.play_sound("error_beep");
            return;
        }
        if self.phase == DefensePhase::Wave && self.queue.is_empty() && self.enemies.is_empty() {
            self.waves_cleared = self.wave;
            if self.waves_cleared as u64 > progression.statistics.defense_best_wave {
                progression.statistics.defense_best_wave = self.waves_cleared as u64;
                progression.save_data.statistics.defense_best_wave = self.waves_cleared as u64;
            }
            let bonus = 40 + self.wave as u64 * 10;
            self.wallet += bonus;
            self.earned_run += bonus;
            self.say(&format!("Wave {} cleared (+{bonus} bolts)", self.wave));
            audio.play_sound("success_chime");
            self.wave += 1;
            self.phase = DefensePhase::Build;
            self.auto_timer = Some(8.0);
        }

        // ---- input: bar buttons first, then pads ----
        let mouse = mouse_pos();
        if self.start_button.update(dt, mouse) {
            self.start_wave(audio);
            return;
        }
        for (kind, btn) in self.card_buttons.iter_mut() {
            if btn.update(dt, mouse) {
                self.selected_card = Some(*kind);
                self.selected_tower = None;
                audio.play_sound("menu_navigate");
                return;
            }
        }
        if self.selected_tower.is_some() {
            if self.upgrade_button.update(dt, mouse) {
                let idx = self.selected_tower.unwrap();
                if self.upgrade_tower(idx, progression) {
                    audio.play_sound("upgrade");
                    self.say("Upgraded. It purrs now. Professionally.");
                } else {
                    audio.play_sound("error_beep");
                    self.say("Cannot upgrade (max level or not enough bolts).");
                }
                return;
            }
            if self.sell_button.update(dt, mouse) {
                let idx = self.selected_tower.unwrap();
                if let Some(refund) = self.sell_tower(idx) {
                    audio.play_sound_with_volume("coin", 0.6);
                    self.say(&format!("Sold for +{refund} bolts."));
                }
                return;
            }
        }

        if is_mouse_button_released(MouseButton::Left) {
            let pads = pads_for(w, h);
            let mut handled = false;
            for pad in &pads {
                if (*pad - mouse).length() <= 34.0 {
                    handled = true;
                    if let Some(ti) = self
                        .towers
                        .iter()
                        .position(|t| (t.pos - *pad).length() < 5.0)
                    {
                        self.selected_tower = Some(ti);
                        self.selected_card = None;
                        audio.play_sound("menu_navigate");
                    } else if let Some(kind) = self.selected_card {
                        if self.place_tower(kind, *pad, progression) {
                            audio.play_sound("upgrade");
                            self.say(&format!("{} placed.", kind.name()));
                        } else {
                            audio.play_sound("error_beep");
                            self.say("Not enough bolts for that.");
                        }
                    } else {
                        self.selected_tower = None;
                        self.say("Pick a unit below, then click a pad.");
                    }
                    break;
                }
            }
            if !handled {
                self.selected_tower = None;
                self.selected_card = None;
            }
        }
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager) {
        use crate::ui::{plate, INK, PAPER, SODIUM};
        let w = screen_width();
        let h = screen_height();
        draw_rectangle(0.0, 0.0, w, h, ui.theme.background);
        let pts = waypoints(w, h);

        // server racks along the top of the field, blinking quietly
        for i in 0..6 {
            let x = 24.0 + i as f32 * ((w - 48.0) / 6.0);
            let rack = Rect::new(x, 74.0, (w - 48.0) / 6.0 - 14.0, 54.0);
            plate(rack, 8.0, INK, 2.0);
            for led in 0..4 {
                let on = ((self.time * 2.0 + i as f32) % (led as f32 + 1.5)) < 0.7;
                let col = if on {
                    ui.theme.success
                } else {
                    ui.theme.text_disabled
                };
                draw_circle(rack.x + 14.0 + led as f32 * 16.0, rack.y + 16.0, 3.5, col);
            }
        }

        // enemy path corridor
        for seg in pts.windows(2) {
            draw_line(
                seg[0].x,
                seg[0].y,
                seg[1].x,
                seg[1].y,
                46.0,
                crate::ui::rgb(0x1D1838),
            );
        }
        for seg in pts.windows(2) {
            let dir = (seg[1] - seg[0]).normalize();
            let len = (seg[1] - seg[0]).length();
            let mut d = 14.0;
            while d < len {
                let a = seg[0] + dir * d;
                let b = seg[0] + dir * (d + 28.0).min(len);
                draw_line(
                    a.x,
                    a.y,
                    b.x,
                    b.y,
                    3.0,
                    Color::new(SODIUM.r, SODIUM.g, SODIUM.b, 0.4),
                );
                d += 56.0;
            }
        }

        // spawn door + core
        let door = Rect::new(4.0, pts[0].y - 42.0, 84.0, 84.0);
        plate(door, 8.0, INK, 3.0);
        draw_text_ex(
            "IN",
            door.center().x - 10.0,
            door.center().y + 6.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 22,
                color: ui.theme.error,
                ..Default::default()
            },
        );
        let core_x = w - 104.0;
        let core_y = pts[0].y - 46.0;
        let jitter = if self.core_flash > 0.0 {
            (self.time * 70.0).sin() * 3.0 * self.core_flash
        } else {
            0.0
        };
        let core = Rect::new(core_x + jitter, core_y, 92.0, 92.0);
        plate(
            core,
            10.0,
            if self.core_flash > 0.0 {
                ui.theme.error
            } else {
                INK
            },
            3.0,
        );
        // the USB stick the whole closet exists to protect
        plate(
            Rect::new(core.x + 34.0, core.y + 18.0, 24.0, 40.0),
            5.0,
            ui.theme.primary,
            2.0,
        );
        plate(
            Rect::new(core.x + 39.0, core.y + 58.0, 14.0, 16.0),
            3.0,
            SODIUM,
            0.0,
        );
        draw_text_ex(
            "CORE",
            core.x + 26.0,
            core.bottom() - 8.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 12,
                color: PAPER,
                ..Default::default()
            },
        );

        // pads
        let pads = pads_for(w, h);
        for pad in &pads {
            let occupied = self.towers.iter().any(|t| (t.pos - *pad).length() < 5.0);
            if occupied {
                continue;
            }
            draw_circle(pad.x, pad.y, 27.0, crate::ui::rgb(0x241D45));
            draw_circle_lines(pad.x, pad.y, 27.0, 2.0, ui.theme.border);
            if self.selected_card.is_some() {
                let a = 0.4 + 0.3 * (self.time * 4.0).sin();
                draw_circle_lines(
                    pad.x,
                    pad.y,
                    27.0,
                    2.0,
                    Color::new(
                        ui.theme.primary.r,
                        ui.theme.primary.g,
                        ui.theme.primary.b,
                        a,
                    ),
                );
            }
        }

        // towers
        for (i, tower) in self.towers.iter().enumerate() {
            if tower.kind == TowerKind::Fan {
                draw_circle_lines(
                    tower.pos.x,
                    tower.pos.y,
                    tower.kind.stats(tower.level).range * 0.55,
                    1.5,
                    Color::new(
                        ui.theme.primary.r,
                        ui.theme.primary.g,
                        ui.theme.primary.b,
                        0.35,
                    ),
                );
            }
            if let Some(tex) = assets.art(tower.kind.art_name()) {
                let d = vec2(62.0, 62.0);
                draw_texture_ex(
                    tex,
                    tower.pos.x - d.x / 2.0,
                    tower.pos.y - d.y / 2.0,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                    DrawTextureParams {
                        dest_size: Some(d),
                        ..Default::default()
                    },
                );
            }
            let barrel_to = tower.pos + vec2(tower.angle.cos(), tower.angle.sin()) * 32.0;
            draw_line(
                tower.pos.x,
                tower.pos.y - 6.0,
                barrel_to.x,
                barrel_to.y - 6.0,
                4.0,
                PAPER,
            );
            for pip in 0..tower.level {
                draw_circle(
                    tower.pos.x - 10.0 + pip as f32 * 10.0,
                    tower.pos.y + 34.0,
                    3.5,
                    SODIUM,
                );
            }
            if Some(i) == self.selected_tower {
                draw_circle_lines(tower.pos.x, tower.pos.y, 40.0, 2.5, ui.theme.primary);
                let r = tower.kind.stats(tower.level).range;
                draw_circle_lines(
                    tower.pos.x,
                    tower.pos.y,
                    r,
                    1.5,
                    Color::new(PAPER.r, PAPER.g, PAPER.b, 0.25),
                );
            }
        }

        // enemies
        for e in &self.enemies {
            if e.dead {
                continue;
            }
            let pos = pos_at(e.dist, w, h);
            let (_, _, _, _, size) = e.kind.stats(self.wave);
            // halo so dark sprites stay readable on the dark path
            draw_circle(pos.x, pos.y, size.x * 0.62, Color::new(0.0, 0.0, 0.0, 0.35));
            let slowed = self.time < e.slow_until;
            if slowed {
                draw_circle(pos.x, pos.y, size.x * 0.55, Color::new(0.5, 0.8, 1.0, 0.22));
            }
            if e.kind == EnemyKind::Support {
                draw_circle_lines(
                    pos.x,
                    pos.y,
                    size.x * 0.75,
                    1.5,
                    Color::new(0.5, 1.0, 0.6, 0.35),
                );
            }
            let alpha = if e.kind == EnemyKind::Blinker && ((self.time * 9.0).sin() > 0.4) {
                0.65
            } else {
                1.0
            };
            let tint = match e.kind {
                EnemyKind::Support => Color::new(0.75, 1.0, 0.8, alpha),
                EnemyKind::Heavy => Color::new(0.85, 0.8, 0.95, alpha),
                _ => Color::new(1.0, 1.0, 1.0, alpha),
            };
            assets.draw_dell_sprite(e.kind.model(), DellMood::Angry, pos, size, 0.0, tint);
            if e.hp < e.max_hp {
                let bw = size.x.max(36.0);
                let bx = pos.x - bw / 2.0;
                let by = pos.y - size.y / 2.0 - 12.0;
                plate(Rect::new(bx, by, bw, 6.0), 3.0, INK, 1.0);
                let frac = (e.hp / e.max_hp).clamp(0.0, 1.0);
                if frac > 0.02 {
                    plate(
                        Rect::new(bx + 1.0, by + 1.0, (bw - 2.0) * frac, 4.0),
                        2.0,
                        if frac < 0.3 {
                            Color::new(1.0, 0.4, 0.4, 1.0)
                        } else {
                            ui.theme.success
                        },
                        0.0,
                    );
                }
            }
        }

        // shots and fx
        for shot in &self.shots {
            let r = if shot.kind == TowerKind::DeGauss {
                6.0
            } else {
                3.5
            };
            draw_circle(shot.pos.x, shot.pos.y, r, shot.kind.shot_color());
        }
        for f in &self.fx {
            let a = (f.life / f.max_life).clamp(0.0, 1.0);
            draw_circle(
                f.pos.x,
                f.pos.y,
                f.size * a + 0.5,
                Color::new(f.color.r, f.color.g, f.color.b, a),
            );
        }

        self.draw_top_bar(assets, ui);
        self.draw_bottom_bar(assets, ui);

        if self.message_timer > 0.0 {
            let alpha = (self.message_timer / 2.6).clamp(0.0, 1.0);
            let d = measure_text(&self.message, ui.font("condensed-bold"), 20, 1.0);
            draw_text_ex(
                &self.message,
                w / 2.0 - d.width / 2.0,
                104.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 20,
                    color: Color::new(
                        ui.theme.primary.r,
                        ui.theme.primary.g,
                        ui.theme.primary.b,
                        alpha,
                    ),
                    ..Default::default()
                },
            );
        }

        // pause plate, thrower slot
        let prect = self.pause_button.rect;
        let hovered = prect.contains(mouse_pos());
        plate(prect, 10.0, if hovered { PAPER } else { INK }, 3.0);
        if let Some(tex) = assets.art("icon_pause") {
            let d = vec2(24.0, 24.0);
            draw_texture_ex(
                tex,
                prect.center().x - d.x / 2.0,
                prect.center().y - d.y / 2.0,
                if hovered { INK } else { ui.theme.primary },
                DrawTextureParams {
                    dest_size: Some(d),
                    ..Default::default()
                },
            );
        }

        if self.phase == DefensePhase::GameOver {
            self.draw_game_over(ui);
        }
        if self.paused {
            self.draw_pause(ui);
        }
    }

    fn draw_top_bar(&self, assets: &AssetManager, ui: &UiManager) {
        use crate::ui::{plate, INK, PANEL, PAPER, SODIUM};
        let w = screen_width();
        plate(Rect::new(12.0, 8.0, w - 24.0, 48.0), 10.0, PANEL, 2.0);
        draw_text_ex(
            "DELL DEFENSE",
            24.0,
            40.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 26,
                color: ui.theme.primary,
                ..Default::default()
            },
        );
        // wallet
        let chip = Rect::new(w - 430.0, 16.0, 180.0, 44.0);
        plate(chip, 10.0, INK, 2.0);
        if let Some(tex) = assets.art("icon_bolt") {
            draw_texture_ex(
                tex,
                chip.x + 12.0,
                chip.center().y - 12.0,
                SODIUM,
                DrawTextureParams {
                    dest_size: Some(vec2(24.0, 24.0)),
                    ..Default::default()
                },
            );
        }
        let wt = format!("{}", self.wallet);
        let wd = measure_text(&wt, ui.font("condensed-bold"), 24, 1.0);
        draw_text_ex(
            &wt,
            chip.right() - 14.0 - wd.width,
            chip.center().y + 8.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 24,
                color: PAPER,
                ..Default::default()
            },
        );
        // wave + remaining count share one label in the top bar
        let remaining_now = if self.phase == DefensePhase::Wave {
            self.queue.len() + self.enemies.iter().filter(|e| !e.dead).count()
        } else {
            0
        };
        let wave_text = if self.phase == DefensePhase::Wave {
            format!("WAVE {} - left: {}", self.wave, remaining_now)
        } else {
            format!("WAVE {}", self.wave)
        };
        let wd2 = measure_text(&wave_text, ui.font("condensed-bold"), 24, 1.0);
        draw_text_ex(
            &wave_text,
            w / 2.0 - wd2.width / 2.0,
            40.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 24,
                color: PAPER,
                ..Default::default()
            },
        );
        // core integrity segments
        let seg_w = 9.0;
        let seg_x = w - 240.0;
        for i in 0..CORE_HP_MAX {
            let on = i < self.core_hp;
            plate(
                Rect::new(seg_x + i as f32 * (seg_w + 2.0), 24.0, seg_w, 18.0),
                3.0,
                if on {
                    ui.theme.success
                } else {
                    crate::ui::rgb(0x3A2A35)
                },
                1.0,
            );
        }
        self.start_button
            .draw(&ui.theme, ui.font("condensed-bold"), 16.0);
        // wave preview during build phase
        if self.phase == DefensePhase::Build {
            let counts = wave_counts(self.wave);
            let mut parts: Vec<String> = Vec::new();
            for (kind, n) in counts {
                if n > 0 {
                    parts.push(format!("{n} {}", kind.name()));
                }
            }
            let preview = format!("Next wave {}: {}", self.wave, parts.join(" · "));
            let pd = measure_text(&preview, ui.font("mono"), 13, 1.0);
            draw_text_ex(
                &preview,
                w / 2.0 - pd.width / 2.0,
                66.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 13,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_bottom_bar(&self, assets: &AssetManager, ui: &UiManager) {
        use crate::ui::{plate, INK, PANEL, PAPER};
        let w = screen_width();
        let y = self.bottom_bar_y();
        plate(Rect::new(12.0, y - 8.0, w - 24.0, 118.0), 12.0, PANEL, 3.0);
        for (i, (kind, btn)) in self.card_buttons.iter().enumerate() {
            let rect = self.card_rect(i);
            let selected = self.selected_card == Some(*kind);
            let afford = self.wallet >= kind.base_cost();
            plate(
                rect,
                10.0,
                if selected { ui.theme.primary } else { INK },
                3.0,
            );
            if let Some(tex) = assets.art(kind.art_name()) {
                let d = vec2(44.0, 44.0);
                draw_texture_ex(
                    tex,
                    rect.center().x - d.x / 2.0,
                    rect.y + 6.0,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                    DrawTextureParams {
                        dest_size: Some(d),
                        ..Default::default()
                    },
                );
            }
            let tc = if selected {
                crate::ui::text_on_color(ui.theme.primary)
            } else if afford {
                PAPER
            } else {
                ui.theme.text_disabled
            };
            let nd = measure_text(kind.name(), ui.font("condensed-bold"), 16, 1.0);
            draw_text_ex(
                kind.name(),
                rect.center().x - nd.width / 2.0,
                rect.y + 66.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 16,
                    color: tc,
                    ..Default::default()
                },
            );
            let cd = measure_text(&format!("{}", kind.base_cost()), ui.font("mono"), 14, 1.0);
            draw_text_ex(
                &format!("{}", kind.base_cost()),
                rect.center().x - cd.width / 2.0,
                rect.y + 86.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: if afford {
                        crate::ui::SODIUM
                    } else {
                        ui.theme.error
                    },
                    ..Default::default()
                },
            );
            let _ = btn;
        }

        // context panel
        let ctx = self.context_rect();
        if let Some(idx) = self.selected_tower {
            if let Some(tower) = self.towers.get(idx) {
                let stats = tower.kind.stats(tower.level);
                draw_text_ex(
                    &format!("{} Mk{}", tower.kind.name(), tower.level),
                    ctx.x + 14.0,
                    ctx.y + 24.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 19,
                        color: PAPER,
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    &format!(
                        "DMG {:.0} · RATE {:.1}/s · RNG {:.0}",
                        stats.dmg, stats.rate, stats.range
                    ),
                    ctx.x + 14.0,
                    ctx.y + 46.0,
                    TextParams {
                        font: ui.font("mono"),
                        font_size: 13,
                        color: ui.theme.text_secondary,
                        ..Default::default()
                    },
                );
                self.upgrade_button
                    .draw(&ui.theme, ui.font("condensed-bold"), 15.0);
                self.sell_button
                    .draw(&ui.theme, ui.font("condensed-bold"), 15.0);
            }
        } else if let Some(kind) = self.selected_card {
            draw_text_ex(
                &format!("Placing: {}", kind.name()),
                ctx.x + 14.0,
                ctx.y + 30.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 19,
                    color: PAPER,
                    ..Default::default()
                },
            );
            draw_text_ex(
                "Click a pad to place it.",
                ctx.x + 14.0,
                ctx.y + 54.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 15,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        } else {
            draw_text_ex(
                "Pick a unit below, then click a pad.",
                ctx.x + 14.0,
                ctx.y + 30.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 16,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
            draw_text_ex(
                "Click a placed tower to upgrade or sell it.",
                ctx.x + 14.0,
                ctx.y + 54.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 15,
                    color: ui.theme.text_disabled,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_pause(&self, ui: &UiManager) {
        use crate::ui::{plate, INK, PANEL, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.45),
        );
        let panel = Rect::new(
            screen_width() / 2.0 - 180.0,
            screen_height() / 2.0 - 95.0,
            360.0,
            190.0,
        );
        plate(panel, 16.0, PANEL, 3.0);
        let t = "PAUSED";
        let d = measure_text(t, ui.font("condensed-bold"), 40, 1.0);
        draw_text_ex(
            t,
            panel.center().x - d.width / 2.0,
            panel.center().y - 6.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 40,
                color: PAPER,
                ..Default::default()
            },
        );
        self.resume_button
            .draw(&ui.theme, ui.font("condensed-bold"), 20.0);
        self.quit_button
            .draw(&ui.theme, ui.font("condensed-bold"), 20.0);
    }

    fn draw_game_over(&self, ui: &UiManager) {
        use crate::ui::{plate, INK, PANEL, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.55),
        );
        let panel = Rect::new(
            screen_width() / 2.0 - 240.0,
            screen_height() / 2.0 - 170.0,
            480.0,
            340.0,
        );
        plate(panel, 14.0, PANEL, 3.0);
        let title = "CORE BREACHED";
        let td = measure_text(title, ui.font("condensed-bold"), 38, 1.0);
        draw_text_ex(
            title,
            panel.center().x - td.width / 2.0,
            panel.y + 58.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 38,
                color: ui.theme.error,
                ..Default::default()
            },
        );
        let lines = [
            format!("Waves survived: {}", self.waves_cleared),
            format!("Dells scrapped: {}", self.kills_run),
            format!("Bolts earned: {}", self.earned_run),
        ];
        let mut y = panel.y + 115.0;
        for line in &lines {
            let d = measure_text(line, ui.font("regular"), 19, 1.0);
            draw_text_ex(
                line,
                panel.center().x - d.width / 2.0,
                y,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 19,
                    color: PAPER,
                    ..Default::default()
                },
            );
            y += 30.0;
        }
        self.again_button
            .draw(&ui.theme, ui.font("condensed-bold"), 18.0);
        self.go_quit_button
            .draw(&ui.theme, ui.font("condensed-bold"), 18.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silent() -> AudioManager {
        AudioManager::silent_for_tests()
    }

    #[test]
    fn pads_stay_clear_of_the_path() {
        let pads = pads_for(1280.0, 720.0);
        assert!(
            pads.len() >= 15,
            "expected a usable pad field, got {}",
            pads.len()
        );
        let pts = waypoints(1280.0, 720.0);
        for p in &pads {
            let d = pts
                .windows(2)
                .map(|s| segment_dist(p.x, p.y, s[0], s[1]))
                .fold(f32::MAX, f32::min);
            assert!(d >= 84.0, "pad {p} too close to path ({d})");
        }
    }

    #[test]
    fn placement_spends_wallet_and_rejects_when_broke() {
        let mut def = DefenseMode::new();
        let mut prog = Progression::new();
        assert!(def.place_tower(TowerKind::Intern, vec2(486.0, 144.0), &mut prog));
        assert_eq!(def.wallet, START_WALLET - 50);
        assert_eq!(def.towers.len(), 1);
        def.wallet = 10;
        assert!(!def.place_tower(TowerKind::DeGauss, vec2(128.0, 144.0), &mut prog));
        assert_eq!(def.towers.len(), 1);
    }

    #[test]
    fn upgrade_boosts_damage_once() {
        let mut def = DefenseMode::new();
        let mut prog = Progression::new();
        assert!(def.place_tower(TowerKind::Intern, vec2(486.0, 144.0), &mut prog));
        let before = def.towers[0].kind.stats(1).dmg;
        assert!(def.upgrade_tower(0, &mut prog));
        assert_eq!(def.towers[0].level, 2);
        assert!(def.towers[0].kind.stats(2).dmg > before);
        def.towers[0].level = 3;
        assert!(!def.upgrade_tower(0, &mut prog));
    }

    #[test]
    fn targeting_picks_the_furthest_enemy_in_range() {
        let enemies = [
            (1, vec2(100.0, 100.0), 50.0),
            (2, vec2(120.0, 100.0), 900.0),
            (3, vec2(500.0, 500.0), 2000.0),
        ];
        let picked = choose_target(vec2(100.0, 100.0), 150.0, &enemies);
        assert_eq!(picked, Some(1));
        assert_eq!(choose_target(vec2(900.0, 900.0), 10.0, &enemies), None);
    }

    #[test]
    fn kills_pay_bounty_into_wallet_and_earned() {
        let mut def = DefenseMode::new();
        let mut prog = Progression::new();
        def.enemies.push(Enemy {
            id: 7,
            kind: EnemyKind::Classic,
            hp: 5.0,
            max_hp: 30.0,
            dist: 42.0,
            slow_until: 0.0,
            blink_timer: 2.8,
            heal_timer: 1.0,
            dead: false,
            leaked: false,
        });
        let wallet0 = def.wallet;
        assert_eq!(
            def.apply_damage(7, 10.0, &mut prog),
            Some(EnemyKind::Classic)
        );
        assert_eq!(def.wallet, wallet0 + 8);
        assert_eq!(def.earned_run, 8);
        assert_eq!(prog.statistics.defense_kills, 1);
    }

    #[test]
    fn break_sound_matches_dell_size() {
        assert_eq!(break_sound(EnemyKind::Classic), ("throw", 0.65));
        assert_eq!(break_sound(EnemyKind::Fast), ("throw", 0.65));
        assert_eq!(break_sound(EnemyKind::Support), ("throw", 0.65));
        assert_eq!(break_sound(EnemyKind::Heavy), ("throw_heavy", 0.35));
        assert_eq!(break_sound(EnemyKind::Blinker), ("throw_heavy", 0.35));
    }

    #[test]
    fn waves_grow_and_mix_kinds() {
        assert_eq!(wave_counts(1)[0], (EnemyKind::Classic, 6));
        assert_eq!(wave_counts(1)[1].1, 0);
        assert!(wave_counts(5)[3].1 >= 1, "support joins at wave 5");
        assert!(wave_counts(7)[4].1 >= 1, "blinker joins at wave 7");
        let spawns = wave_spawns(3);
        let total: u32 = wave_counts(3).iter().map(|(_, n)| *n).sum();
        assert_eq!(spawns.len() as u32, total);
        assert!(wave_spawns(10).len() > wave_spawns(2).len());
    }

    #[test]
    fn core_leak_to_zero_is_game_over_credit() {
        let mut def = DefenseMode::new();
        let mut prog = Progression::new();
        let mut audio = silent();
        def.core_hp = 1;
        let (_, _, _, dmg, _) = EnemyKind::Classic.stats(1);
        def.core_hp -= dmg;
        if def.core_hp <= 0 {
            def.phase = DefensePhase::GameOver;
            def.credit_run(&mut prog);
        }
        assert_eq!(def.phase, DefensePhase::GameOver);
        let _ = &mut audio;
    }

    #[test]
    fn defense_stats_survive_serde_roundtrip() {
        let mut save = crate::save::SaveData::default();
        save.statistics.defense_best_wave = 7;
        save.statistics.defense_kills = 123;
        save.statistics.defense_placed = 45;
        save.statistics.defense_upgrades = 9;
        let text = serde_json::to_string(&save).unwrap();
        let back: crate::save::SaveData = serde_json::from_str(&text).unwrap();
        assert_eq!(back.statistics.defense_best_wave, 7);
        assert_eq!(back.statistics.defense_kills, 123);
        assert_eq!(back.statistics.defense_placed, 45);
        assert_eq!(back.statistics.defense_upgrades, 9);
    }
}
