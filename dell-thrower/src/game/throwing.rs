use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::garage::{DellModel, Equipment};
use crate::game::progression::Progression;
use crate::physics::{
    calculate_throw_result, crossed_milestone, spawn_bolt_particles, spawn_impact_particles,
    Particle, PhysicsConfig, ProjectileState, MILESTONE_STEP_M, PX_PER_METER,
};
use crate::settings::Settings;
use crate::ui::{plate, Button, UiManager, INK, PAPER, SODIUM};
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrowPhase {
    Aiming,
    Charging,
    Throwing,
    Flying,
    Landed,
    Result,
}

pub struct ThrowingGameplay {
    pub phase: ThrowPhase,
    pub projectile: Option<ProjectileState>,
    config: PhysicsConfig,
    charge: f32,
    charge_time: f32,
    aim_angle: f32,
    ground_y: f32,
    start_pos: Vec2,
    particles: Vec<Particle>,
    camera_offset: Vec2,
    screen_shake: f32,
    screen_shake_timer: f32,
    throw_count: u32,
    combo: u32,
    last_throw_result: Option<crate::physics::ThrowResult>,
    show_result_timer: f32,
    await_throw_release: bool,
    return_to_menu: bool,
    paused: bool,
    pause_button: Button,
    resume_button: Button,
    quit_button: Button,
    upgrade_notification: Option<(String, f32)>,
    next_milestone_m: f32,
    milestone_toast: Option<(f32, f32)>,
    touch_primary_down: bool,
    touch_primary_released: bool,
    touch_primary_pressed: bool,
    touch_aim_x: f32,
    touch_aim_active: bool,
    release_heavy: bool,
    release_sound_played: bool,
    pub dell_model: DellModel,
    time: f32,
    freeze_timer: f32,
    impact_timer: f32,
    midair_charges: u8,
    gliding: bool,
    camera_zoom: f32,
    reduced_motion: bool,
    shake_enabled: bool,
    eq_battery: bool,
    eq_keyboard: bool,
    eq_trackpad: bool,
    eq_gpu: bool,
    eq_ram: bool,
    // endless score-attack run state
    pub endless: bool,
    pub run_throws: u32,
    pub run_distance_m: f64,
    pub run_best_combo: u32,
    pub target_m: f32,
    pub target_flash: f32,
    // set by the sandbox toolbar so its clicks don't also start a throw
    pub input_blocked: bool,
}

pub const SANDBOX_GROUND_Y: f32 = 550.0;

impl ThrowingGameplay {
    pub fn new() -> Self {
        let ground_y = 550.0;
        let start_pos = Vec2::new(150.0, ground_y - 50.0);

        let pause_button =
            Button::new(Rect::new(screen_width() - 80.0, 64.0, 56.0, 44.0), "").ghost();

        Self {
            phase: ThrowPhase::Aiming,
            projectile: None,
            config: PhysicsConfig::default(),
            charge: 0.0,
            charge_time: 0.0,
            aim_angle: -0.7,
            ground_y,
            start_pos,
            particles: Vec::new(),
            camera_offset: Vec2::ZERO,
            screen_shake: 0.0,
            screen_shake_timer: 0.0,
            throw_count: 0,
            combo: 0,
            last_throw_result: None,
            show_result_timer: 0.0,
            await_throw_release: false,
            return_to_menu: false,
            paused: false,
            pause_button,
            resume_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Resume"),
            quit_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Quit to title"),
            upgrade_notification: None,
            next_milestone_m: MILESTONE_STEP_M,
            milestone_toast: None,
            touch_primary_down: false,
            touch_primary_released: false,
            touch_primary_pressed: false,
            touch_aim_x: 0.0,
            touch_aim_active: false,
            release_heavy: false,
            release_sound_played: false,
            dell_model: DellModel::Classic,
            time: 0.0,
            freeze_timer: 0.0,
            impact_timer: 0.0,
            midair_charges: 0,
            gliding: false,
            camera_zoom: 1.0,
            reduced_motion: false,
            shake_enabled: true,
            eq_battery: false,
            eq_keyboard: false,
            eq_trackpad: false,
            eq_gpu: false,
            eq_ram: false,
            endless: false,
            run_throws: 0,
            run_distance_m: 0.0,
            run_best_combo: 0,
            target_m: 50.0,
            target_flash: 0.0,
            input_blocked: false,
        }
    }

    fn is_classic(&self) -> bool {
        self.dell_model.is_tower()
    }

    fn camera(&self) -> Camera2D {
        let shake = if self.shake_enabled && !self.reduced_motion && self.screen_shake > 0.0 {
            vec2(
                rand::gen_range(-1.0, 1.0) * self.screen_shake,
                rand::gen_range(-1.0, 1.0) * self.screen_shake,
            )
        } else {
            Vec2::ZERO
        };
        // macroquad zoom is NDC (2/extent), not a scale factor. three screenshots of pure sky taught us this.
        let view_w = screen_width() / self.camera_zoom;
        let view_h = screen_height() / self.camera_zoom;
        Camera2D {
            target: vec2(
                screen_width() / 2.0 + self.camera_offset.x + shake.x,
                screen_height() / 2.0 + shake.y,
            ),
            zoom: vec2(2.0 / view_w, 2.0 / view_h),
            ..Default::default()
        }
    }

    fn world_mouse(&self) -> Vec2 {
        self.camera().screen_to_world(Vec2::from(mouse_position()))
    }

    pub fn reset_for_story(&mut self) {
        self.phase = ThrowPhase::Aiming;
        self.await_throw_release = false;
        self.projectile = None;
        self.charge = 0.0;
        self.charge_time = 0.0;
        self.particles.clear();
        self.camera_offset = Vec2::ZERO;
        self.screen_shake = 0.0;
        self.throw_count = 0;
        self.combo = 0;
        self.return_to_menu = false;
        self.paused = false;
        self.freeze_timer = 0.0;
        self.impact_timer = 0.0;
        self.midair_charges = 0;
        self.gliding = false;
        self.camera_zoom = 1.0;
        self.endless = false;
        self.run_throws = 0;
        self.run_distance_m = 0.0;
        self.run_best_combo = 0;
        self.target_m = 50.0;
        self.target_flash = 0.0;
        self.input_blocked = false;
    }

    pub fn reset_for_endless(&mut self) {
        self.reset_for_story();
        self.endless = true;
        // first target is reachable for a fresh arm; it escalates per throw
        self.target_m = 45.0;
    }

    pub fn update(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
        touch: &crate::input::TouchUi,
    ) {
        if self.paused {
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
            let mouse = Vec2::from(mouse_position());
            // second ESC leaves the throw. the pause plate is not a prison.
            if settings.controls.menu_key.pressed() {
                self.paused = false;
                self.return_to_menu = true;
                return;
            }
            if self.pause_button.update(dt, mouse)
                || self.resume_button.update(dt, mouse)
                || touch.pause().pressed()
            {
                self.paused = false;
            }
            if self.quit_button.update(dt, mouse) {
                self.paused = false;
                self.return_to_menu = true;
            }
            return;
        }

        self.pause_button.rect = Rect::new(screen_width() - 80.0, 64.0, 56.0, 44.0);
        self.touch_primary_down = touch.primary().down;
        self.touch_primary_released = touch.primary().released;
        self.touch_primary_pressed = touch.primary().pressed;
        let stick = touch.aim_stick();
        self.touch_aim_active = stick.active;
        self.touch_aim_x = stick.delta.x;
        self.reduced_motion = settings.reduced_motion();
        self.shake_enabled = settings.screen_shake_enabled();
        self.time += dt;
        if self.impact_timer > 0.0 {
            self.impact_timer -= dt;
        }
        if self.freeze_timer > 0.0 {
            self.freeze_timer -= dt;
            return;
        }

        if self.screen_shake_timer > 0.0 {
            self.screen_shake_timer -= dt;
            self.screen_shake = self.screen_shake_timer * 12.0;
        } else {
            self.screen_shake = 0.0;
        }
        if !self.shake_enabled || self.reduced_motion {
            self.screen_shake = 0.0;
            self.screen_shake_timer = 0.0;
        }
        {
            let eq = &progression.save_data.equipped_equipment;
            self.config.charge_rate = if eq.contains(&Equipment::CoolingPad) {
                1.15
            } else {
                1.0
            };
            self.config.max_charge_time = if eq.contains(&Equipment::SSDUpgrade) {
                2.0 * 0.85
            } else {
                2.0
            };
            self.eq_battery = eq.contains(&Equipment::BatteryPack);
            self.eq_keyboard = eq.contains(&Equipment::MechanicalKeyboard);
            self.eq_trackpad = eq.contains(&Equipment::TrackpadEnhancer);
            self.eq_gpu = eq.contains(&Equipment::ExternalGPU);
            self.eq_ram = eq.contains(&Equipment::RAMUpgrade);
        }

        if let Some((_, timer)) = &mut self.upgrade_notification {
            *timer -= dt;
            if *timer <= 0.0 {
                self.upgrade_notification = None;
            }
        }
        if let Some((_, timer)) = &mut self.milestone_toast {
            *timer -= dt;
            if *timer <= 0.0 {
                self.milestone_toast = None;
            }
        }
        if self.target_flash > 0.0 {
            self.target_flash = (self.target_flash - dt).max(0.0);
        }

        // on the result plate, ESC and Enter just close it. the throw key
        // cannot be allowed to also start the next charge (see dismiss_result).
        if self.phase == ThrowPhase::Result
            && (settings.controls.menu_key.pressed()
                || is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::KpEnter)
                || touch.primary().pressed()
                || touch.has_tap())
        {
            self.dismiss_result(settings);
            return;
        }

        // pause icon and ESC/P work in every phase. the icon click is consumed
        // here, before charge input can steal it and throw again.
        if self.pause_button.update(dt, Vec2::from(mouse_position()))
            || settings.controls.pause_key.pressed()
            || settings.controls.menu_key.pressed()
            || touch.pause().pressed()
        {
            self.paused = true;
            return;
        }

        match self.phase {
            ThrowPhase::Aiming => self.update_aiming(dt, settings, audio),
            ThrowPhase::Charging => self.update_charging(dt, audio, settings),
            ThrowPhase::Throwing => self.update_throwing(dt, audio),
            ThrowPhase::Flying => self.update_flying(dt, progression, audio, settings),
            ThrowPhase::Landed => self.update_landed(dt, progression, audio, settings),
            ThrowPhase::Result => self.update_result(dt, settings),
        }

        self.update_particles(dt);
        let cap = settings.particle_cap();
        if self.particles.len() > cap {
            self.particles.truncate(cap);
        }
        self.update_camera(dt);
    }

    fn update_aiming(&mut self, _dt: f32, settings: &Settings, audio: &mut AudioManager) {
        if self.touch_aim_active {
            // touch stick aims directly; no mouse chase fighting the finger
            self.aim_angle = (self.aim_angle + self.touch_aim_x * 0.04).clamp(-1.4, -0.1);
        } else {
            let mouse = self.world_mouse();
            let dx = mouse.x - self.start_pos.x;
            let dy = mouse.y - self.start_pos.y;
            let raw = dy.atan2(dx);
            let sens = settings.controls.mouse_sensitivity;
            // trackpad enhancer calms the gain; keyboard rig smooths the chase
            let gain = if self.eq_trackpad {
                1.0 + (sens - 1.0) * 0.5
            } else {
                sens
            };
            let target = (-0.7 + (raw + 0.7) * gain).clamp(-1.4, -0.1);
            if self.eq_keyboard {
                self.aim_angle += (target - self.aim_angle) * 0.35;
            } else {
                self.aim_angle = target;
            }
        }

        let throw_down =
            !self.input_blocked && (settings.controls.throw_key.down() || self.touch_primary_down);
        if self.await_throw_release {
            if throw_down {
                return;
            }
            self.await_throw_release = false;
        }

        if throw_down {
            self.phase = ThrowPhase::Charging;
            self.charge_time = 0.0;
            audio.play_sound("menu_select");
        }
    }

    fn update_charging(&mut self, dt: f32, _audio: &mut AudioManager, settings: &Settings) {
        self.charge_time += dt * self.config.charge_rate;
        self.charge = (self.charge_time / self.config.max_charge_time).min(1.0);

        if self.touch_aim_active {
            self.aim_angle = (self.aim_angle + self.touch_aim_x * 0.04).clamp(-1.4, -0.1);
        }
        let mouse = self.world_mouse();
        let dx = mouse.x - self.start_pos.x;
        let dy = mouse.y - self.start_pos.y;
        let raw = dy.atan2(dx);
        let sens = settings.controls.mouse_sensitivity;
        // trackpad enhancer calms the gain; keyboard rig smooths the chase
        let gain = if self.eq_trackpad {
            1.0 + (sens - 1.0) * 0.5
        } else {
            sens
        };
        let target = (-0.7 + (raw + 0.7) * gain).clamp(-1.4, -0.1);
        if self.eq_keyboard {
            self.aim_angle += (target - self.aim_angle) * 0.35;
        } else {
            self.aim_angle = target;
        }

        if settings.controls.throw_key.released() {
            self.phase = ThrowPhase::Throwing;
        }

        if self.charge_time >= self.config.max_charge_time {
            self.phase = ThrowPhase::Throwing;
        }
    }

    fn update_throwing(&mut self, _dt: f32, _audio: &mut AudioManager) {
        let force = self.config.min_throw_force
            + (self.config.max_throw_force - self.config.min_throw_force) * self.charge;
        let mass = 2.5;
        let width = 64.0;
        let height = 40.0;

        self.projectile = Some(ProjectileState::new(
            self.start_pos,
            self.aim_angle,
            force,
            mass,
            width,
            height,
        ));
        self.next_milestone_m = MILESTONE_STEP_M;
        self.milestone_toast = None;
        self.phase = ThrowPhase::Flying;
        self.midair_charges = if self.eq_battery { 2 } else { 1 };
        self.gliding = false;
        self.throw_count += 1;
        let release_charge = self.charge;
        self.charge = 0.0;
        self.charge_time = 0.0;

        // no launch whoosh: the throw recordings belong to the touchdown.
        // remember which twin this throw earned and play it on first contact below.
        self.release_heavy = release_charge >= 0.85;
        self.release_sound_played = false;
        self.trigger_screen_shake(0.3);
    }

    fn update_flying(
        &mut self,
        dt: f32,
        _progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        let mut bounce_started = false;
        let classic = self.is_classic();
        if let Some(proj) = &mut self.projectile {
            // one mid-air verb per throw. the dell only gets so many favors.
            if self.midair_charges > 0 && settings.controls.throw_key.pressed() {
                self.midair_charges -= 1;
                if classic {
                    proj.velocity.y -= 420.0;
                } else {
                    self.gliding = true;
                }
                if classic {
                    audio.play_sound("menu_navigate");
                }
            }
            if self.gliding && !proj.bouncing {
                if settings.controls.throw_key.down() {
                    proj.velocity.y = proj.velocity.y.min(180.0);
                } else {
                    self.gliding = false;
                }
            }
            proj.update(dt, &self.config, self.ground_y);
            if let Some(m) = crossed_milestone(proj.distance_metres(), &mut self.next_milestone_m) {
                self.milestone_toast = Some((m, 1.6));
            }

            if proj.bounced_this_update {
                if !self.release_sound_played {
                    // first touchdown: this is where the throw sound lives now.
                    // 2.wav is clipping at the source, so it gets the tamer gain.
                    if self.release_heavy {
                        audio.play_sound_with_volume("throw_heavy", 0.35);
                    } else {
                        audio.play_sound_with_volume("throw", 0.8);
                    }
                    self.release_sound_played = true;
                } else {
                    audio.play_sound_with_volume("bounce", 0.6);
                }
                let count = if self.eq_gpu { 12 } else { 8 };
                let parts = spawn_impact_particles(
                    proj.position,
                    proj.velocity,
                    Color::new(0.8, 0.6, 0.3, 1.0),
                    count,
                );
                self.particles.extend(parts);
                bounce_started = true;
                self.impact_timer = 0.2;
                self.gliding = false;
            }

            if !proj.is_moving() && !proj.bouncing {
                self.phase = ThrowPhase::Landed;
            }

            self.camera_offset.x = (proj.position.x - 300.0).max(0.0);
        }
        if bounce_started {
            self.trigger_screen_shake(0.15);
        }
    }

    fn update_landed(
        &mut self,
        _dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        if let Some(proj) = self.projectile {
            let charge_ratio = self.charge_time / self.config.max_charge_time;
            let result = calculate_throw_result(&proj, &self.config, charge_ratio);

            let mut bolts_earned = result.score;

            if result.critical {
                bolts_earned = (bolts_earned as f32 * 2.0) as u64;
                audio.play_sound("success_chime");
                self.trigger_screen_shake(0.5);
                self.upgrade_notification = Some(("CRITICAL IMPACT!".to_string(), 2.0));
            }

            if result.perfect {
                bolts_earned = (bolts_earned as f32 * 1.5) as u64;
                self.upgrade_notification = Some(("PERFECT THROW!".to_string(), 2.0));
                if !settings.reduced_motion() {
                    self.freeze_timer = 0.08;
                }
            }

            self.combo += 1;
            let combo_bonus = (self.combo as f32 * 0.1).min(2.0);
            bolts_earned = (bolts_earned as f32 * (1.0 + combo_bonus)) as u64;
            if self.eq_ram {
                bolts_earned = (bolts_earned as f32 * 1.1) as u64;
            }

            if self.endless {
                let dm = proj.distance_metres();
                self.run_throws += 1;
                self.run_distance_m += dm as f64;
                self.run_best_combo = self.run_best_combo.max(self.combo);
                if dm >= self.target_m {
                    let bonus = (30.0 + self.target_m * 0.6) as u64;
                    bolts_earned += bonus;
                    self.target_flash = 2.0;
                    self.upgrade_notification = Some((
                        format!("TARGET {:.0} m HIT  +{bonus} bolts", self.target_m),
                        2.4,
                    ));
                }
                // escalating targets: +15 m every throw, capped past the horizon
                self.target_m = (self.target_m + 15.0).min(600.0);
            }

            progression.add_currency(bolts_earned);
            progression.record_throw(proj.total_distance, bolts_earned, self.combo, "standard");

            if result.critical {
                progression.record_critical();
            }
            if result.perfect {
                progression.record_perfect_throw();
            }

            audio.play_sound_with_volume("impact_heavy", 0.7);
            audio.play_sound_with_volume("coin", 0.5);
            self.trigger_screen_shake(0.2);

            let bolt_count = if self.eq_gpu { 18 } else { 12 };
            let bolt_parts =
                spawn_bolt_particles(proj.position, bolt_count, Color::new(1.0, 0.85, 0.2, 1.0));
            self.particles.extend(bolt_parts);

            self.last_throw_result = Some(result);
            self.show_result_timer = 3.0;
            self.phase = ThrowPhase::Result;
        }
    }

    pub(crate) fn dismiss_result(&mut self, settings: &Settings) {
        self.phase = ThrowPhase::Aiming;
        self.projectile = None;
        self.camera_offset = Vec2::ZERO;
        self.last_throw_result = None;
        // the click (or space) that closed the plate is usually still held.
        // aiming must wait for a real release and a fresh press, otherwise
        // one click dismisses the result and instantly charges the next throw.
        self.await_throw_release = settings.controls.throw_key.down() || self.touch_primary_down;
    }

    #[allow(dead_code)] // test accessor
    pub(crate) fn phase(&self) -> ThrowPhase {
        self.phase
    }

    #[allow(dead_code)] // test accessor
    pub(crate) fn awaiting_release(&self) -> bool {
        self.await_throw_release
    }

    #[cfg(test)]
    pub(crate) fn debug_set_result(&mut self) {
        self.phase = ThrowPhase::Result;
        self.show_result_timer = 5.0;
    }

    fn update_result(&mut self, dt: f32, settings: &Settings) {
        self.show_result_timer -= dt;
        if self.show_result_timer <= 0.0 || settings.controls.throw_key.pressed() {
            self.dismiss_result(settings);
        }
    }

    fn update_particles(&mut self, dt: f32) {
        self.particles.retain_mut(|p| {
            p.update(dt, self.config.gravity);
            p.is_alive()
        });
    }

    fn update_camera(&mut self, dt: f32) {
        if let Some(proj) = &self.projectile {
            let tx = (proj.position.x - 300.0).max(0.0);
            self.camera_offset.x += (tx - self.camera_offset.x) * (dt * 5.0).min(1.0);
        } else {
            self.camera_offset.x += (0.0 - self.camera_offset.x) * (dt * 5.0).min(1.0);
        }
        let zoom_target = if self.reduced_motion {
            1.0
        } else if let Some(proj) = &self.projectile {
            (900.0 / (900.0 + proj.position.x * 0.35)).clamp(0.6, 1.0)
        } else {
            1.0
        };
        self.camera_zoom += (zoom_target - self.camera_zoom) * (dt * 3.0).min(1.0);
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        let cam = self.camera();
        set_camera(&cam);
        self.draw_background_world(assets);
        self.draw_ground_world(assets, ui);
        self.draw_particles();
        if let Some(proj) = &self.projectile {
            self.draw_projectile(assets, proj, &progression.save_data.equipped_cosmetics);
        } else if matches!(self.phase, ThrowPhase::Aiming | ThrowPhase::Charging) {
            self.draw_held_dell(assets, &progression.save_data.equipped_cosmetics);
        }
        self.draw_aim_line(ui);
        self.draw_charge_arc(ui);
        set_default_camera();

        self.draw_hud(assets, ui, progression);

        if let Some(result) = &self.last_throw_result {
            self.draw_result(ui, result);
        }
        if let Some((text, timer)) = &self.upgrade_notification {
            self.draw_notification(ui, text, *timer);
        }
        if self.paused {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::new(INK.r, INK.g, INK.b, 0.6),
            );
            let panel = Rect::new(
                screen_width() / 2.0 - 180.0,
                screen_height() / 2.0 - 95.0,
                360.0,
                190.0,
            );
            plate(panel, 16.0, crate::ui::PANEL, 3.0);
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
    }

    fn draw_background_world(&self, assets: &AssetManager) {
        let cam = self.camera();
        let view_h = screen_height() / self.camera_zoom;
        let view_w = screen_width() / self.camera_zoom;
        let top = cam.target.y - view_h / 2.0;
        let left = cam.target.x - view_w / 2.0;
        if let Some(tex) = assets.art("bg_throw_carpark") {
            // anchor the painted horizon (76.4% of the image) to the physics ground
            let aspect = tex.width() / tex.height();
            let tile_h = view_h.max(view_w / aspect);
            let tile_w = tile_h * aspect;
            let y = self.ground_y - tile_h * 0.764;
            let par = (self.camera_offset.x * 0.25) % tile_w;
            let mut x = left - par - tile_w;
            while x < left + view_w {
                draw_texture_ex(
                    tex,
                    x,
                    y,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                    DrawTextureParams {
                        dest_size: Some(vec2(tile_w, tile_h)),
                        ..Default::default()
                    },
                );
                x += tile_w;
            }
        } else if let Some(bg) = assets.get("background_gameplay") {
            let scale = view_h / bg.height();
            let tile_w = bg.width() * scale;
            let off = -((self.camera_offset.x * 0.3) % tile_w);
            for i in -1..=2 {
                draw_texture_ex(
                    bg,
                    left + off + i as f32 * tile_w,
                    top,
                    Color::new(0.4, 0.4, 0.45, 1.0),
                    DrawTextureParams {
                        dest_size: Some(vec2(tile_w, view_h)),
                        ..Default::default()
                    },
                );
            }
        }
    }

    fn draw_ground_world(&self, assets: &AssetManager, _ui: &UiManager) {
        let cam = self.camera();
        let view_w = screen_width() / self.camera_zoom;
        let view_h = screen_height() / self.camera_zoom;
        let left = cam.target.x - view_w / 2.0;
        draw_rectangle(
            left - 100.0,
            self.ground_y,
            view_w + 200.0,
            view_h,
            Color::new(0.141, 0.114, 0.271, 0.55),
        );
        draw_line(
            left - 100.0,
            self.ground_y,
            left + view_w + 100.0,
            self.ground_y,
            3.0,
            INK,
        );
        // distance posts: every 10 m of real travel from the launch point.
        // drawn in world space, so the camera can zoom all it wants without lying.
        {
            let step_px = MILESTONE_STEP_M * PX_PER_METER;
            let first_m = ((left - self.start_pos.x) / step_px).ceil() * MILESTONE_STEP_M;
            let mut m = first_m.max(MILESTONE_STEP_M);
            loop {
                let wx = self.start_pos.x + m * PX_PER_METER;
                if wx > left + view_w + 100.0 {
                    break;
                }
                let tall = (m as u32) % 50 == 0;
                let post_h = if tall { 64.0 } else { 44.0 };
                draw_rectangle(wx - 2.0, self.ground_y - post_h, 4.0, post_h, SODIUM);
                draw_rectangle(wx - 2.0, self.ground_y - post_h, 4.0, 3.0, INK);
                let label = format!("{m:.0} m");
                let dims = measure_text(&label, _ui.font("condensed-bold"), 20, 1.0);
                draw_text_ex(
                    &label,
                    wx - dims.width / 2.0,
                    self.ground_y - post_h - 8.0,
                    TextParams {
                        font: _ui.font("condensed-bold"),
                        font_size: 20,
                        color: PAPER,
                        ..Default::default()
                    },
                );
                m += MILESTONE_STEP_M;
            }
        }
        // endless run target beacon
        if self.endless {
            let tx = self.start_pos.x + self.target_m * PX_PER_METER;
            if tx > left - 100.0 && tx < left + view_w + 100.0 {
                let pulse = 1.0 + (self.time * 4.0).sin() * 0.12 + self.target_flash * 0.25;
                let col = Color::new(0.25, 0.95, 1.0, 0.9);
                draw_rectangle(
                    tx - 3.0,
                    self.ground_y - 150.0 * pulse,
                    6.0,
                    150.0 * pulse,
                    col,
                );
                draw_triangle(
                    vec2(tx + 3.0, self.ground_y - 150.0 * pulse),
                    vec2(tx + 46.0, self.ground_y - 136.0 * pulse),
                    vec2(tx + 3.0, self.ground_y - 122.0 * pulse),
                    col,
                );
                let label = format!("TARGET {:.0} m", self.target_m);
                let d = measure_text(&label, _ui.font("condensed-bold"), 22, 1.0);
                draw_text_ex(
                    &label,
                    tx - d.width / 2.0,
                    self.ground_y - 162.0 * pulse,
                    TextParams {
                        font: _ui.font("condensed-bold"),
                        font_size: 22,
                        color: PAPER,
                        ..Default::default()
                    },
                );
            }
        }
        // previous throwers' problems, lying around as scenery
        for wx in [750.0, 1500.0, 2400.0] {
            if wx > left - 200.0 && wx < left + view_w + 200.0 {
                assets.draw_art_sized(
                    "dell_tower_ko",
                    vec2(wx, self.ground_y - 26.0),
                    0.33,
                    1.35,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                );
            }
        }
    }

    fn hand_pos(&self) -> Vec2 {
        vec2(self.start_pos.x + 54.0, self.ground_y - 165.0)
    }

    fn draw_held_dell(&self, assets: &AssetManager, cosmetics: &[crate::game::garage::Cosmetic]) {
        let (dw, dh) = if self.is_classic() {
            (92.0, 137.0)
        } else {
            (120.0, 102.0)
        };
        let mut held_center = vec2(self.start_pos.x + 46.0, self.ground_y - 118.0);
        if self.phase == ThrowPhase::Charging && self.charge > 0.9 && !self.reduced_motion {
            held_center.x += (self.time * 40.0).sin() * 2.0;
        }
        if cosmetics.contains(&crate::game::garage::Cosmetic::VisnuxTree) {
            assets.draw_visnux_skin(held_center, vec2(dw, dh), self.aim_angle * 0.35);
        } else {
            assets.draw_dell_sprite(
                self.dell_model,
                crate::assets::DellMood::Calm,
                held_center,
                vec2(dw, dh),
                self.aim_angle * 0.35,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        }
        assets.draw_cosmetic_overlay(cosmetics, held_center, vec2(dw, dh));
    }

    fn draw_projectile(
        &self,
        assets: &AssetManager,
        proj: &ProjectileState,
        cosmetics: &[crate::game::garage::Cosmetic],
    ) {
        let (mut dw, mut dh) = if self.is_classic() {
            (110.0, 164.0)
        } else {
            (150.0, 127.0)
        };
        if self.impact_timer > 0.0 {
            let phase = if self.impact_timer > 0.12 {
                1.0
            } else {
                self.impact_timer / 0.12
            };
            dw *= 1.0 + 0.25 * phase;
            dh *= 1.0 - 0.25 * phase;
        }
        let mood = match self.phase {
            ThrowPhase::Landed | ThrowPhase::Result => crate::assets::DellMood::Ko,
            _ if proj.bouncing => crate::assets::DellMood::Calm,
            _ => crate::assets::DellMood::Panic,
        };
        let center = vec2(proj.position.x, proj.position.y - (dh - proj.height) / 2.0);
        if cosmetics.contains(&crate::game::garage::Cosmetic::VisnuxTree) {
            assets.draw_visnux_skin(center, vec2(dw, dh), proj.rotation);
        } else {
            assets.draw_dell_sprite(
                self.dell_model,
                mood,
                center,
                vec2(dw, dh),
                proj.rotation,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        }
        assets.draw_cosmetic_overlay(cosmetics, center, vec2(dw, dh));
    }

    fn draw_aim_line(&self, ui: &UiManager) {
        if !matches!(self.phase, ThrowPhase::Aiming | ThrowPhase::Charging) {
            return;
        }
        let from = self.hand_pos();
        let len = 150.0 + self.charge * 200.0;
        let segments = 20;
        for i in 0..segments {
            let t = i as f32 / segments as f32;
            let nt = (i + 1) as f32 / segments as f32;
            let a = vec2(
                from.x + self.aim_angle.cos() * len * t,
                from.y + self.aim_angle.sin() * len * t,
            );
            let b = vec2(
                from.x + self.aim_angle.cos() * len * nt,
                from.y + self.aim_angle.sin() * len * nt,
            );
            let alpha = (1.0 - t * 0.7) * 0.7;
            let c = ui.theme.primary;
            draw_line(a.x, a.y, b.x, b.y, 3.0, Color::new(c.r, c.g, c.b, alpha));
        }
        let end = vec2(
            from.x + self.aim_angle.cos() * len,
            from.y + self.aim_angle.sin() * len,
        );
        draw_circle(end.x, end.y, 6.0, ui.theme.primary);
    }

    fn draw_charge_arc(&self, ui: &UiManager) {
        if self.phase != ThrowPhase::Charging {
            return;
        }
        let center = vec2(self.start_pos.x + 46.0, self.ground_y - 118.0);
        let radius = 120.0;
        let start_a = -2.4;
        let end_a = -0.7;
        let color = if self.charge > 0.95 {
            ui.theme.warning
        } else {
            ui.theme.primary
        };
        let steps = 24;
        let upto = (steps as f32 * self.charge) as usize;
        for i in 0..upto.min(steps) {
            let a1 = start_a + (end_a - start_a) * i as f32 / steps as f32;
            let a2 = start_a + (end_a - start_a) * (i + 1) as f32 / steps as f32;
            draw_line(
                center.x + a1.cos() * radius,
                center.y + a1.sin() * radius,
                center.x + a2.cos() * radius,
                center.y + a2.sin() * radius,
                5.0,
                color,
            );
        }
    }

    // top-left distance block: every row derives from the one above it, so the
    // label, value, milestone toast and notification can never collide at any
    // window size or digit count
    fn hud_block() -> (f32, f32, f32, f32) {
        // (label baseline, value baseline, toast baseline, block bottom)
        let margin = 24.0;
        let label_size = 15.0;
        let value_size = 48.0;
        let toast_size = 24.0;
        let label_y = margin + label_size;
        let value_y = label_y + 10.0 + value_size * 0.8;
        let toast_y = value_y + 10.0 + toast_size;
        (label_y, value_y, toast_y, toast_y + 6.0)
    }

    fn draw_hud(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        let (label_y, value_y, toast_y, _) = Self::hud_block();
        draw_text_ex(
            "DISTANCE",
            24.0,
            label_y,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 15,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        let dist_text = if let Some(proj) = &self.projectile {
            format!("{:.1} m", proj.distance_metres())
        } else {
            "0.0 m".to_string()
        };
        draw_text_ex(
            &dist_text,
            24.0,
            value_y,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 48,
                color: PAPER,
                ..Default::default()
            },
        );
        if let Some((m, timer)) = &self.milestone_toast {
            let alpha = (timer / 1.6).clamp(0.0, 1.0);
            draw_text_ex(
                &format!("{m:.0} m"),
                24.0,
                toast_y,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 24,
                    color: Color::new(SODIUM.r, SODIUM.g, SODIUM.b, alpha),
                    ..Default::default()
                },
            );
        }

        if self.endless {
            let pw = 380.0_f32;
            let ph = 62.0_f32;
            let px = screen_width() / 2.0 - pw / 2.0;
            let py = 14.0;
            plate(Rect::new(px, py, pw, ph), 12.0, INK, 3.0);
            let title = "ENDLESS RUN";
            let _td = measure_text(title, ui.font("condensed-bold"), 16, 1.0);
            draw_text_ex(
                title,
                px + 16.0,
                py + 22.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 16,
                    color: ui.theme.primary,
                    ..Default::default()
                },
            );
            let body = format!(
                "{:.0} m  ·  {} throws  ·  best x{}",
                self.run_distance_m, self.run_throws, self.run_best_combo
            );
            draw_text_ex(
                &body,
                px + 16.0,
                py + 48.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 22,
                    color: PAPER,
                    ..Default::default()
                },
            );
            let t = format!("NEXT {:.0} m", self.target_m);
            let tdim = measure_text(&t, ui.font("condensed-bold"), 18, 1.0);
            draw_text_ex(
                &t,
                px + pw - 16.0 - tdim.width,
                py + 40.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 18,
                    color: if self.target_flash > 0.0 {
                        SODIUM
                    } else {
                        ui.theme.text_secondary
                    },
                    ..Default::default()
                },
            );
        }

        let bw = 180.0;
        let bx = screen_width() - 24.0 - bw;
        let brect = Rect::new(bx, 16.0, bw, 44.0);
        plate(brect, 10.0, INK, 3.0);
        if let Some(tex) = assets.art("icon_bolt") {
            let d = vec2(24.0, 24.0);
            draw_texture_ex(
                tex,
                brect.x + 12.0,
                brect.center().y - d.y / 2.0,
                SODIUM,
                DrawTextureParams {
                    dest_size: Some(d),
                    ..Default::default()
                },
            );
        }
        let bolts_text = format!("{}", progression.currency());
        let bd = measure_text(&bolts_text, ui.font("condensed-bold"), 26, 1.0);
        draw_text_ex(
            &bolts_text,
            brect.right() - 14.0 - bd.width,
            brect.center().y + 9.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 26,
                color: PAPER,
                ..Default::default()
            },
        );

        // pause plate below bolts; rect must match pause_button exactly or clicks land on air
        let prect = self.pause_button.rect;
        let hovered = prect.contains(Vec2::from(mouse_position()));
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

        let throws_text = format!("THROWS {}", self.throw_count);
        draw_text_ex(
            &throws_text,
            24.0,
            screen_height() - 24.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 22,
                color: PAPER,
                ..Default::default()
            },
        );
        if self.combo > 1 {
            let combo_text = format!("COMBO x{}", self.combo);
            let cd = measure_text(&combo_text, ui.font("condensed-bold"), 24, 1.0);
            draw_text_ex(
                &combo_text,
                24.0,
                screen_height() - 58.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 24,
                    color: ui.theme.warning,
                    ..Default::default()
                },
            );
            let _ = cd;
        }
    }

    fn draw_result(&self, ui: &UiManager, result: &crate::physics::ThrowResult) {
        let panel_w = 400.0;
        let panel_h = 280.0;
        let x = screen_width() / 2.0 - panel_w / 2.0;
        let y = screen_height() / 2.0 - panel_h / 2.0;

        plate(
            Rect::new(x, y, panel_w, panel_h),
            16.0,
            crate::ui::PANEL,
            3.0,
        );

        let title = if result.perfect {
            "PERFECT THROW!"
        } else if result.critical {
            "CRITICAL IMPACT!"
        } else {
            "THROW RESULT"
        };
        let title_color = if result.perfect {
            ui.theme.warning
        } else if result.critical {
            ui.theme.error
        } else {
            ui.theme.primary
        };
        let title_dims = measure_text(title, ui.font("condensed-bold"), 32, 1.0);
        draw_text_ex(
            title,
            x + panel_w / 2.0 - title_dims.width / 2.0,
            y + 52.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 32,
                color: title_color,
                ..Default::default()
            },
        );

        let stats = [
            (
                format!("Distance: {:.1}m", result.distance / PX_PER_METER),
                ui.theme.text_primary,
            ),
            (format!("Score: {}", result.score), ui.theme.primary),
            (
                format!("Bounces: {}", result.bounces),
                ui.theme.text_secondary,
            ),
            (
                format!("Max Height: {:.1}m", result.max_height / PX_PER_METER),
                ui.theme.text_secondary,
            ),
            (
                format!("Combo: x{:.1}", result.combo_multiplier),
                ui.theme.warning,
            ),
        ];
        for (i, (text, color)) in stats.iter().enumerate() {
            let ty = y + 96.0 + i as f32 * 34.0;
            let dims = measure_text(text, ui.font("regular"), 18, 1.0);
            draw_text_ex(
                text,
                x + panel_w / 2.0 - dims.width / 2.0,
                ty,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color: *color,
                    ..Default::default()
                },
            );
        }

        let hint = "ESC / Enter / Click: continue, then throw when ready";
        let hint_dims = measure_text(hint, ui.font("regular"), 14, 1.0);
        draw_text_ex(
            hint,
            x + panel_w / 2.0 - hint_dims.width / 2.0,
            y + panel_h - 24.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    fn draw_notification(&self, ui: &UiManager, text: &str, timer: f32) {
        let alpha = (timer / 2.0).min(1.0);
        let dims = measure_text(text, ui.font("condensed-bold"), 28, 1.0);
        let (_, _, _, block_bottom) = Self::hud_block();
        draw_text_ex(
            text,
            screen_width() / 2.0 - dims.width / 2.0,
            block_bottom + 34.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 28,
                color: Color::new(
                    ui.theme.warning.r,
                    ui.theme.warning.g,
                    ui.theme.warning.b,
                    alpha,
                ),
                ..Default::default()
            },
        );
    }

    fn draw_particles(&self) {
        for particle in &self.particles {
            particle.draw();
        }
    }

    pub fn trigger_screen_shake(&mut self, intensity: f32) {
        if !self.shake_enabled || self.reduced_motion {
            return;
        }
        self.screen_shake_timer = intensity.max(self.screen_shake_timer);
    }

    pub fn should_return_to_menu(&self) -> bool {
        self.return_to_menu
    }

    // the mode-select state owns the transition; the thrower only raises the request
    pub fn clear_return_request(&mut self) {
        self.return_to_menu = false;
    }

    pub fn cleanup(&mut self) {
        self.particles.clear();
    }
}
