use macroquad::prelude::*;

use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::garage::{Cosmetic, DellModel, Equipment};
use crate::game::progression::Progression;
use crate::physics::{PhysicsConfig, ProjectileState};
use crate::save::SaveData;
use crate::settings::Settings;
use crate::ui::{plate, rgb, Button, UiManager, View, INK, PAPER, SODIUM};

const GROUND_Y: f32 = 560.0;
const PLAYER_X: f32 = 300.0;
const GRAVITY: f32 = 2400.0;
const ENVIRONMENTS: [&str; 5] = [
    "Office",
    "Server closet",
    "Loading dock",
    "Rooftop",
    "Car park",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SurferPhase {
    Running,
    Caught,
    ReviveOffer,
    AdPlaying,
    FinalThrow,
    Result,
}

pub const AD_PATH: &str = "assets/video/ad_revive.mp4";
pub const CREDIT_REVIVE_COST: u64 = 150;
// the ad revive stays parked until a real Dell video lands at AD_PATH.
// the button is not drawn and no message pretends otherwise.
pub const AD_REVIVE_ENABLED: bool = false;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ObstacleKind {
    Chair,
    Cable,
    Desk,
    Crate,
    Spill,
}

#[derive(Debug, Clone, Copy)]
struct Obstacle {
    kind: ObstacleKind,
    x: f32,
    broken: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PickupKind {
    Bolt,
    Ram,
    Golden,
    Visnux,
}

#[derive(Debug, Clone, Copy)]
struct Pickup {
    kind: PickupKind,
    x: f32,
    y: f32,
    taken: bool,
    phase: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PatternKind {
    Trail,
    ChairArc,
    CableLow,
    DeskSlide,
    GapJump,
    SpillArc,
    CrateArc,
    Combo,
}

#[derive(Debug, Clone, Copy)]
pub struct SurferResult {
    pub run_metres: f32,
    pub bolts: u64,
    pub throw_metres: f32,
    pub total: u64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SurferInput {
    pub hop_pressed: bool,
    pub glide_held: bool,
    pub down_held: bool,
    pub down_pressed: bool,
}

pub struct DellerSurfers {
    phase: SurferPhase,
    model: DellModel,
    time: f32,
    distance_px: f32,
    speed: f32,
    player_y: f32,
    vel_y: f32,
    grounded: bool,
    standing_top: Option<f32>,
    sliding: bool,
    gliding: bool,
    slamming: bool,
    hops_left: u8,
    battery: f32,
    battery_cap: f32,
    battery_base: f32,
    prev_sliding: bool,
    equipped_cosmetics: Vec<Cosmetic>,
    gap_segments: i32,
    max_segments: i32,
    clean_timer: f32,
    invuln_timer: f32,
    stumble_timer: f32,
    obstacles: Vec<Obstacle>,
    pickups: Vec<Pickup>,
    gaps: Vec<(f32, f32)>,
    jump_buffer: f32,
    coyote: f32,
    frontflip_timer: f32,
    last_hop_press: Option<f32>,
    dust: Vec<(f32, f32, f32)>,
    dust_timer: f32,
    pickup_fx: Vec<(f32, f32, f32)>,
    next_pattern_x: f32,
    next_ram_x: f32,
    next_golden_x: f32,
    bolts: u64,
    ram_sticks: u8,
    ram_timer: f32,
    score: f32,
    caught_timer: f32,
    final_timer: f32,
    final_proj: Option<ProjectileState>,
    result: Option<SurferResult>,
    credit_revive_used: bool,
    ad_available: bool,
    ad_used: bool,
    ad_child: Option<std::process::Child>,
    ad_unavailable: bool,
    revive_message: Option<String>,
    rewarded: bool,
    tutorial: bool,
    tut_stage: u8,
    tut_done: bool,
    tut_target_x: f32,
    tut_stage_bolts: u64,
    tut_timer: f32,
    tut_airborne_over: bool,
    tut_slid_over: bool,
    tut_crate_broken: bool,
    tut_message: String,
    result_saw_press: bool,
    final_sound_done: bool,
    return_to_hub: bool,
    paused: bool,
    pause_button: Button,
    resume_button: Button,
    quit_button: Button,
    next_tree_x: f32,
    tree_coins_run: u64,
}

impl DellerSurfers {
    pub fn new(model: DellModel) -> Self {
        let max_segments = if model == DellModel::Precision { 4 } else { 3 };
        let battery_cap = if model == DellModel::Latitude {
            130.0
        } else {
            100.0
        };
        Self {
            phase: SurferPhase::Running,
            model,
            time: 0.0,
            distance_px: 0.0,
            speed: 420.0,
            player_y: GROUND_Y,
            vel_y: 0.0,
            grounded: true,
            standing_top: None,
            sliding: false,
            gliding: false,
            slamming: false,
            hops_left: 0,
            battery: battery_cap,
            battery_cap,
            battery_base: battery_cap,
            prev_sliding: false,
            equipped_cosmetics: Vec::new(),
            gap_segments: max_segments,
            max_segments,
            clean_timer: 0.0,
            invuln_timer: 0.0,
            stumble_timer: 0.0,
            obstacles: Vec::new(),
            pickups: Vec::new(),
            gaps: Vec::new(),
            jump_buffer: 0.0,
            coyote: 0.0,
            frontflip_timer: 0.0,
            last_hop_press: None,
            dust: Vec::new(),
            dust_timer: 0.0,
            pickup_fx: Vec::new(),
            next_pattern_x: 900.0,
            next_ram_x: 2400.0,
            next_golden_x: 9000.0,
            next_tree_x: 22000.0,
            bolts: 0,
            ram_sticks: 0,
            ram_timer: 0.0,
            score: 0.0,
            caught_timer: 0.0,
            final_timer: 0.0,
            final_proj: None,
            result: None,
            credit_revive_used: false,
            ad_available: rand::gen_range(0.0_f32, 1.0) < 0.15,
            ad_used: false,
            ad_child: None,
            ad_unavailable: false,
            revive_message: None,
            rewarded: false,
            tutorial: false,
            tut_stage: 0,
            tut_done: false,
            tut_target_x: 0.0,
            tut_stage_bolts: 0,
            tut_timer: 0.0,
            tut_airborne_over: false,
            tut_slid_over: false,
            tut_crate_broken: false,
            tut_message: String::new(),
            result_saw_press: false,
            final_sound_done: false,
            return_to_hub: false,
            paused: false,
            pause_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "").ghost(),
            resume_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Resume"),
            quit_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Quit to hub"),
            tree_coins_run: 0,
        }
    }

    pub fn reset(&mut self, model: DellModel) {
        *self = Self::new(model);
    }

    pub fn new_tutorial(model: DellModel) -> Self {
        let mut s = Self::new(model);
        s.tutorial = true;
        s.setup_tutorial_stage(0);
        s
    }

    pub fn is_tutorial(&self) -> bool {
        self.tutorial
    }

    pub fn tutorial_finished(&self) -> bool {
        self.tutorial && self.tut_done
    }

    // one stage at a time: reset the world, place the lesson, give the player room
    fn setup_tutorial_stage(&mut self, stage: u8) {
        self.tut_stage = stage;
        self.obstacles.clear();
        self.pickups.retain(|p| p.kind == PickupKind::Visnux);
        self.gaps.clear();
        self.tut_airborne_over = false;
        self.tut_slid_over = false;
        self.tut_crate_broken = false;
        self.tut_stage_bolts = self.bolts;
        let x = self.distance_px + 650.0;
        match stage {
            0 => {
                self.tut_target_x = x + 190.0;
                self.spawn_pattern(PatternKind::ChairArc, x);
            }
            1 => {
                self.tut_target_x = x + 230.0;
                self.spawn_pattern(PatternKind::DeskSlide, x);
            }
            2 => {
                self.tut_target_x = x + 400.0;
                self.spawn_pattern(PatternKind::GapJump, x);
            }
            3 => {
                self.tut_target_x = x + 230.0;
                self.spawn_pattern(PatternKind::CrateArc, x);
            }
            4 => {
                self.tut_target_x = x + 420.0;
                self.spawn_pattern(PatternKind::Trail, x);
            }
            _ => {
                // final stage: nothing to dodge, just keep moving with Haliade close
                self.tut_target_x = self.distance_px + 2600.0;
                self.gap_segments = (self.max_segments - 1).max(1);
            }
        }
        self.next_pattern_x = self.distance_px + 4000.0;
    }

    fn advance_tutorial(&mut self, audio: &mut AudioManager) {
        audio.play_sound("success_chime");
        if self.tut_stage >= 5 {
            self.tut_done = true;
        } else {
            self.setup_tutorial_stage(self.tut_stage + 1);
        }
    }

    fn tutorial_step(&mut self, dt: f32, audio: &mut AudioManager) {
        // endless runs have no lessons. without this guard the stage machine
        // kept resetting the world (and eating pickups) during normal play.
        if !self.tutorial || self.tut_done {
            return;
        }
        if !self.grounded {
            self.tut_airborne_over = true;
        }
        // missed lesson? put the example back out front instead of an empty corridor
        match self.tut_stage {
            0 => {
                if self.distance_px > self.tut_target_x + 280.0 {
                    if self.tut_airborne_over {
                        self.advance_tutorial(audio);
                    } else {
                        self.tut_message = "Hop it this time!".to_string();
                        self.tut_timer = 1.4;
                        self.setup_tutorial_stage(0);
                    }
                }
            }
            1 => {
                if self.sliding && (self.distance_px - self.tut_target_x).abs() < 110.0 {
                    self.tut_slid_over = true;
                }
                if self.distance_px > self.tut_target_x + 280.0 {
                    if self.tut_slid_over {
                        self.advance_tutorial(audio);
                    } else {
                        self.tut_message = "Slide under it!".to_string();
                        self.tut_timer = 1.4;
                        self.setup_tutorial_stage(1);
                    }
                }
            }
            2 => {
                if self.distance_px > self.tut_target_x + 170.0 && self.tut_airborne_over {
                    self.advance_tutorial(audio);
                }
            }
            3 => {
                if self.tut_crate_broken {
                    self.advance_tutorial(audio);
                } else if self.distance_px > self.tut_target_x + 420.0 {
                    self.tut_message = "Slam it from above!".to_string();
                    self.tut_timer = 1.4;
                    self.setup_tutorial_stage(3);
                }
            }
            4 => {
                if self.bolts >= self.tut_stage_bolts + 5 {
                    self.advance_tutorial(audio);
                } else if self.distance_px > self.tut_target_x + 420.0 {
                    self.tut_message = "Grab the bolts!".to_string();
                    self.tut_timer = 1.4;
                    self.setup_tutorial_stage(4);
                }
            }
            _ => {
                if self.distance_px > self.tut_target_x {
                    self.advance_tutorial(audio);
                }
            }
        }
        let _ = dt;
    }

    fn tut_continue_rect(s: f32) -> Rect {
        let w = 260.0 * s;
        let h = 52.0 * s;
        Rect::new(
            screen_width() / 2.0 - w / 2.0,
            screen_height() / 2.0 + 80.0 * s,
            w,
            h,
        )
    }

    fn is_classic(&self) -> bool {
        self.model.is_tower()
    }

    fn hop_velocity(&self) -> f32 {
        if self.model == DellModel::XPS {
            980.0
        } else {
            900.0
        }
    }

    fn multiplier(&self) -> f32 {
        if self.ram_timer > 0.0 {
            2.0
        } else {
            1.0
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
        save_data: &mut SaveData,
        touch: &crate::input::TouchUi,
    ) {
        if self.tutorial && self.tut_done {
            let s = crate::ui::View::new(settings.ui_scale()).s;
            let mouse = Vec2::from(mouse_position());
            if settings.controls.menu_key.pressed()
                || is_key_pressed(KeyCode::Enter)
                || Self::tut_continue_rect(s).contains(mouse)
                    && is_mouse_button_released(MouseButton::Left)
            {
                self.return_to_hub = true;
            }
            return;
        }
        if self.phase == SurferPhase::Result {
            // a click that began as a jump in the run must not skip the results:
            // mouse-up only counts after a fresh press happened on this screen
            if is_mouse_button_pressed(MouseButton::Left) || touch.primary().down {
                self.result_saw_press = true;
            }
            if settings.controls.menu_key.pressed()
                || is_key_pressed(KeyCode::Enter)
                || touch.primary().pressed()
                || (self.result_saw_press && is_mouse_button_released(MouseButton::Left))
            {
                self.return_to_hub = true;
            }
            return;
        }
        // pause rules match the thrower: icon, P or ESC pauses. while paused,
        // ESC leaves the run, icon or Resume continues, Quit goes to the hub.
        {
            let s = View::new(settings.ui_scale()).s;
            self.pause_button.rect =
                Rect::new(screen_width() - 80.0 * s, 64.0 * s, 56.0 * s, 44.0 * s);
            self.resume_button.rect = Rect::new(
                screen_width() / 2.0 - 150.0 * s,
                screen_height() / 2.0 + 38.0 * s,
                140.0 * s,
                44.0 * s,
            );
            self.quit_button.rect = Rect::new(
                screen_width() / 2.0 + 10.0 * s,
                screen_height() / 2.0 + 38.0 * s,
                140.0 * s,
                44.0 * s,
            );
        }
        if self.paused {
            let mouse = Vec2::from(mouse_position());
            if settings.controls.menu_key.pressed() {
                self.paused = false;
                self.return_to_hub = true;
                return;
            }
            if self.pause_button.update(dt, mouse) || self.resume_button.update(dt, mouse) {
                self.paused = false;
            }
            if self.quit_button.update(dt, mouse) {
                self.paused = false;
                self.return_to_hub = true;
            }
            return;
        }
        if self.phase == SurferPhase::Running
            && (self.pause_button.update(dt, Vec2::from(mouse_position()))
                || settings.controls.pause_key.pressed()
                || settings.controls.menu_key.pressed())
        {
            self.paused = true;
            return;
        }

        if self.phase == SurferPhase::ReviveOffer {
            self.update_revive_offer(progression, audio, settings);
            return;
        }
        if self.phase == SurferPhase::AdPlaying {
            self.update_ad_playing(audio);
            return;
        }

        self.battery_cap = self.battery_base
            * if save_data
                .equipped_equipment
                .contains(&Equipment::DockingStation)
            {
                1.5
            } else {
                1.0
            };
        self.equipped_cosmetics = save_data.equipped_cosmetics.clone();

        let input = if self.phase == SurferPhase::Running {
            let use_touch = touch.visible;
            let down_key = settings.controls.charge_key.down()
                || is_key_down(KeyCode::Down)
                || is_key_down(KeyCode::S)
                || (use_touch && touch.secondary().down());
            let down_pressed = settings.controls.charge_key.pressed()
                || is_key_pressed(KeyCode::Down)
                || is_key_pressed(KeyCode::S)
                || (use_touch && touch.secondary().pressed());
            let mouse_hop = !use_touch && is_mouse_button_pressed(MouseButton::Left);
            SurferInput {
                hop_pressed: settings.controls.throw_key.pressed()
                    || is_key_pressed(KeyCode::Up)
                    || is_key_pressed(KeyCode::W)
                    || mouse_hop
                    || (use_touch && touch.primary().pressed()),
                glide_held: settings.controls.throw_key.down()
                    || (use_touch && touch.primary().down()),
                down_held: down_key,
                down_pressed,
            }
        } else {
            SurferInput::default()
        };
        self.step(dt, &input, audio, progression, save_data);
    }

    fn step(
        &mut self,
        dt: f32,
        input: &SurferInput,
        audio: &mut AudioManager,
        progression: &mut Progression,
        save_data: &mut SaveData,
    ) {
        self.time += dt;
        if self.tut_timer > 0.0 {
            self.tut_timer -= dt;
        }
        for fx in &mut self.pickup_fx {
            fx.2 += dt;
        }
        self.pickup_fx.retain(|fx| fx.2 < 0.35);
        match self.phase {
            SurferPhase::Running => self.step_running(dt, input, audio),
            SurferPhase::Caught => {
                self.caught_timer += dt;
                if self.caught_timer > 1.2 {
                    self.phase = SurferPhase::ReviveOffer;
                }
            }
            SurferPhase::ReviveOffer | SurferPhase::AdPlaying => {}
            SurferPhase::FinalThrow => self.step_final_throw(dt, audio),
            SurferPhase::Result => {}
        }
        if self.tree_coins_run > 0 {
            let n = self.tree_coins_run;
            self.tree_coins_run = 0;
            progression.save_data.statistics.visnux_coins += n;
            save_data.statistics.visnux_coins += n;
        }
        if self.phase == SurferPhase::Result && !self.rewarded {
            self.rewarded = true;
            if let Some(r) = self.result {
                let earned = self.bolts + r.throw_metres as u64;
                progression.add_currency(earned);
                save_data.add_currency(earned);
                save_data.record_surfer_run(r.total);
                audio.play_sound("success_chime");
            }
        }
    }

    fn step_running(&mut self, dt: f32, input: &SurferInput, audio: &mut AudioManager) {
        if self.frontflip_timer > 0.0 {
            self.frontflip_timer -= dt;
            if self.frontflip_timer < 0.0 {
                self.frontflip_timer = 0.0;
            }
        }
        self.speed = if self.tutorial {
            380.0
        } else {
            (420.0 + (self.time / 10.0) * 12.0).min(900.0)
        };
        if self.invuln_timer > 0.0 {
            self.invuln_timer -= dt;
        }
        if self.stumble_timer > 0.0 {
            self.stumble_timer -= dt;
        }
        if self.ram_timer > 0.0 {
            self.ram_timer -= dt;
        }

        let control_locked = self.stumble_timer > 0.0;
        // buffered jumps and a sniff of coyote time: pressing a frame early still hops
        if input.hop_pressed && !control_locked {
            if self
                .last_hop_press
                .map_or(false, |t| (self.time - t) < 0.15)
            {
                // double tap: frontflip, not another hop
                self.frontflip_timer = 0.45;
                self.jump_buffer = 0.0;
            }
            self.last_hop_press = Some(self.time);
            self.jump_buffer = 0.12;
        }
        if self.grounded {
            self.coyote = 0.08;
        } else {
            self.coyote -= dt;
        }
        if !control_locked && self.jump_buffer > 0.0 && (self.grounded || self.coyote > 0.0) {
            self.vel_y = -self.hop_velocity();
            self.grounded = false;
            self.coyote = 0.0;
            self.jump_buffer = 0.0;
            self.standing_top = None;
            self.hops_left = if self.model == DellModel::Inspiron {
                1
            } else {
                0
            };
            audio.play_sound("menu_navigate");
        } else if !control_locked && input.hop_pressed && !self.grounded && self.hops_left > 0 {
            self.hops_left -= 1;
            self.vel_y = -self.hop_velocity() * 0.85;
        }
        self.jump_buffer -= dt;
        if !self.grounded && !control_locked && input.down_pressed {
            self.slamming = true;
            self.vel_y = self.vel_y.max(1400.0);
        }

        self.gliding = !self.grounded
            && !control_locked
            && input.glide_held
            && !self.is_classic()
            && self.battery > 0.0
            && !self.slamming;
        self.sliding = self.grounded && input.down_held && !control_locked;
        if self.sliding && !self.prev_sliding {
            audio.play_sound_with_volume("bounce", 0.25);
        }
        self.prev_sliding = self.sliding;
        if self.sliding {
            self.dust_timer -= dt;
            if self.dust_timer <= 0.0 {
                self.spawn_dust(self.distance_px - 20.0, self.player_y, 1);
                self.dust_timer = 0.07;
            }
        }

        self.vel_y += GRAVITY * dt;
        if self.gliding {
            self.vel_y = self.vel_y.min(180.0);
            self.battery = (self.battery - 15.0 * dt).max(0.0);
        }
        let prev_y = self.player_y;
        self.player_y += self.vel_y * dt;

        let speed_now = self.speed * if self.sliding { 1.08 } else { 1.0 };
        self.distance_px += speed_now * dt;
        self.score += (speed_now * dt / 10.0) * self.multiplier();

        // floor height at the player's feet (we like feet)
        let floor = self.floor_at(self.distance_px);
        if self.player_y >= floor {
            let was_airborne = !self.grounded;
            self.player_y = floor;
            if self.slamming {
                self.break_crate_under(audio);
            }
            self.vel_y = 0.0;
            self.grounded = true;
            self.slamming = false;
            if was_airborne {
                let n = if self.slamming { 6 } else { 3 };
                self.spawn_dust(self.distance_px, self.player_y, n);
            }
            if was_airborne && !self.sliding {
                self.battery = (self.battery + 25.0 * dt).min(self.battery_cap);
            }
        } else if self.standing_top.is_none() {
            self.grounded = false;
        }
        if self.grounded {
            self.battery = (self.battery + 25.0 * dt).min(self.battery_cap);
            let _ = prev_y;
        }

        if self.player_y > GROUND_Y + 220.0 {
            if self.tutorial {
                // no punishment in school: back to the edge, try again
                if let Some((a, _)) = self
                    .gaps
                    .iter()
                    .find(|(a, b)| self.distance_px > *a && self.distance_px < *b)
                {
                    self.distance_px = *a - 70.0;
                }
                self.player_y = GROUND_Y;
                self.vel_y = 0.0;
                self.grounded = true;
                self.tut_message = "Mind the gap!".to_string();
                self.tut_timer = 1.4;
                return;
            }
            // pit: instant grab
            self.gap_segments = 0;
            self.begin_caught(audio);
            return;
        }

        if !self.tutorial {
            self.spawn_ahead(audio);
        }
        self.check_collisions(audio);
        self.tutorial_step(dt, audio);
        if self.phase != SurferPhase::Running {
            return;
        }

        self.clean_timer += dt;
        if self.clean_timer >= 12.0 {
            if self.gap_segments < self.max_segments {
                self.gap_segments += 1;
            }
            self.clean_timer = 0.0;
        }

        for d in &mut self.dust {
            d.2 -= dt;
        }
        self.dust.retain(|d| d.2 > 0.0);

        // prune what is behind
        self.obstacles
            .retain(|o| o.x + 200.0 > self.distance_px - 400.0);
        self.pickups
            .retain(|p| !p.taken && p.x > self.distance_px - 400.0);
        self.gaps.retain(|g| g.1 > self.distance_px - 400.0);
    }

    fn spawn_dust(&mut self, x: f32, y: f32, n: u32) {
        for _ in 0..n {
            if self.dust.len() >= 48 {
                break;
            }
            let ox = rand::gen_range(-24.0, 10.0);
            self.dust
                .push((x + ox, y - rand::gen_range(0.0, 6.0), 0.35));
        }
    }

    fn floor_at(&self, world_x: f32) -> f32 {
        if let Some(top) = self.standing_top {
            return top;
        }
        for (a, b) in &self.gaps {
            if world_x > *a && world_x < *b {
                return 9999.0;
            }
        }
        GROUND_Y
    }

    fn player_rect(&self) -> Rect {
        let h = if self.sliding { 28.0 } else { 88.0 };
        Rect::new(self.distance_px - 46.0, self.player_y - h, 92.0, h)
    }

    fn obstacle_rect(o: &Obstacle) -> Rect {
        match o.kind {
            ObstacleKind::Chair => Rect::new(o.x - 25.0, GROUND_Y - 70.0, 50.0, 70.0),
            ObstacleKind::Cable => Rect::new(o.x - 45.0, GROUND_Y - 16.0, 90.0, 16.0),
            ObstacleKind::Desk => Rect::new(o.x - 60.0, GROUND_Y - 150.0, 120.0, 95.0),
            ObstacleKind::Crate => Rect::new(o.x - 35.0, GROUND_Y - 64.0, 70.0, 64.0),
            ObstacleKind::Spill => Rect::new(o.x - 70.0, GROUND_Y - 6.0, 140.0, 6.0),
        }
    }

    fn break_crate_under(&mut self, audio: &mut AudioManager) {
        let fr = self.player_rect();
        for o in self.obstacles.iter_mut() {
            if o.kind == ObstacleKind::Crate && !o.broken {
                let or = Self::obstacle_rect(o);
                if fr.x < or.right() && fr.right() > or.x {
                    o.broken = true;
                    self.tut_crate_broken = true;
                    self.bolts += 3;
                    self.score += 30.0 * self.multiplier();
                    audio.play_sound("impact");
                    return;
                }
            }
        }
    }

    fn stumble(&mut self, audio: &mut AudioManager) {
        if self.tutorial {
            if self.invuln_timer > 0.0 {
                return;
            }
            self.invuln_timer = 0.8;
            self.stumble_timer = 0.35;
            self.tut_message = "Ouch. Shake it off!".to_string();
            self.tut_timer = 1.4;
            audio.play_sound("error_beep");
            return;
        }
        if self.invuln_timer > 0.0 || self.phase != SurferPhase::Running {
            return;
        }
        self.gap_segments -= 1;
        self.invuln_timer = 1.0;
        self.clean_timer = 0.0;
        self.stumble_timer = 0.6;
        audio.play_sound("impact");
        if self.gap_segments <= 0 {
            self.begin_caught(audio);
        }
    }

    fn begin_caught(&mut self, audio: &mut AudioManager) {
        self.phase = SurferPhase::Caught;
        self.caught_timer = 0.0;
        audio.play_sound("error_beep");
    }

    fn check_collisions(&mut self, audio: &mut AudioManager) {
        let pr = self.player_rect();
        // standing on a chair/crate top when falling onto it
        if self.vel_y >= 0.0 {
            for o in &self.obstacles.clone() {
                if o.broken {
                    continue;
                }
                if matches!(o.kind, ObstacleKind::Chair | ObstacleKind::Crate) {
                    let or = Self::obstacle_rect(o);
                    let falling_onto = pr.bottom() >= or.y
                        && pr.bottom() <= or.y + 26.0
                        && pr.x < or.right()
                        && pr.right() > or.x;
                    if falling_onto && !self.slamming {
                        self.standing_top = Some(or.y);
                        self.player_y = or.y;
                        self.vel_y = 0.0;
                        self.grounded = true;
                        return;
                    }
                }
            }
        }
        self.standing_top = None;

        for o in self.obstacles.clone() {
            if o.broken {
                continue;
            }
            let or = Self::obstacle_rect(&o);
            if !pr.overlaps(&or) {
                continue;
            }
            match o.kind {
                ObstacleKind::Desk => {
                    if !self.sliding {
                        self.stumble(audio);
                    }
                }
                ObstacleKind::Spill => {
                    if self.grounded && self.invuln_timer <= 0.0 {
                        self.stumble_timer = 0.6;
                        self.invuln_timer = 0.6;
                        audio.play_sound("bounce");
                    }
                }
                ObstacleKind::Crate if self.slamming => {
                    self.break_crate_under(audio);
                }
                _ => self.stumble(audio),
            }
            if self.phase != SurferPhase::Running {
                return;
            }
        }

        // pickups
        let mult = self.multiplier();
        let pcx = pr.center().x;
        let pcy = pr.center().y;
        for p in self.pickups.iter_mut() {
            if p.taken {
                continue;
            }
            let dx = p.x - pcx;
            let dy = p.y - pcy;
            if dx * dx + dy * dy < 60.0 * 60.0 {
                p.taken = true;
                self.pickup_fx.push((p.x, p.y, 0.0));
                match p.kind {
                    PickupKind::Bolt => {
                        self.bolts += 1;
                        self.score += 10.0 * mult;
                        audio.play_sound("coin");
                    }
                    PickupKind::Ram => {
                        self.ram_sticks += 1;
                        if self.gap_segments < self.max_segments {
                            self.gap_segments += 1;
                            self.clean_timer = 0.0;
                        }
                        self.score += 50.0 * mult;
                        if self.ram_sticks >= 4 {
                            self.ram_sticks = 0;
                            self.ram_timer = 10.0;
                        }
                        audio.play_sound("throw");
                    }
                    PickupKind::Golden => {
                        self.bolts += 50;
                        self.score += 500.0 * mult;
                        audio.play_sound("throw_heavy");
                    }
                    PickupKind::Visnux => {
                        self.tree_coins_run += 1;
                        self.bolts += 25;
                        self.score += 1000.0 * mult;
                        audio.play_sound("success_chime");
                    }
                }
            }
        }
    }

    fn bolt_at(&mut self, x: f32, y: f32) {
        self.pickups.push(Pickup {
            kind: PickupKind::Bolt,
            x,
            y,
            taken: false,
            phase: (x * 0.01).fract() * std::f32::consts::TAU,
        });
    }

    fn bolt_arc(&mut self, x0: f32, width: f32, peak: f32, n: usize) {
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let bx = x0 + width * t;
            let by = GROUND_Y - 52.0 - peak * (t * std::f32::consts::PI).sin();
            self.bolt_at(bx, by);
        }
    }

    fn ground_bolts(&mut self, x0: f32, n: usize, y_off: f32) {
        for i in 0..n {
            self.bolt_at(x0 + i as f32 * 56.0, GROUND_Y - y_off);
        }
    }

    fn pick_pattern(&self) -> PatternKind {
        let d = self.distance_px;
        let pool: &[PatternKind] = if d < 1400.0 {
            &[
                PatternKind::Trail,
                PatternKind::ChairArc,
                PatternKind::CableLow,
            ]
        } else if d < 6000.0 {
            &[
                PatternKind::Trail,
                PatternKind::ChairArc,
                PatternKind::CableLow,
                PatternKind::DeskSlide,
                PatternKind::GapJump,
                PatternKind::SpillArc,
                PatternKind::CrateArc,
            ]
        } else {
            &[
                PatternKind::Trail,
                PatternKind::ChairArc,
                PatternKind::CableLow,
                PatternKind::DeskSlide,
                PatternKind::GapJump,
                PatternKind::SpillArc,
                PatternKind::CrateArc,
                PatternKind::Combo,
                PatternKind::Combo,
            ]
        };
        pool[rand::gen_range(0, pool.len())]
    }

    // one pattern = one readable idea. returns the width it occupies so the
    // next pattern starts after a fair breath at the current speed.
    fn spawn_pattern(&mut self, kind: PatternKind, x: f32) -> f32 {
        match kind {
            PatternKind::Trail => {
                self.ground_bolts(x, 7, 52.0);
                420.0
            }
            PatternKind::ChairArc => {
                self.obstacles.push(Obstacle {
                    kind: ObstacleKind::Chair,
                    x: x + 190.0,
                    broken: false,
                });
                self.bolt_arc(x + 10.0, 360.0, 128.0, 5);
                460.0
            }
            PatternKind::CableLow => {
                self.obstacles.push(Obstacle {
                    kind: ObstacleKind::Cable,
                    x: x + 210.0,
                    broken: false,
                });
                self.bolt_at(x + 40.0, GROUND_Y - 52.0);
                self.bolt_at(x + 110.0, GROUND_Y - 52.0);
                self.bolt_at(x + 300.0, GROUND_Y - 52.0);
                self.bolt_at(x + 370.0, GROUND_Y - 52.0);
                460.0
            }
            PatternKind::DeskSlide => {
                self.obstacles.push(Obstacle {
                    kind: ObstacleKind::Desk,
                    x: x + 230.0,
                    broken: false,
                });
                // the bolt line sits at slide height: duck and get paid
                self.ground_bolts(x + 110.0, 5, 40.0);
                520.0
            }
            PatternKind::GapJump => {
                self.gaps.push((x + 170.0, x + 400.0));
                self.bolt_arc(x + 80.0, 390.0, 138.0, 5);
                560.0
            }
            PatternKind::SpillArc => {
                self.obstacles.push(Obstacle {
                    kind: ObstacleKind::Spill,
                    x: x + 210.0,
                    broken: false,
                });
                self.bolt_arc(x + 40.0, 340.0, 118.0, 4);
                480.0
            }
            PatternKind::CrateArc => {
                self.obstacles.push(Obstacle {
                    kind: ObstacleKind::Crate,
                    x: x + 230.0,
                    broken: false,
                });
                self.bolt_arc(x + 30.0, 400.0, 165.0, 5);
                520.0
            }
            PatternKind::Combo => {
                self.obstacles.push(Obstacle {
                    kind: ObstacleKind::Chair,
                    x: x + 160.0,
                    broken: false,
                });
                self.bolt_arc(x, 320.0, 128.0, 4);
                self.ground_bolts(x + 400.0, 3, 52.0);
                self.obstacles.push(Obstacle {
                    kind: ObstacleKind::Cable,
                    x: x + 680.0,
                    broken: false,
                });
                self.bolt_at(x + 760.0, GROUND_Y - 52.0);
                self.bolt_at(x + 830.0, GROUND_Y - 52.0);
                900.0
            }
        }
    }

    fn x_in_gap(&self, x: f32) -> bool {
        self.gaps.iter().any(|(a, b)| x > *a && x < *b)
    }

    fn spawn_ahead(&mut self, _audio: &mut AudioManager) {
        while self.next_pattern_x < self.distance_px + 1700.0 {
            let kind = self.pick_pattern();
            let width = self.spawn_pattern(kind, self.next_pattern_x);
            let rest = self.speed * rand::gen_range(1.05, 1.5);
            self.next_pattern_x += width + rest;
        }
        while self.next_ram_x < self.distance_px + 1700.0 {
            if !self.x_in_gap(self.next_ram_x) {
                self.pickups.push(Pickup {
                    kind: PickupKind::Ram,
                    x: self.next_ram_x,
                    y: GROUND_Y - 190.0,
                    taken: false,
                    phase: 0.0,
                });
            }
            self.next_ram_x += rand::gen_range(2300.0, 3000.0);
        }
        while self.next_golden_x < self.distance_px + 1700.0 {
            if !self.x_in_gap(self.next_golden_x) {
                self.pickups.push(Pickup {
                    kind: PickupKind::Golden,
                    x: self.next_golden_x,
                    y: GROUND_Y - 240.0,
                    taken: false,
                    phase: 0.0,
                });
            }
            self.next_golden_x += rand::gen_range(7000.0, 10000.0);
        }
        while self.next_tree_x < self.distance_px + 1700.0 {
            // a coin in a gap or on a desk is a coin nobody gets (desk means
            // slide under it, and sliding passes way below the coin).
            // nudge it forward onto clear ground instead of binning it.
            let mut tx = self.next_tree_x;
            for _ in 0..16 {
                if let Some((_, b)) = self.gaps.iter().find(|(a, b)| tx > *a && tx < *b) {
                    tx = *b + 120.0;
                    continue;
                }
                let blocked = self.obstacles.iter().find(|o| {
                    let r = Self::obstacle_rect(o);
                    tx > r.x - 100.0 && tx < r.right() + 100.0
                });
                match blocked {
                    Some(o) => tx = Self::obstacle_rect(o).right() + 140.0,
                    None => break,
                }
            }
            if tx >= self.distance_px + 1700.0 {
                // pushed past the spawn frontier: retry next frame, when the
                // patterns covering tx have actually been generated
                self.next_tree_x = tx;
                break;
            }
            self.pickups.push(Pickup {
                kind: PickupKind::Visnux,
                x: tx,
                y: GROUND_Y - 220.0,
                taken: false,
                phase: rand::gen_range(0.0, std::f32::consts::TAU),
            });
            // rare by design. the tree does not grow on every corner.
            self.next_tree_x = tx + rand::gen_range(28000.0, 42000.0);
        }
    }

    fn step_final_throw(&mut self, dt: f32, audio: &mut AudioManager) {
        self.final_timer += dt;
        if self.final_timer < 0.8 {
            return; // windup
        }
        if self.final_proj.is_none() {
            let force = (1500.0 + self.distance_px / 10.0 * 0.5).min(1800.0);
            self.final_proj = Some(ProjectileState::new(
                Vec2::new(self.distance_px, self.player_y - 50.0),
                -0.7,
                force,
                2.5,
                100.0,
                80.0,
            ));
            self.final_sound_done = false;
            return;
        }
        let config = PhysicsConfig::default();
        let mut done = false;
        if let Some(proj) = &mut self.final_proj {
            proj.update(dt, &config, GROUND_Y);
            if proj.bounced_this_update && !self.final_sound_done {
                // touchdown, not launch: same rule as the big game
                audio.play_sound_with_volume("throw", 0.8);
                self.final_sound_done = true;
            }
            if self.final_timer > 6.0
                || (!proj.is_moving() && !proj.bouncing && self.final_timer > 1.2)
            {
                done = true;
            }
            let _ = proj;
        }
        if done {
            let throw_metres = self
                .final_proj
                .as_ref()
                .map(|p| p.total_distance / 10.0)
                .unwrap_or(0.0);
            let run = self.score;
            let total = run as u64 + (throw_metres * 5.0) as u64;
            self.result = Some(SurferResult {
                run_metres: self.distance_px / 10.0,
                bolts: self.bolts,
                throw_metres,
                total,
            });
            self.phase = SurferPhase::Result;
        }
    }

    // panel, credit button, decline button. every rect derives from the panel,
    // so both buttons stay centred on it at any window size or UI scale.
    fn revive_layout(screen_w: f32, screen_h: f32, s: f32) -> (Rect, Rect, Rect) {
        let panel_w = (600.0 * s).min((screen_w - 24.0).max(200.0));
        let panel_h = 280.0 * s;
        let panel = Rect::new(
            (screen_w - panel_w) / 2.0,
            (screen_h - panel_h) / 2.0,
            panel_w,
            panel_h,
        );
        let btn_w = (panel_w - 64.0 * s).min(320.0 * s);
        let btn_x = panel.center().x - btn_w / 2.0;
        let credit = Rect::new(btn_x, panel.y + 104.0 * s, btn_w, 56.0 * s);
        let decline = Rect::new(btn_x, credit.bottom() + 16.0 * s, btn_w, 48.0 * s);
        (panel, credit, decline)
    }

    fn revive_rects(s: f32) -> (Rect, Rect, Rect) {
        Self::revive_layout(screen_width(), screen_height(), s)
    }

    fn ad_cancel_rect() -> Rect {
        Rect::new(
            screen_width() / 2.0 - 90.0,
            screen_height() / 2.0 + 60.0,
            180.0,
            48.0,
        )
    }

    fn credit_revive_available(&self, currency: u64) -> bool {
        !self.credit_revive_used && currency >= CREDIT_REVIVE_COST
    }

    #[allow(dead_code)] // test accessor
    fn ad_revive_available(&self) -> bool {
        // parked until the real Dell video exists; the roll and fields stay for later
        AD_REVIVE_ENABLED && self.ad_available && !self.ad_used && !self.ad_unavailable
    }

    fn do_revive(&mut self, audio: &mut AudioManager) {
        self.phase = SurferPhase::Running;
        self.gap_segments = (self.max_segments - 1).max(1);
        self.invuln_timer = 2.0;
        self.stumble_timer = 0.0;
        self.clean_timer = 0.0;
        self.vel_y = 0.0;
        self.grounded = true;
        self.standing_top = None;
        self.slamming = false;
        self.gliding = false;
        self.sliding = false;
        self.player_y = GROUND_Y;
        // clear the landing zone so the revive is not an instant re-catch
        let clear_until = self.distance_px + 500.0;
        self.obstacles.retain(|o| o.x > clear_until);
        self.gaps.retain(|g| g.0 > clear_until);
        audio.play_sound("success_chime");
    }

    fn update_revive_offer(
        &mut self,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        let mouse = Vec2::from(mouse_position());
        let s = View::new(settings.ui_scale()).s;
        let (_panel, credit, decline) = Self::revive_rects(s);
        if !is_mouse_button_released(MouseButton::Left) {
            return;
        }
        if credit.contains(mouse) {
            if self.credit_revive_available(progression.currency()) {
                if progression.spend_currency(CREDIT_REVIVE_COST) {
                    self.credit_revive_used = true;
                    self.do_revive(audio);
                }
            } else {
                self.revive_message = Some(if self.credit_revive_used {
                    "Revive already used this run".to_string()
                } else {
                    "Not enough bolts".to_string()
                });
                audio.play_sound("error_beep");
            }
        } else if decline.contains(mouse) {
            self.phase = SurferPhase::FinalThrow;
            self.final_timer = 0.0;
        }
    }

    #[allow(dead_code)] // parked with AD_REVIVE_ENABLED until the video exists
    fn try_start_ad(&mut self, audio: &mut AudioManager) {
        // the supplied ad lives at AD_PATH; nothing here invents one.
        // playback is delegated to a system player (mpv/vlc/xdg-open).
        let mut candidates: Vec<std::path::PathBuf> = vec![std::path::PathBuf::from(AD_PATH)];
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join(AD_PATH));
            }
        }
        let Some(path) = candidates.into_iter().find(|p| p.exists()) else {
            self.ad_unavailable = true;
            self.revive_message = Some("Advertisement unavailable".to_string());
            audio.play_sound("error_beep");
            return;
        };
        for player in ["mpv", "vlc", "xdg-open"] {
            let spawned = std::process::Command::new(player)
                .arg(&path)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
            if let Ok(child) = spawned {
                self.ad_child = Some(child);
                self.phase = SurferPhase::AdPlaying;
                return;
            }
        }
        self.ad_unavailable = true;
        self.revive_message = Some("No video player found".to_string());
        audio.play_sound("error_beep");
    }

    #[allow(dead_code)] // parked with AD_REVIVE_ENABLED until the video exists
    fn update_ad_playing(&mut self, audio: &mut AudioManager) {
        let mouse = Vec2::from(mouse_position());
        if Self::ad_cancel_rect().contains(mouse) && is_mouse_button_released(MouseButton::Left) {
            if let Some(mut child) = self.ad_child.take() {
                let _ = child.kill();
            }
            self.phase = SurferPhase::ReviveOffer;
            return;
        }
        let finished = match self.ad_child.as_mut() {
            Some(child) => match child.try_wait() {
                Ok(Some(status)) => Some(status.success()),
                Ok(None) => None,
                Err(_) => Some(false),
            },
            None => Some(false),
        };
        if let Some(played_ok) = finished {
            self.ad_child = None;
            if played_ok {
                self.ad_used = true;
                self.do_revive(audio);
            } else {
                self.ad_unavailable = true;
                self.revive_message = Some("Advertisement unavailable".to_string());
                self.phase = SurferPhase::ReviveOffer;
            }
        }
    }

    pub fn should_return_to_hub(&self) -> bool {
        self.return_to_hub
    }

    pub fn distance_metres(&self) -> f32 {
        self.distance_px / 10.0
    }

    pub fn draw(
        &self,
        assets: &AssetManager,
        ui: &UiManager,
        settings: &Settings,
        progression: &Progression,
    ) {
        let view = View::new(settings.ui_scale());
        let s = view.s;
        let vw = view.w;
        let vh = view.h;

        // car-park backdrop, scrolling slower than the world
        let cam_x = if self.phase == SurferPhase::FinalThrow || self.phase == SurferPhase::Result {
            self.final_proj
                .as_ref()
                .map(|p| (p.position.x - PLAYER_X).max(0.0))
                .unwrap_or(0.0)
        } else {
            self.distance_px
        };
        if let Some(tex) = assets.art("bg_throw_carpark") {
            let tile_h = vh * s;
            let tile_w = tile_h * (tex.width() / tex.height());
            let off = -((cam_x * 0.25 * s) % tile_w);
            for k in 0..3 {
                let x = off + k as f32 * tile_w;
                if x > screen_width() {
                    break;
                }
                draw_texture_ex(
                    tex,
                    x,
                    0.0,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                    DrawTextureParams {
                        dest_size: Some(vec2(tile_w, tile_h)),
                        ..Default::default()
                    },
                );
            }
        } else {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                ui.theme.background,
            );
        }

        let _ground_screen_y = GROUND_Y * s;
        self.draw_ground(ui, cam_x, s, vw);

        // obstacles behind the player
        for o in &self.obstacles {
            if o.broken {
                continue;
            }
            let sx = (PLAYER_X + (o.x - cam_x)) * s;
            if sx < -200.0 * s || sx > (vw + 200.0) * s {
                continue;
            }
            self.draw_obstacle(o, sx, s, ui);
        }
        // pickups
        for p in &self.pickups {
            if p.taken {
                continue;
            }
            let sx = (PLAYER_X + (p.x - cam_x)) * s;
            let sy = p.y * s;
            if sx < -80.0 || sx > screen_width() + 80.0 {
                continue;
            }
            match p.kind {
                PickupKind::Bolt => self.draw_hex_bolt(sx, sy, s, p.phase, false),
                PickupKind::Ram => {
                    let r = Rect::new(sx - 16.0 * s, sy - 8.0 * s, 32.0 * s, 16.0 * s);
                    plate(r, 4.0 * s, rgb(0x1F9C6B), 2.0 * s);
                    for i in 0..4 {
                        let px = sx - 12.0 * s + i as f32 * 8.0 * s;
                        draw_rectangle(px, r.bottom(), 3.0 * s, 5.0 * s, SODIUM);
                    }
                }
                PickupKind::Golden => self.draw_hex_bolt(sx, sy, s, p.phase, true),
                PickupKind::Visnux => {
                    // the rare tree coin, slowly turning like it pays rent
                    draw_circle_lines(sx, sy, 34.0 * s, 2.0 * s, SODIUM);
                    if let Some(tex) = assets.art("visnux") {
                        let w = 58.0 * s;
                        let h = 58.0 * s;
                        draw_texture_ex(
                            tex,
                            sx - w / 2.0,
                            sy - h / 2.0,
                            Color::new(1.0, 1.0, 1.0, 1.0),
                            DrawTextureParams {
                                dest_size: Some(vec2(w, h)),
                                rotation: p.phase + self.time * 1.8,
                                ..Default::default()
                            },
                        );
                    }
                }
            }
        }
        // pickup rings: expanding outline where a bolt was grabbed
        for (fx, fy, t) in &self.pickup_fx {
            let sx = (PLAYER_X + (*fx - cam_x)) * s;
            let sy = fy * s;
            if sx < -80.0 || sx > screen_width() + 80.0 {
                continue;
            }
            let k = t / 0.35;
            let alpha = (1.0 - k) * 0.9;
            draw_circle_lines(
                sx,
                sy,
                (8.0 + 20.0 * k) * s,
                2.5 * s,
                Color::new(SODIUM.r, SODIUM.g, SODIUM.b, alpha),
            );
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
                let d0 = (10.0 + 14.0 * k) * s;
                let d1 = (16.0 + 20.0 * k) * s;
                draw_line(
                    sx + a.cos() * d0,
                    sy + a.sin() * d0,
                    sx + a.cos() * d1,
                    sy + a.sin() * d1,
                    2.0 * s,
                    Color::new(1.0, 1.0, 1.0, alpha),
                );
            }
        }

        self.draw_haliade_presence(assets, ui, s);

        if self.phase == SurferPhase::Result {
            // result plate below covers the scene
        } else if let Some(proj) = &self.final_proj {
            let c = vec2(
                (PLAYER_X + (proj.position.x - self.distance_px)) * s,
                proj.position.y * s,
            );
            if self
                .equipped_cosmetics
                .contains(&crate::game::garage::Cosmetic::VisnuxTree)
            {
                assets.draw_visnux_skin(c, vec2(150.0 * s, 127.0 * s), proj.rotation);
            } else {
                assets.draw_dell_sprite(
                    self.model,
                    crate::assets::DellMood::Panic,
                    c,
                    vec2(150.0 * s, 127.0 * s),
                    proj.rotation,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                );
            }
        } else {
            let mood = if self.phase == SurferPhase::Caught || self.phase == SurferPhase::FinalThrow
            {
                crate::assets::DellMood::Ko
            } else if self.sliding {
                crate::assets::DellMood::Ko
            } else if !self.grounded {
                crate::assets::DellMood::Panic
            } else {
                crate::assets::DellMood::Calm
            };
            let (dw, dh, mut rot) = if self.sliding {
                (150.0 * s, 70.0 * s, 0.12)
            } else {
                (150.0 * s, 127.0 * s, 0.0)
            };
            // frontflip: spin the model forward while the flip is playing
            if self.frontflip_timer > 0.0 {
                let t = 1.0 - (self.frontflip_timer / 0.45).clamp(0.0, 1.0);
                rot += t * std::f32::consts::TAU;
            }
            let center = vec2(
                PLAYER_X * s,
                (self.player_y - dh / s / 2.0) * s + if self.sliding { 6.0 * s } else { 0.0 },
            );
            if self
                .equipped_cosmetics
                .contains(&crate::game::garage::Cosmetic::VisnuxTree)
            {
                assets.draw_visnux_skin(center, vec2(dw, dh), rot);
            } else {
                assets.draw_dell_sprite(
                    self.model,
                    mood,
                    center,
                    vec2(dw, dh),
                    rot,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                );
            }
            assets.draw_cosmetic_overlay(&self.equipped_cosmetics, center, vec2(dw, dh));
            if self.gliding {
                // open lid: fall is capped, show speed lines
                for i in 0..3 {
                    let y = (self.player_y - 130.0 + i as f32 * 22.0) * s;
                    draw_line(
                        (PLAYER_X - 110.0) * s,
                        y,
                        (PLAYER_X - 190.0) * s,
                        y,
                        3.0 * s,
                        ui.theme.primary,
                    );
                }
            }
        }

        for (dx, dy, life) in &self.dust {
            let sx = (PLAYER_X + (*dx - cam_x)) * s;
            let sy = dy * s;
            if sx < -40.0 || sx > screen_width() + 40.0 {
                continue;
            }
            let a = (life / 0.35 * 0.5).clamp(0.0, 0.5);
            draw_circle(
                sx,
                sy,
                (5.0 + (0.35 - life) * 14.0) * s,
                Color::new(0.75, 0.71, 0.62, a),
            );
        }
        if self.stumble_timer > 0.0 {
            let a = (self.stumble_timer / 0.6 * 0.3).clamp(0.0, 0.3);
            let flash = Color::new(1.0, 0.35, 0.4, a);
            let edge = 14.0 * s;
            draw_rectangle(0.0, 0.0, screen_width(), edge, flash);
            draw_rectangle(0.0, screen_height() - edge, screen_width(), edge, flash);
            draw_rectangle(0.0, 0.0, edge, screen_height(), flash);
            draw_rectangle(screen_width() - edge, 0.0, edge, screen_height(), flash);
        }

        self.draw_hud(ui, settings, s, vw);
        if self.phase == SurferPhase::Running || self.paused {
            // pause plate, same slot as the thrower (below the top-right text)
            let prect = self.pause_button.rect;
            let hovered = prect.contains(Vec2::from(mouse_position()));
            plate(prect, 10.0 * s, if hovered { PAPER } else { INK }, 3.0 * s);
            if let Some(tex) = assets.art("icon_pause") {
                let d = vec2(24.0 * s, 24.0 * s);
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
        }
        if self.paused {
            self.draw_pause_overlay(ui, s);
        }

        if matches!(self.phase, SurferPhase::Caught | SurferPhase::ReviveOffer) {
            let text = "CAUGHT!";
            let dims = measure_text(text, ui.font("condensed-bold"), (56.0 * s) as u16, 1.0);
            draw_text_ex(
                text,
                screen_width() / 2.0 - dims.width / 2.0,
                screen_height() / 2.0 - 40.0 * s,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: (56.0 * s) as u16,
                    color: PAPER,
                    ..Default::default()
                },
            );
        }
        if self.phase == SurferPhase::ReviveOffer {
            self.draw_revive_offer(ui, progression, s);
        }
        if self.phase == SurferPhase::AdPlaying {
            self.draw_ad_playing(ui);
        }
        if self.phase == SurferPhase::Result {
            self.draw_result(ui, s);
        }
        if self.tutorial {
            self.draw_tutorial(ui, settings, s);
        }
    }

    fn binding_label(b: &crate::settings::KeyBinding) -> String {
        if let Some(m) = b.mouse_button() {
            return match m {
                MouseButton::Left => "click".to_string(),
                MouseButton::Right => "right-click".to_string(),
                MouseButton::Middle => "middle-click".to_string(),
                _ => "mouse".to_string(),
            };
        }
        match b.key.as_deref() {
            Some("LeftShift") | Some("RightShift") => "Shift".to_string(),
            Some(k) => k.to_string(),
            None => "?".to_string(),
        }
    }

    fn tut_instruction(&self, settings: &Settings) -> String {
        let mobile = crate::settings::touch_ui_active(settings);
        let jump = if mobile {
            "JUMP".to_string()
        } else {
            Self::binding_label(&settings.controls.throw_key)
        };
        let down = if mobile {
            "SLIDE".to_string()
        } else {
            Self::binding_label(&settings.controls.charge_key)
        };
        match self.tut_stage {
            0 => {
                if mobile {
                    "Tap JUMP to hop the chair".to_string()
                } else {
                    format!("Press {jump} to hop the chair")
                }
            }
            1 => {
                if mobile {
                    "Hold SLIDE to slide under the desk".to_string()
                } else {
                    format!("Hold {down} to slide under the desk")
                }
            }
            2 => {
                if self.is_classic() {
                    if mobile {
                        "Tap JUMP over the gap".to_string()
                    } else {
                        format!("Hop the gap with {jump}")
                    }
                } else if mobile {
                    "Tap JUMP, then hold JUMP to glide across".to_string()
                } else {
                    format!("Jump, then hold {jump} to glide across")
                }
            }
            3 => {
                if mobile {
                    "Jump, then tap SLIDE mid-air to slam the crate".to_string()
                } else {
                    format!("Jump, then press {down} mid-air to slam the crate")
                }
            }
            4 => "Grab the bolts, they spend just fine".to_string(),
            _ => "That is Haliade. Clean running shakes it off.".to_string(),
        }
    }

    fn draw_tutorial(&self, ui: &UiManager, settings: &Settings, s: f32) {
        use crate::ui::{plate, INK, PAPER};
        if self.tut_done {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::new(INK.r, INK.g, INK.b, 0.55),
            );
            let (panel, _, _) = Self::revive_layout(screen_width(), screen_height(), s);
            plate(panel, 16.0 * s, crate::ui::PANEL, 3.0 * s);
            let title = "Tutorial clear!";
            let td = measure_text(title, ui.font("condensed-bold"), (40.0 * s) as u16, 1.0);
            draw_text_ex(
                title,
                panel.center().x - td.width / 2.0,
                panel.y + 64.0 * s,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: (40.0 * s) as u16,
                    color: PAPER,
                    ..Default::default()
                },
            );
            let sub = "Your Dell handles itself now. Almost.";
            let sd = measure_text(sub, ui.font("regular"), (17.0 * s) as u16, 1.0);
            draw_text_ex(
                sub,
                panel.center().x - sd.width / 2.0,
                panel.y + 94.0 * s,
                TextParams {
                    font: ui.font("regular"),
                    font_size: (17.0 * s) as u16,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
            let btn = Self::tut_continue_rect(s);
            plate(btn, 12.0 * s, PAPER, 3.0 * s);
            let label = "Back to the hub"; // back to pornhub
            let ld = measure_text(label, ui.font("condensed-bold"), (20.0 * s) as u16, 1.0);
            draw_text_ex(
                label,
                btn.center().x - ld.width / 2.0,
                btn.center().y + 7.0 * s,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: (20.0 * s) as u16,
                    color: INK,
                    ..Default::default()
                },
            );
            return;
        }
        let text = if self.tut_timer > 0.0 && !self.tut_message.is_empty() {
            self.tut_message.clone()
        } else {
            self.tut_instruction(settings)
        };
        let col = if self.tut_timer > 0.0 && !self.tut_message.is_empty() {
            ui.theme.warning
        } else {
            PAPER
        };
        let size = (20.0 * s) as u16;
        let dims = measure_text(&text, ui.font("condensed-bold"), size, 1.0);
        let rect = Rect::new(
            screen_width() / 2.0 - dims.width / 2.0 - 18.0 * s,
            54.0 * s,
            dims.width + 36.0 * s,
            40.0 * s,
        );
        plate(rect, 10.0 * s, INK, 2.0 * s);
        draw_text_ex(
            &text,
            rect.center().x - dims.width / 2.0,
            rect.center().y + 7.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: size,
                color: col,
                ..Default::default()
            },
        );
    }

    // a bolt head, not a coin: hexagon shell, dark socket, top-left highlight.
    // it bobs gently and flips like it is spinning on a display hook.
    fn draw_hex_bolt(&self, sx: f32, sy: f32, s: f32, phase: f32, golden: bool) {
        let bob = (self.time * 2.6 + phase).sin() * 3.0 * s;
        let cy = sy + bob;
        let squash = 0.55 + 0.45 * (0.5 + 0.5 * (self.time * 3.0 + phase).cos());
        let r = if golden { 14.0 * s } else { 11.0 * s };
        let gy = GROUND_Y * s;
        let hgt = (gy - cy).max(0.0);
        let shadow_a = (0.4 - hgt / (300.0 * s)).clamp(0.08, 0.4);
        draw_ellipse(
            sx,
            gy - 1.0 * s,
            18.0 * s,
            5.0 * s,
            0.0,
            Color::new(0.05, 0.04, 0.12, shadow_a),
        );
        let rot = self.time * 0.7 + phase;
        let pt = |i: usize, rr: f32| {
            let a = rot + i as f32 * std::f32::consts::TAU / 6.0;
            vec2(sx + a.cos() * rr * squash, cy + a.sin() * rr)
        };
        let body = if golden { rgb(0xFFC43D) } else { SODIUM };
        for i in 0..6 {
            let a = pt(i, r);
            let b = pt((i + 1) % 6, r);
            draw_triangle(vec2(sx, cy), a, b, body);
        }
        for i in 0..6 {
            let a = pt(i, r);
            let b = pt((i + 1) % 6, r);
            draw_line(a.x, a.y, b.x, b.y, 2.0 * s, INK);
        }
        let hole = rgb(0x241D45);
        for i in 0..6 {
            let a = pt(i, r * 0.45);
            let b = pt((i + 1) % 6, r * 0.45);
            draw_triangle(vec2(sx, cy), a, b, hole);
        }
        let hi_a = pt(3, r * 0.8);
        let hi_b = pt(4, r * 0.8);
        draw_line(hi_a.x, hi_a.y, hi_b.x, hi_b.y, 2.5 * s, PAPER);
    }

    fn draw_ground(&self, ui: &UiManager, cam_x: f32, s: f32, vw: f32) {
        let gy = GROUND_Y * s;
        // solid spans between pits
        let mut spans: Vec<(f32, f32)> = Vec::new();
        let mut cur = cam_x - PLAYER_X - 60.0;
        let end = cam_x + vw;
        for g in &self.gaps {
            if g.1 < cur {
                continue;
            }
            if g.0 > cur {
                spans.push((cur, g.0.min(end)));
            }
            cur = g.1.max(cur);
            if cur >= end {
                break;
            }
        }
        if cur < end {
            spans.push((cur, end));
        }
        for (a, b) in spans {
            let x0 = (PLAYER_X + (a - cam_x)) * s;
            let x1 = (PLAYER_X + (b - cam_x)) * s;
            draw_rectangle(x0, gy, x1 - x0, screen_height() - gy, rgb(0x241D45));
            draw_line(x0, gy, x1, gy, 3.0 * s, INK);
        }
        // pit edges
        for g in &self.gaps {
            for wx in [g.0, g.1] {
                let sx = (PLAYER_X + (wx - cam_x)) * s;
                if sx < -40.0 || sx > screen_width() + 40.0 {
                    continue;
                }
                draw_rectangle(sx - 4.0 * s, gy, 8.0 * s, 26.0 * s, SODIUM);
            }
        }
        let _ = ui;
    }

    fn draw_obstacle(&self, o: &Obstacle, sx: f32, s: f32, ui: &UiManager) {
        let gy = GROUND_Y * s;
        match o.kind {
            ObstacleKind::Chair => {
                // backrest so it reads as a chair, hazard stripe so it reads as jump-me
                plate(
                    Rect::new(sx - 29.0 * s, gy - 104.0 * s, 10.0 * s, 104.0 * s),
                    4.0 * s,
                    rgb(0x3A3F52),
                    2.0 * s,
                );
                plate(
                    Rect::new(sx - 25.0 * s, gy - 70.0 * s, 50.0 * s, 14.0 * s),
                    4.0 * s,
                    rgb(0x565D75),
                    2.0 * s,
                );
                for i in 0..3 {
                    draw_line(
                        sx - 18.0 * s + i as f32 * 18.0 * s,
                        gy - 70.0 * s,
                        sx - 10.0 * s + i as f32 * 18.0 * s,
                        gy - 56.0 * s,
                        3.0 * s,
                        SODIUM,
                    );
                }
                plate(
                    Rect::new(sx - 25.0 * s, gy - 70.0 * s, 10.0 * s, 70.0 * s),
                    4.0 * s,
                    rgb(0x3A3F52),
                    2.0 * s,
                );
                draw_line(
                    sx - 18.0 * s,
                    gy,
                    sx - 18.0 * s,
                    gy - 10.0 * s,
                    3.0 * s,
                    INK,
                );
                draw_line(
                    sx + 18.0 * s,
                    gy,
                    sx + 18.0 * s,
                    gy - 10.0 * s,
                    3.0 * s,
                    INK,
                );
            }
            ObstacleKind::Cable => {
                let mut prev = vec2(sx - 45.0 * s, gy - 8.0 * s);
                for i in 1..=6 {
                    let p = vec2(
                        sx - 45.0 * s + i as f32 * 15.0 * s,
                        gy - 8.0 * s - if i % 2 == 0 { 8.0 * s } else { 0.0 },
                    );
                    draw_line(prev.x, prev.y, p.x, p.y, 4.0 * s, ui.theme.secondary);
                    prev = p;
                }
            }
            ObstacleKind::Desk => {
                // a solid cabinet you duck under: sodium chevrons point DOWN, like
                // every instruction sign ever bolted to a loading dock
                let body = Rect::new(sx - 60.0 * s, gy - 150.0 * s, 120.0 * s, 95.0 * s);
                plate(body, 8.0 * s, rgb(0x3A3F52), 3.0 * s);
                draw_rectangle(
                    body.x + 6.0 * s,
                    body.bottom() - 10.0 * s,
                    body.w - 12.0 * s,
                    5.0 * s,
                    SODIUM,
                );
                for off in [-32.0f32, 0.0, 32.0] {
                    let cx = sx + off * s;
                    let top = gy - 118.0 * s;
                    draw_line(cx - 13.0 * s, top, cx, top + 14.0 * s, 5.0 * s, SODIUM);
                    draw_line(cx, top + 14.0 * s, cx + 13.0 * s, top, 5.0 * s, SODIUM);
                }
            }
            ObstacleKind::Crate => {
                let r = Rect::new(sx - 35.0 * s, gy - 64.0 * s, 70.0 * s, 64.0 * s);
                plate(r, 6.0 * s, rgb(0x8A4A7D), 3.0 * s);
                // pale top face: standable, and yes, smashable from above
                draw_rectangle(
                    r.x + 4.0 * s,
                    r.y + 3.0 * s,
                    r.w - 8.0 * s,
                    7.0 * s,
                    rgb(0xC08497),
                );
                draw_line(r.x, r.y, r.right(), r.bottom(), 3.0 * s, INK);
                draw_line(r.right(), r.y, r.x, r.bottom(), 3.0 * s, INK);
            }
            ObstacleKind::Spill => {
                draw_ellipse(sx, gy - 1.0 * s, 124.0 * s, 13.0 * s, 0.0, rgb(0x6B4A2F));
                draw_ellipse(
                    sx - 13.0 * s,
                    gy - 3.0 * s,
                    34.0 * s,
                    6.0 * s,
                    0.0,
                    rgb(0x8A6242),
                );
                // glossy shine so it reads as slippery, not as a rug
                draw_line(
                    sx - 34.0 * s,
                    gy - 5.0 * s,
                    sx - 6.0 * s,
                    gy - 5.0 * s,
                    3.0 * s,
                    PAPER,
                );
            }
        }
    }

    fn draw_haliade_presence(&self, assets: &AssetManager, _ui: &UiManager, s: f32) {
        use crate::ui::PAPER;
        let pressure = (self.max_segments - self.gap_segments).max(0) as f32;
        // the window is there from the first frame, parked at the edge:
        // you watch it creep closer with every mistake, no jump scare required
        let p3 = (pressure / 3.0).clamp(0.0, 1.0);

        // the environment tints toward Haliade as it closes in
        if p3 > 0.0 {
            for i in 0..4 {
                let a = 0.16 * p3 * (1.0 - i as f32 / 4.0);
                draw_rectangle(
                    i as f32 * 90.0 * s,
                    0.0,
                    90.0 * s,
                    screen_height(),
                    Color::new(0.482, 0.302, 0.878, a),
                );
            }
            // glitch squares crawling in from the left
            let n = (pressure as usize) * 3;
            for i in 0..n {
                let seed = ((self.distance_px / 40.0) as i64)
                    .wrapping_mul(31)
                    .wrapping_add(i as i64 * 7919);
                let gx = ((seed.wrapping_mul(37)).rem_euclid(520) as f32) * s;
                let gy = (GROUND_Y - ((seed.wrapping_mul(53)).rem_euclid(170) as f32) - 10.0) * s;
                let col = if i % 2 == 0 { SODIUM } else { PAPER };
                draw_rectangle(gx, gy, 10.0 * s, 10.0 * s, col);
            }
        }

        // the logo itself is the chaser now. no window, no halo, no status
        // text: just the mark, slowly spinning, creeping closer per mistake.
        if let Some(tex) = assets.get_haliade("logo") {
            let size = 110.0 * s;
            let cx = (PLAYER_X - 205.0 + pressure * 55.0) * s;
            let bob = (self.time * 2.6).sin() * 7.0 * s;
            let cy = (GROUND_Y - 185.0) * s + bob;
            let alpha = (0.62 + p3 * 0.38).clamp(0.0, 1.0);
            let tint = if pressure >= 3.0 {
                Color::new(1.0, 0.45, 0.55, alpha)
            } else {
                Color::new(1.0, 1.0, 1.0, alpha)
            };
            draw_texture_ex(
                tex,
                cx - size / 2.0,
                cy - size / 2.0,
                tint,
                DrawTextureParams {
                    dest_size: Some(vec2(size, size)),
                    rotation: self.time * (0.9 + p3 * 1.8),
                    ..Default::default()
                },
            );
        }
    }

    fn draw_revive_offer(&self, ui: &UiManager, progression: &Progression, s: f32) {
        use crate::ui::{plate, INK, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.55),
        );
        let (panel, credit, decline) = Self::revive_rects(s);
        plate(panel, 16.0 * s, crate::ui::PANEL, 3.0 * s);
        let title = "CAUGHT!";
        let td = measure_text(title, ui.font("condensed-bold"), (44.0 * s) as u16, 1.0);
        draw_text_ex(
            title,
            panel.center().x - td.width / 2.0,
            panel.y + 52.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (44.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        let sub = "Haliade has your device. One second chance?";
        let sd = measure_text(sub, ui.font("regular"), (17.0 * s) as u16, 1.0);
        draw_text_ex(
            sub,
            panel.center().x - sd.width / 2.0,
            panel.y + 82.0 * s,
            TextParams {
                font: ui.font("regular"),
                font_size: (17.0 * s) as u16,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );

        let can_credit = self.credit_revive_available(progression.currency());
        plate(
            credit,
            12.0 * s,
            if can_credit { PAPER } else { INK },
            3.0 * s,
        );
        let credit_label = if self.credit_revive_used {
            "Revive used".to_string()
        } else {
            format!("Revive \u{2014} {} bolts", CREDIT_REVIVE_COST)
        };
        let cd = measure_text(
            &credit_label,
            ui.font("condensed-bold"),
            (20.0 * s) as u16,
            1.0,
        );
        draw_text_ex(
            &credit_label,
            credit.center().x - cd.width / 2.0,
            credit.center().y + 7.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (20.0 * s) as u16,
                color: if can_credit {
                    INK
                } else {
                    ui.theme.text_disabled
                },
                ..Default::default()
            },
        );

        plate(decline, 12.0 * s, INK, 3.0 * s);
        let dl = "Take the throw";
        let dd = measure_text(dl, ui.font("condensed-bold"), (19.0 * s) as u16, 1.0);
        draw_text_ex(
            dl,
            decline.center().x - dd.width / 2.0,
            decline.center().y + 6.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (19.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );

        if let Some(msg) = &self.revive_message {
            let md = measure_text(msg, ui.font("regular"), (15.0 * s) as u16, 1.0);
            draw_text_ex(
                msg,
                panel.center().x - md.width / 2.0,
                panel.bottom() - 16.0 * s,
                TextParams {
                    font: ui.font("regular"),
                    font_size: (15.0 * s) as u16,
                    color: ui.theme.warning,
                    ..Default::default()
                },
            );
        }
    }

    #[allow(dead_code)] // parked with AD_REVIVE_ENABLED until the video exists
    fn draw_ad_playing(&self, ui: &UiManager) {
        use crate::ui::{plate, INK, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.85),
        );
        let t = "Advertisement playing…";
        let td = measure_text(t, ui.font("condensed-bold"), 30, 1.0);
        draw_text_ex(
            t,
            screen_width() / 2.0 - td.width / 2.0,
            screen_height() / 2.0 - 20.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 30,
                color: PAPER,
                ..Default::default()
            },
        );
        let cancel = Self::ad_cancel_rect();
        plate(cancel, 10.0, INK, 3.0);
        let d = measure_text("Cancel", ui.font("condensed-bold"), 19, 1.0);
        draw_text_ex(
            "Cancel",
            cancel.center().x - d.width / 2.0,
            cancel.center().y + 6.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 19,
                color: PAPER,
                ..Default::default()
            },
        );
    }

    fn draw_pause_overlay(&self, ui: &UiManager, s: f32) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.45),
        );
        let panel = Rect::new(
            screen_width() / 2.0 - 180.0 * s,
            screen_height() / 2.0 - 95.0 * s,
            360.0 * s,
            190.0 * s,
        );
        plate(panel, 16.0 * s, crate::ui::PANEL, 3.0 * s);
        let t = "PAUSED";
        let d = measure_text(t, ui.font("condensed-bold"), (40.0 * s) as u16, 1.0);
        draw_text_ex(
            t,
            panel.center().x - d.width / 2.0,
            panel.center().y - 6.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (40.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        self.resume_button
            .draw(&ui.theme, ui.font("condensed-bold"), 20.0 * s);
        self.quit_button
            .draw(&ui.theme, ui.font("condensed-bold"), 20.0 * s);
    }

    fn draw_hud(&self, ui: &UiManager, settings: &Settings, s: f32, vw: f32) {
        // distance, top-left
        let dist = format!("{:.0} m", self.distance_metres());
        draw_text_ex(
            &dist,
            24.0 * s,
            58.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (48.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        // battery (laptops glide; towers cannot)
        if !self.is_classic() {
            let bw = 180.0 * s;
            let bh = 14.0 * s;
            let bx = 24.0 * s;
            let by = 74.0 * s;
            plate(Rect::new(bx, by, bw, bh), 6.0 * s, INK, 2.0 * s);
            let frac = (self.battery / self.battery_cap).clamp(0.0, 1.0);
            if frac > 0.02 {
                plate(
                    Rect::new(
                        bx + 2.0 * s,
                        by + 2.0 * s,
                        (bw - 4.0 * s) * frac,
                        bh - 4.0 * s,
                    ),
                    5.0 * s,
                    ui.theme.primary,
                    0.0,
                );
            }
            draw_text_ex(
                "GLIDE",
                bx,
                by + bh + 16.0 * s,
                TextParams {
                    font: ui.font("condensed"),
                    font_size: (14.0 * s) as u16,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }

        // gap-meter segments, top-centre
        let seg_w = 44.0 * s;
        let seg_h = 18.0 * s;
        let total_w = self.max_segments as f32 * seg_w + (self.max_segments as f32 - 1.0) * 8.0 * s;
        let sx = (vw * s - total_w) / 2.0;
        for i in 0..self.max_segments {
            let filled = i < self.gap_segments;
            plate(
                Rect::new(sx + i as f32 * (seg_w + 8.0 * s), 20.0 * s, seg_w, seg_h),
                6.0 * s,
                if filled { ui.theme.primary } else { INK },
                2.0 * s,
            );
        }
        if self.ram_timer > 0.0 {
            let text = format!("RAM x2  {:.0}s", self.ram_timer.ceil());
            let dims = measure_text(&text, ui.font("condensed-bold"), (20.0 * s) as u16, 1.0);
            draw_text_ex(
                &text,
                screen_width() / 2.0 - dims.width / 2.0,
                58.0 * s,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: (20.0 * s) as u16,
                    color: SODIUM,
                    ..Default::default()
                },
            );
        }

        // bolts, top-right
        let bolts_text = format!("{}", self.bolts);
        let bd = measure_text(
            &bolts_text,
            ui.font("condensed-bold"),
            (26.0 * s) as u16,
            1.0,
        );
        draw_text_ex(
            &bolts_text,
            screen_width() - 24.0 * s - bd.width,
            44.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (26.0 * s) as u16,
                color: SODIUM,
                ..Default::default()
            },
        );

        // environment name, small under the meter
        let env = ENVIRONMENTS[((self.distance_metres() / 800.0) as usize) % ENVIRONMENTS.len()];
        let ed = measure_text(env, ui.font("mono"), (14.0 * s) as u16, 1.0);
        draw_text_ex(
            env,
            screen_width() / 2.0 - ed.width / 2.0,
            (20.0 + 30.0) * s,
            TextParams {
                font: ui.font("mono"),
                font_size: (14.0 * s) as u16,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        let _ = settings;
    }

    fn draw_result(&self, ui: &UiManager, s: f32) {
        let pw = 460.0 * s;
        let ph = 300.0 * s;
        let x = screen_width() / 2.0 - pw / 2.0;
        let y = screen_height() / 2.0 - ph / 2.0;
        plate(Rect::new(x, y, pw, ph), 16.0 * s, rgb(0x241D45), 3.0 * s);
        let title = "RUN OVER";
        let td = measure_text(title, ui.font("condensed-bold"), (40.0 * s) as u16, 1.0);
        draw_text_ex(
            title,
            x + pw / 2.0 - td.width / 2.0,
            y + 52.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (40.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        if let Some(r) = &self.result {
            let lines = [
                format!("Run: {:.0} m", r.run_metres),
                format!("Bolts: {}", r.bolts),
                format!("Final throw: {:.0} m", r.throw_metres),
                format!("Score: {}", r.total),
            ];
            for (i, line) in lines.iter().enumerate() {
                let big = i == lines.len() - 1;
                let size = if big { 30.0 } else { 22.0 };
                let d = measure_text(line, ui.font("condensed-bold"), (size * s) as u16, 1.0);
                draw_text_ex(
                    line,
                    x + pw / 2.0 - d.width / 2.0,
                    y + (110.0 + i as f32 * 38.0) * s,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: (size * s) as u16,
                        color: if big { SODIUM } else { PAPER },
                        ..Default::default()
                    },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_steps(s: &mut DellerSurfers, n: usize, input: SurferInput) {
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let mut prog = Progression::new();
        let mut save = SaveData::default();
        for _ in 0..n {
            s.step(1.0 / 60.0, &input, &mut audio, &mut prog, &mut save);
        }
    }

    #[test]
    fn hop_leaves_ground_and_lands() {
        let mut s = DellerSurfers::new(DellModel::Latitude);
        run_steps(&mut s, 10, SurferInput::default());
        assert!(s.grounded);
        run_steps(
            &mut s,
            1,
            SurferInput {
                hop_pressed: true,
                ..Default::default()
            },
        );
        assert!(!s.grounded && s.vel_y < 0.0);
        run_steps(&mut s, 90, SurferInput::default());
        assert!(s.grounded);
    }

    #[test]
    fn tree_coin_spawns_in_real_step_flow() {
        let mut s = DellerSurfers::new(DellModel::Classic);
        s.next_tree_x = 1600.0; // pull the rare coin into test range
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let mut prog = Progression::new();
        let mut save = SaveData::default();
        for _ in 0..120 {
            s.step(
                1.0 / 60.0,
                &SurferInput::default(),
                &mut audio,
                &mut prog,
                &mut save,
            );
        }
        assert!(
            s.pickups.iter().any(|p| p.kind == PickupKind::Visnux),
            "no tree coin after 120 steps"
        );
    }

    #[test]
    fn tree_coin_spawns_ahead_eventually() {
        let mut s = DellerSurfers::new(DellModel::Classic);
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        s.spawn_ahead(&mut audio);
        // first tree coin is far out by design; walk the world forward
        s.distance_px = 21_000.0;
        s.spawn_ahead(&mut audio);
        assert!(s
            .pickups
            .iter()
            .any(|p| p.kind == PickupKind::Visnux && !p.taken));
    }

    #[test]
    fn tree_coin_never_spawns_in_gap_or_on_obstacle() {
        let mut s = DellerSurfers::new(DellModel::Classic);
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        s.distance_px = 1500.0;
        s.next_tree_x = 1600.0;
        s.gaps.push((1500.0, 1900.0));
        s.obstacles.push(Obstacle {
            kind: ObstacleKind::Desk,
            x: 2100.0,
            broken: false,
        });
        s.spawn_ahead(&mut audio);
        let coin = s
            .pickups
            .iter()
            .find(|p| p.kind == PickupKind::Visnux)
            .expect("coin must be shifted to clear ground, not dropped");
        assert!(!s.x_in_gap(coin.x), "coin at {} sits in a gap", coin.x);
        for o in &s.obstacles {
            let r = DellerSurfers::obstacle_rect(o);
            assert!(
                coin.x <= r.x - 100.0 || coin.x >= r.right() + 100.0,
                "coin at {} crowds an obstacle at {}..{}",
                coin.x,
                r.x,
                r.right()
            );
        }
    }

    #[test]
    fn tree_coin_is_reachable_by_a_plain_hop() {
        // coin centre sits at GROUND_Y - 220; a stock hop (900 px/s, g 2400)
        // lifts the player centre to within 60 px of it at the apex
        let mut s = DellerSurfers::new(DellModel::Classic);
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let mut prog = Progression::new();
        let mut save = SaveData::default();
        s.pickups.push(Pickup {
            kind: PickupKind::Visnux,
            x: s.distance_px,
            y: GROUND_Y - 220.0,
            taken: false,
            phase: 0.0,
        });
        let mut hop = true;
        for _ in 0..60 {
            // keep the coin over the player: this isolates pure vertical reach.
            // (a collected coin is pruned in the same step, so watch the stats)
            let pcx = s.player_rect().center().x;
            if let Some(c) = s.pickups.iter_mut().find(|p| p.kind == PickupKind::Visnux) {
                c.x = pcx;
            }
            s.step(
                1.0 / 60.0,
                &SurferInput {
                    hop_pressed: hop,
                    ..Default::default()
                },
                &mut audio,
                &mut prog,
                &mut save,
            );
            hop = false;
            if s.tree_coins_run > 0 || save.statistics.visnux_coins > 0 {
                break;
            }
        }
        assert!(
            s.tree_coins_run > 0 || save.statistics.visnux_coins > 0,
            "plain hop never reached the coin"
        );
    }

    #[test]
    fn visnux_coin_counts_into_save_stats() {
        let mut s = DellerSurfers::new(DellModel::Classic);
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let mut prog = Progression::new();
        let mut save = SaveData::default();
        s.tree_coins_run = 1;
        s.step(
            1.0 / 60.0,
            &SurferInput::default(),
            &mut audio,
            &mut prog,
            &mut save,
        );
        assert_eq!(s.tree_coins_run, 0);
        assert_eq!(save.statistics.visnux_coins, 1);
        assert_eq!(prog.save_data.statistics.visnux_coins, 1);
    }

    #[test]
    fn double_hop_press_triggers_frontflip() {
        let mut s = DellerSurfers::new(DellModel::Classic);
        run_steps(&mut s, 5, SurferInput::default());
        run_steps(
            &mut s,
            1,
            SurferInput {
                hop_pressed: true,
                ..Default::default()
            },
        );
        run_steps(
            &mut s,
            1,
            SurferInput {
                hop_pressed: true,
                ..Default::default()
            },
        );
        assert!(s.frontflip_timer > 0.0, "frontflip should be armed");
    }

    #[test]
    fn slide_lowers_height() {
        let mut s = DellerSurfers::new(DellModel::Classic);
        run_steps(
            &mut s,
            5,
            SurferInput {
                down_held: true,
                ..Default::default()
            },
        );
        assert!(s.sliding);
        assert_eq!(s.player_rect().h, 28.0);
    }

    #[test]
    fn stumbles_run_out_gap_segments() {
        let mut s = DellerSurfers::new(DellModel::Classic);
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        assert_eq!(s.gap_segments, 3);
        s.stumble(&mut audio);
        assert_eq!(s.gap_segments, 2);
        s.invuln_timer = 0.0;
        s.stumble(&mut audio);
        s.invuln_timer = 0.0;
        s.stumble(&mut audio);
        assert_eq!(s.phase, SurferPhase::Caught);
    }

    #[test]
    fn revive_restrictions() {
        let mut s = DellerSurfers::new(DellModel::Classic);
        assert!(!s.credit_revive_available(100));
        assert!(s.credit_revive_available(150));
        s.credit_revive_used = true;
        assert!(!s.credit_revive_available(9999));

        s.ad_available = false;
        assert!(!s.ad_revive_available());
        s.ad_available = true;
        assert!(
            !s.ad_revive_available(),
            "ad revive is parked until the video exists"
        );
        s.ad_used = true;
        assert!(!s.ad_revive_available());

        // revive restores a fair state and clears the landing zone
        s.obstacles.push(Obstacle {
            kind: ObstacleKind::Chair,
            x: s.distance_px + 100.0,
            broken: false,
        });
        s.gap_segments = 0;
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        s.do_revive(&mut audio);
        assert_eq!(s.phase, SurferPhase::Running);
        assert_eq!(s.gap_segments, 2);
        assert!(s.obstacles.is_empty());
    }

    #[test]
    fn revive_layout_centres_buttons_on_panel() {
        for (w, h, s) in [
            (1280.0, 720.0, 1.0),
            (900.0, 540.0, 1.0),
            (1920.0, 1080.0, 1.5),
            (640.0, 420.0, 0.75),
        ] {
            let (panel, credit, decline) = DellerSurfers::revive_layout(w, h, s);
            assert_eq!(
                credit.center().x,
                panel.center().x,
                "credit off-centre at {w}x{h}@{s}"
            );
            assert_eq!(
                decline.center().x,
                panel.center().x,
                "decline off-centre at {w}x{h}@{s}"
            );
            assert!(
                credit.bottom() <= decline.y,
                "buttons overlap at {w}x{h}@{s}"
            );
            assert!(
                decline.bottom() <= panel.bottom(),
                "decline escapes panel at {w}x{h}@{s}"
            );
            assert!(
                panel.x >= 0.0 && panel.right() <= w,
                "panel clipped at {w}x{h}@{s}"
            );
        }
    }

    #[test]
    fn tutorial_completes_with_stage_inputs() {
        // policy-player: does what each instruction plate says, in order
        let mut s = DellerSurfers::new_tutorial(DellModel::Latitude);
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let mut prog = Progression::new();
        let mut save = SaveData::default();
        let mut slammed = false;
        for _ in 0..6000 {
            if s.tut_done {
                break;
            }
            let mut input = SurferInput::default();
            match s.tut_stage {
                0 if s.distance_px > s.tut_target_x - 170.0 => input.hop_pressed = true,
                1 if s.distance_px > s.tut_target_x - 320.0 => input.down_held = true,
                2 if s.distance_px > s.tut_target_x - 460.0 && s.grounded => {
                    input.hop_pressed = true
                }
                2 => input.glide_held = true,
                3 if s.grounded
                    && s.distance_px > s.tut_target_x - 170.0
                    && s.distance_px < s.tut_target_x =>
                {
                    input.hop_pressed = true
                }
                3 if !s.grounded && !slammed && s.vel_y > -250.0 => {
                    input.down_pressed = true;
                    slammed = true;
                }
                _ => {}
            }
            if s.grounded {
                slammed = false;
            }
            s.step(1.0 / 60.0, &input, &mut audio, &mut prog, &mut save);
            assert_eq!(
                s.phase,
                SurferPhase::Running,
                "tutorial must never end the run"
            );
        }
        assert!(s.tut_done, "tutorial should finish, stage {}", s.tut_stage);
        assert!(s.tutorial_finished());
    }

    #[test]
    fn tutorial_never_soft_locks_on_missed_lessons() {
        // the player who ignores every instruction: content must keep coming
        let mut s = DellerSurfers::new_tutorial(DellModel::Classic);
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let mut prog = Progression::new();
        let mut save = SaveData::default();
        let start_target = s.tut_target_x;
        let mut respawned = false;
        for _ in 0..3600 {
            s.step(
                1.0 / 60.0,
                &SurferInput::default(),
                &mut audio,
                &mut prog,
                &mut save,
            );
            if s.tut_target_x > start_target + 100.0 {
                respawned = true;
            }
            let ahead = s
                .obstacles
                .iter()
                .any(|o| o.x > s.distance_px && o.x < s.distance_px + 1600.0);
            assert!(
                ahead
                    || s.tut_stage == 4
                    || s.tut_stage == 5
                    || s.distance_px < s.tut_target_x + 300.0,
                "empty world at stage {}",
                s.tut_stage
            );
        }
        assert!(respawned, "missed lesson should respawn its obstacle");
        assert_eq!(s.phase, SurferPhase::Running);
    }

    #[test]
    fn distance_and_score_accumulate() {
        let mut s = DellerSurfers::new(DellModel::XPS);
        run_steps(&mut s, 120, SurferInput::default());
        assert!(s.distance_px > 500.0);
        assert!(s.score > 0.0);
    }
}
