use macroquad::prelude::*;

use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::progression::Progression;
use crate::game::{ThrowingGameplay, SANDBOX_GROUND_Y};
use crate::settings::Settings;
use crate::ui::{
    draw_rectangle_rounded, draw_rectangle_rounded_lines, Button, ButtonStyle, UiManager,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Story,
    Endless,
    Sandbox,
    InstallationChallenge,
    ThrowingRange,
    Surfers,
    RepairDells,
    DellDefense,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModeCategory {
    Root,
    Standard,
    Haliade,
}

pub struct GameModes {
    selected_mode: Option<GameMode>,
    return_to_menu: bool,
    mode_buttons: Vec<ModeButton>,
    sandbox_objects: Vec<SandboxObject>,
    sandbox_selected: SandboxObjectType,
    sandbox_paused: bool,
    throwing_range_targets: Vec<RangeTarget>,
    throwing_range_score: u32,
    throwing_range_shots: u32,
    range_was_charging: bool,
    classic_open: bool,
    category: ModeCategory,
    repair_selected: bool,
    defense_selected: bool,
    install_selected: bool,
    manage_selected: bool,
    installed: bool,
    surfer_selected: bool,
    tutorial_selected: bool,
    surfers_unlocked: bool,
    defense_note_timer: f32,
    hub_buttons: Vec<Button>,
    back_button: Button,
}

#[derive(Debug, Clone)]
struct ModeButton {
    mode: GameMode,
    rect: Rect,
    button: Button,
    unlocked: bool,
    label: &'static str,
}

#[derive(Debug, Clone)]
struct SandboxObject {
    position: Vec2,
    velocity: Vec2,
    size: Vec2,
    rotation: f32,
    angular_velocity: f32,
    color: Color,
    object_type: SandboxObjectType,
    lifetime: f32,
    exploded: bool,
}

impl SandboxObject {
    fn rect(&self) -> Rect {
        Rect::new(
            self.position.x - self.size.x / 2.0,
            self.position.y - self.size.y / 2.0,
            self.size.x,
            self.size.y,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SandboxObjectType {
    Dell,
    Cube,
    Sphere,
    Platform,
    Explosive,
}

#[derive(Debug, Clone)]
struct RangeTarget {
    position: Vec2,
    size: Vec2,
    health: f32,
    max_health: f32,
    active: bool,
    points: u32,
}

impl GameModes {
    pub fn new() -> Self {
        let modes = vec![
            (
                GameMode::Story,
                "STORY MODE",
                "Progress through the Haliade installation disaster",
                "📖",
                true,
            ),
            (
                GameMode::Endless,
                "ENDLESS",
                "Throw until you can't throw no more",
                "∞",
                true,
            ),
            (
                GameMode::Sandbox,
                "SANDBOX",
                "Free physics playground",
                "🧪",
                true,
            ),
            (
                GameMode::InstallationChallenge,
                "INSTALL CHALLENGE",
                "Speedrun the installation",
                "💿",
                false,
            ),
            (
                GameMode::ThrowingRange,
                "THROWING RANGE",
                "Practice your aim and power",
                "🎯",
                true,
            ),
        ];

        let mut mode_buttons = Vec::new();
        for (i, (mode, label, _desc, _icon, unlocked)) in modes.into_iter().enumerate() {
            let row = i / 2;
            let col = i % 2;
            let x = screen_width() / 2.0 - 320.0 + col as f32 * 340.0;
            let y = 200.0 + row as f32 * 180.0;
            let button = Button::new(Rect::new(x, y + 100.0, 300.0, 50.0), label);
            mode_buttons.push(ModeButton {
                mode,
                rect: Rect::new(x, y, 300.0, 160.0),
                button,
                unlocked,
                label,
            });
        }

        let throwing_range_targets = Self::create_range_targets();

        Self {
            selected_mode: None,
            return_to_menu: false,
            mode_buttons,
            sandbox_objects: Vec::new(),
            sandbox_selected: SandboxObjectType::Dell,
            sandbox_paused: false,
            throwing_range_targets,
            throwing_range_score: 0,
            throwing_range_shots: 0,
            range_was_charging: false,
            classic_open: false,
            category: ModeCategory::Root,
            repair_selected: false,
            defense_selected: false,
            install_selected: false,
            manage_selected: false,
            installed: false,
            surfer_selected: false,
            tutorial_selected: false,
            surfers_unlocked: true,
            defense_note_timer: 0.0,
            hub_buttons: vec![
                Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Classic"),
                Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Surfers"),
                Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Defense"),
            ],
            back_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Back"),
        }
    }

    pub fn reset_on_entry(&mut self) {
        self.selected_mode = None;
        self.return_to_menu = false;
        self.range_was_charging = false;
        self.classic_open = false;
        self.category = ModeCategory::Root;
        self.repair_selected = false;
        self.defense_selected = false;
        self.install_selected = false;
        self.tutorial_selected = false;
        self.surfer_selected = false;
        self.defense_note_timer = 0.0;
    }

    fn door_rects(view: &crate::ui::View) -> [Rect; 3] {
        let xs = [56.0, view.w / 2.0 - 184.0, view.w - 424.0];
        [
            Rect::new(xs[0], 180.0, 368.0, 380.0),
            Rect::new(xs[1], 180.0, 368.0, 380.0),
            Rect::new(xs[2], 180.0, 368.0, 380.0),
        ]
    }

    fn category_rects(view: &crate::ui::View) -> [Rect; 2] {
        let pw = ((view.w - 168.0) / 2.0).max(280.0);
        [
            Rect::new(56.0, 180.0, pw, 380.0),
            Rect::new(56.0 + pw + 56.0, 180.0, pw, 380.0),
        ]
    }

    fn haliade_rows(view: &crate::ui::View) -> Vec<(u8, Rect, &'static str)> {
        let compact = view.h < 660.0;
        let y0 = if compact { 120.0 } else { 150.0 };
        let step = if compact { 56.0 } else { 74.0 };
        let h = if compact { 48.0 } else { 62.0 };
        let defs: [(u8, &str); 3] = [
            (0, "Diagnose, repair, and throw away. Endlessly."),
            (1, "The story. From BIOS to desktop."),
            (2, "More shifts opening later."),
        ];
        defs.iter()
            .enumerate()
            .map(|(i, (k, d))| (*k, Rect::new(56.0, y0 + i as f32 * step, 640.0, h), *d))
            .collect()
    }

    fn variant_rows(view: &crate::ui::View) -> Vec<(GameMode, Rect, &'static str)> {
        let compact = view.h < 660.0;
        let y0 = if compact { 120.0 } else { 150.0 };
        let step = if compact { 56.0 } else { 74.0 };
        let h = if compact { 48.0 } else { 62.0 };
        let defs: [(GameMode, &str); 4] = [
            (GameMode::Story, "Story throws in the car park"),
            (GameMode::Endless, "Throw until you cannot throw any more"),
            (GameMode::ThrowingRange, "Practice aim and power"),
            (GameMode::Sandbox, "Free physics playground"),
        ];
        defs.iter()
            .enumerate()
            .map(|(i, (m, d))| (*m, Rect::new(56.0, y0 + i as f32 * step, 640.0, h), *d))
            .collect()
    }

    pub fn take_surfer_selected(&mut self) -> bool {
        let was = self.surfer_selected;
        self.surfer_selected = false;
        was
    }

    pub fn take_defense_selected(&mut self) -> bool {
        let was = self.defense_selected;
        self.defense_selected = false;
        was
    }

    pub fn take_repair_selected(&mut self) -> bool {
        let was = self.repair_selected;
        self.repair_selected = false;
        was
    }

    pub fn set_installed(&mut self, installed: bool) {
        self.installed = installed;
    }

    pub fn take_manage_selected(&mut self) -> bool {
        let was = self.manage_selected;
        self.manage_selected = false;
        was
    }

    pub fn take_install_selected(&mut self) -> bool {
        let was = self.install_selected;
        self.install_selected = false;
        was
    }

    pub fn take_tutorial_selected(&mut self) -> bool {
        let was = self.tutorial_selected;
        self.tutorial_selected = false;
        was
    }

    fn tutorial_chip_rect(door: &Rect) -> Rect {
        Rect::new(door.x + 24.0, door.y + 314.0, 150.0, 36.0)
    }

    fn tutorial_chip_clicked(&self, door: &Rect, view: &crate::ui::View, mouse: &Vec2) -> bool {
        self.surfers_unlocked
            && Self::tutorial_chip_rect(door).contains(*mouse)
            && is_mouse_button_released(MouseButton::Left)
            && view.w > 0.0
    }

    fn create_range_targets() -> Vec<RangeTarget> {
        vec![
            RangeTarget {
                position: Vec2::new(400.0, 400.0),
                size: Vec2::new(60.0, 80.0),
                health: 100.0,
                max_health: 100.0,
                active: true,
                points: 100,
            },
            RangeTarget {
                position: Vec2::new(700.0, 350.0),
                size: Vec2::new(50.0, 70.0),
                health: 150.0,
                max_health: 150.0,
                active: true,
                points: 200,
            },
            RangeTarget {
                position: Vec2::new(1000.0, 420.0),
                size: Vec2::new(40.0, 60.0),
                health: 200.0,
                max_health: 200.0,
                active: true,
                points: 300,
            },
            RangeTarget {
                position: Vec2::new(1300.0, 380.0),
                size: Vec2::new(80.0, 100.0),
                health: 100.0,
                max_health: 100.0,
                active: true,
                points: 150,
            },
            RangeTarget {
                position: Vec2::new(1600.0, 410.0),
                size: Vec2::new(30.0, 50.0),
                health: 300.0,
                max_health: 300.0,
                active: true,
                points: 500,
            },
        ]
    }

    pub fn update(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        let view = crate::ui::View::new(
            settings.ui_scale() * if settings.larger_text() { 1.2 } else { 1.0 },
        );
        let mouse = view.mouse();
        let screen_mouse = Vec2::from(mouse_position());

        if self.defense_note_timer > 0.0 {
            self.defense_note_timer -= dt;
        }

        if settings.controls.menu_key.pressed() {
            if self.classic_open {
                self.classic_open = false;
            } else if self.category != ModeCategory::Root {
                self.category = ModeCategory::Root;
                audio.play_sound("menu_navigate");
            } else {
                self.return_to_menu = true;
            }
            return;
        }

        if self.category == ModeCategory::Root {
            for (i, r) in Self::category_rects(&view).iter().enumerate() {
                if r.contains(mouse) && is_mouse_button_released(MouseButton::Left) {
                    self.category = if i == 0 {
                        ModeCategory::Standard
                    } else {
                        ModeCategory::Haliade
                    };
                    audio.play_sound("menu_select");
                }
            }
            self.back_button.rect = view.rect(Rect::new(56.0, view.h - 84.0, 180.0, 52.0));
            if self.back_button.update(dt, screen_mouse) {
                self.return_to_menu = true;
                audio.play_sound("menu_navigate");
            }
            return;
        }

        if self.category == ModeCategory::Haliade {
            for (kind, row, _desc) in Self::haliade_rows(&view) {
                if row.contains(mouse) && is_mouse_button_released(MouseButton::Left) {
                    match kind {
                        0 => {
                            self.repair_selected = true;
                            audio.play_sound("menu_select");
                        }
                        1 => {
                            if self.installed {
                                self.manage_selected = true;
                            } else {
                                self.install_selected = true;
                            }
                            audio.play_sound("menu_select");
                        }
                        _ => audio.play_sound("error_beep"),
                    }
                }
            }
            self.back_button.rect = view.rect(Rect::new(56.0, view.h - 84.0, 180.0, 52.0));
            if self.back_button.update(dt, screen_mouse) {
                self.category = ModeCategory::Root;
                audio.play_sound("menu_navigate");
            }
            return;
        }

        if self.classic_open {
            // variant rows reuse the persistent mode buttons (screen-space rects)
            for (mode, row, _desc) in Self::variant_rows(&view) {
                let Some(btn) = self.mode_buttons.iter_mut().find(|b| b.mode == mode) else {
                    continue;
                };
                btn.rect = row;
                btn.button.rect = view.rect(row);
                btn.button.style = if btn.unlocked {
                    ButtonStyle::Primary
                } else {
                    ButtonStyle::Disabled
                };
                btn.button.enabled = btn.unlocked;
                if btn.button.update(dt, screen_mouse) {
                    self.selected_mode = Some(btn.mode);
                    audio.play_sound("menu_select");
                }
            }
            self.back_button.rect = view.rect(Rect::new(56.0, view.h - 84.0, 180.0, 52.0));
            if self.back_button.update(dt, screen_mouse) {
                self.classic_open = false;
                audio.play_sound("menu_navigate");
            }
            return;
        }

        let doors = Self::door_rects(&view);
        for (i, door) in doors.iter().enumerate() {
            let btn = &mut self.hub_buttons[i];
            btn.rect = view.rect(*door);
            btn.enabled = true; // defense door stays clickable for its locked note
            if btn.update(dt, screen_mouse) {
                match i {
                    0 => {
                        self.classic_open = true;
                        audio.play_sound("menu_select");
                    }
                    1 => {
                        if self.tutorial_chip_clicked(door, &view, &mouse) {
                            self.tutorial_selected = true;
                            audio.play_sound("menu_select");
                        } else if self.surfers_unlocked {
                            self.surfer_selected = true;
                            audio.play_sound("menu_select");
                        } else {
                            self.defense_note_timer = 2.0;
                        }
                    }
                    _ => {
                        self.defense_selected = true;
                        audio.play_sound("menu_select");
                    }
                }
            }
            let _ = mouse;
        }
        self.back_button.rect = view.rect(Rect::new(56.0, view.h - 84.0, 180.0, 52.0));
        if self.back_button.update(dt, screen_mouse) {
            self.category = ModeCategory::Root;
            audio.play_sound("menu_navigate");
        }
    }

    pub fn sync_unlocks(&mut self, unlocked: &[crate::save::GameModeSave]) {
        self.surfers_unlocked = unlocked.contains(&crate::save::GameModeSave::Surfers);
        for btn in &mut self.mode_buttons {
            btn.unlocked = unlocked.iter().any(|m| {
                matches!(
                    (btn.mode, m),
                    (GameMode::Story, crate::save::GameModeSave::Story)
                        | (GameMode::Endless, crate::save::GameModeSave::Endless)
                        | (GameMode::Sandbox, crate::save::GameModeSave::Sandbox)
                        | (
                            GameMode::InstallationChallenge,
                            crate::save::GameModeSave::InstallationChallenge
                        )
                        | (
                            GameMode::ThrowingRange,
                            crate::save::GameModeSave::ThrowingRange
                        )
                        | (GameMode::Surfers, crate::save::GameModeSave::Surfers)
                        | (
                            GameMode::RepairDells,
                            crate::save::GameModeSave::RepairDells
                        )
                        | (
                            GameMode::DellDefense,
                            crate::save::GameModeSave::DellDefense
                        )
                )
            });
        }
    }

    pub fn get_selected_mode(&mut self) -> Option<GameMode> {
        self.selected_mode.take()
    }

    pub fn should_return(&self) -> bool {
        self.return_to_menu
    }

    pub fn update_sandbox(
        &mut self,
        dt: f32,
        throwing: &mut ThrowingGameplay,
        audio: &mut AudioManager,
        settings: &Settings,
        touch: &crate::input::TouchUi,
    ) {
        let mouse = Vec2::from(mouse_position());
        // toolbar is plain screen space, parked under the bolts plate
        let items = Self::sandbox_items();
        let mut bw = 0.0_f32;
        for (i, (_, _)) in items.iter().enumerate() {
            let _ = i;
            bw += 152.0;
        }
        let bx = 24.0;
        let by = screen_height() - 88.0;
        let toolbar = Rect::new(bx, by, bw, 64.0);
        let tool_hover = toolbar.contains(mouse);

        // toolbar clicks must not charge a throw in the thrower
        throwing.input_blocked = tool_hover;

        throwing.update(dt, &mut Progression::new(), audio, settings, touch);

        // toolbar input
        if is_mouse_button_pressed(MouseButton::Left) && tool_hover {
            for (i, r) in Self::sandbox_toolbar_rects(bx, by).iter().enumerate() {
                if r.contains(mouse) {
                    if i == items.len() {
                        self.sandbox_objects.clear();
                    } else if i == items.len() + 1 {
                        self.sandbox_paused = !self.sandbox_paused;
                    } else {
                        self.sandbox_selected = items[i].0;
                    }
                    audio.play_sound("menu_select");
                }
            }
        }

        // click = spawn, anywhere that is not the toolbar
        if is_mouse_button_pressed(MouseButton::Left) && !tool_hover && mouse.y < by - 8.0 {
            self.sandbox_spawn_at(mouse, audio);
        }

        if is_key_pressed(KeyCode::C) {
            self.sandbox_objects.clear();
            audio.play_sound("menu_navigate");
        }
        if is_key_pressed(KeyCode::Space) {
            self.sandbox_paused = !self.sandbox_paused;
        }
        if is_key_pressed(KeyCode::Key1) {
            self.sandbox_selected = SandboxObjectType::Dell;
        }
        if is_key_pressed(KeyCode::Key2) {
            self.sandbox_selected = SandboxObjectType::Cube;
        }
        if is_key_pressed(KeyCode::Key3) {
            self.sandbox_selected = SandboxObjectType::Sphere;
        }
        if is_key_pressed(KeyCode::Key4) {
            self.sandbox_selected = SandboxObjectType::Platform;
        }
        if is_key_pressed(KeyCode::Key5) {
            self.sandbox_selected = SandboxObjectType::Explosive;
        }

        // physics: gravity, air drag, ground and platform collision
        if !self.sandbox_paused {
            let ground = SANDBOX_GROUND_Y;
            let platforms: Vec<Rect> = self
                .sandbox_objects
                .iter()
                .filter(|o| o.object_type == SandboxObjectType::Platform)
                .map(|o| o.rect())
                .collect();
            for obj in &mut self.sandbox_objects {
                if obj.object_type == SandboxObjectType::Platform {
                    continue;
                }
                obj.velocity.y += 980.0 * dt;
                obj.velocity *= 1.0 - (0.4 * dt);
                obj.position += obj.velocity * dt;
                obj.rotation += obj.angular_velocity * dt;

                // ground
                if obj.position.y + obj.size.y / 2.0 > ground {
                    obj.position.y = ground - obj.size.y / 2.0;
                    obj.velocity.y *= -0.45;
                    obj.velocity.x *= 0.92;
                    obj.angular_velocity *= 0.6;
                    if obj.velocity.y.abs() < 40.0 {
                        obj.velocity.y = 0.0;
                        obj.angular_velocity *= 0.5;
                    }
                }
                // platforms from above only, so stacking works
                for p in &platforms {
                    let r = obj.rect();
                    if r.overlaps(p) && obj.velocity.y > 0.0 {
                        obj.position.y = p.y - obj.size.y / 2.0;
                        obj.velocity.y *= -0.45;
                        obj.velocity.x *= 0.92;
                    }
                }
                // explosives pop after a short fuse once they stop
                if obj.object_type == SandboxObjectType::Explosive {
                    obj.lifetime -= dt;
                    if obj.lifetime <= 0.0
                        || (obj.velocity.length() < 20.0
                            && obj.position.y + obj.size.y / 2.0 >= ground - 1.0)
                    {
                        obj.exploded = true;
                    }
                }
            }
            // exploded bombs shove nearby objects
            let mut explosions: Vec<Vec2> = Vec::new();
            for obj in &self.sandbox_objects {
                if obj.exploded {
                    explosions.push(obj.position);
                }
            }
            for pos in explosions {
                for other in &mut self.sandbox_objects {
                    if other.exploded || other.object_type == SandboxObjectType::Platform {
                        continue;
                    }
                    let d = other.position - pos;
                    let len = d.length();
                    if len < 180.0 && len > 0.01 {
                        other.velocity += d / len * (600.0 * (1.0 - len / 180.0));
                        other.angular_velocity += rand::gen_range(-6.0, 6.0);
                    }
                }
            }
            self.sandbox_objects.retain(|o| !o.exploded);
        }

        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
        }
    }

    fn sandbox_items() -> Vec<(SandboxObjectType, &'static str)> {
        vec![
            (SandboxObjectType::Dell, "Dell [1]"),
            (SandboxObjectType::Cube, "Cube [2]"),
            (SandboxObjectType::Sphere, "Ball [3]"),
            (SandboxObjectType::Platform, "Platform [4]"),
            (SandboxObjectType::Explosive, "Bomb [5]"),
        ]
    }

    fn sandbox_toolbar_rects(bx: f32, by: f32) -> Vec<Rect> {
        let mut v = Vec::new();
        let mut x = bx;
        for _ in 0..Self::sandbox_items().len() + 2 {
            v.push(Rect::new(x, by, 144.0, 64.0));
            x += 152.0;
        }
        v
    }

    fn sandbox_spawn_at(&mut self, pos: Vec2, _audio: &mut AudioManager) {
        if self.sandbox_objects.len() >= 120 {
            return;
        }
        let color = Color::new(
            rand::gen_range(0.45, 1.0),
            rand::gen_range(0.45, 1.0),
            rand::gen_range(0.45, 1.0),
            1.0,
        );
        let (size, angular) = match self.sandbox_selected {
            SandboxObjectType::Dell => (vec2(92.0, 64.0), 0.0),
            SandboxObjectType::Cube => (vec2(56.0, 56.0), rand::gen_range(-2.0, 2.0)),
            SandboxObjectType::Sphere => (vec2(48.0, 48.0), 0.0),
            SandboxObjectType::Platform => (vec2(220.0, 24.0), 0.0),
            SandboxObjectType::Explosive => (vec2(40.0, 40.0), rand::gen_range(-1.0, 1.0)),
        };
        self.sandbox_objects.push(SandboxObject {
            position: pos,
            velocity: Vec2::ZERO,
            size,
            rotation: 0.0,
            angular_velocity: angular,
            color,
            object_type: self.sandbox_selected,
            lifetime: 5.0,
            exploded: false,
        });
    }

    pub fn should_return_from_sandbox(&self) -> bool {
        self.return_to_menu
    }

    pub fn update_throwing_range(
        &mut self,
        dt: f32,
        throwing: &mut ThrowingGameplay,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
        touch: &crate::input::TouchUi,
    ) {
        throwing.update(dt, progression, audio, settings, touch);

        if let Some(proj) = &throwing.projectile {
            let proj_rect = proj.bounds();
            for target in &mut self.throwing_range_targets {
                if target.active {
                    let target_rect = Rect::new(
                        target.position.x - target.size.x / 2.0,
                        target.position.y - target.size.y / 2.0,
                        target.size.x,
                        target.size.y,
                    );
                    if proj_rect.overlaps(&target_rect) && proj.bouncing {
                        target.health -= 50.0;
                        if target.health <= 0.0 {
                            target.active = false;
                            self.throwing_range_score += target.points;
                            audio.play_sound("destroy");
                        } else {
                            audio.play_sound("impact");
                        }
                    }
                }
            }
        }

        // count on release. holding the button is not ninety throws.
        let charging = throwing.phase == crate::game::throwing::ThrowPhase::Charging;
        if self.range_was_charging && !charging {
            self.throwing_range_shots += 1;
        }
        self.range_was_charging = charging;

        if is_key_pressed(KeyCode::R) {
            self.reset_range();
        }

        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
        }
    }

    fn reset_range(&mut self) {
        self.throwing_range_targets = Self::create_range_targets();
        self.throwing_range_score = 0;
        self.throwing_range_shots = 0;
        self.range_was_charging = false;
    }

    pub fn should_return_from_range(&self) -> bool {
        self.return_to_menu
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager, settings: &Settings) {
        use crate::ui::{plate, INK, PAPER, SILVER};

        // car-park backdrop, cover-fit
        if let Some(tex) = assets.art("bg_throw_carpark") {
            let scale = (screen_width() / tex.width()).max(screen_height() / tex.height());
            let dest = vec2(tex.width() * scale, tex.height() * scale);
            draw_texture_ex(
                tex,
                (screen_width() - dest.x) / 2.0,
                (screen_height() - dest.y) / 2.0,
                Color::new(1.0, 1.0, 1.0, 1.0),
                DrawTextureParams {
                    dest_size: Some(dest),
                    ..Default::default()
                },
            );
        } else {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                ui.theme.background,
            );
        }
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.35),
        );

        let view = crate::ui::View::new(
            settings.ui_scale() * if settings.larger_text() { 1.2 } else { 1.0 },
        );
        let s = view.s;
        let mouse = view.mouse();

        let title = if self.classic_open {
            "CLASSIC THROWER"
        } else if self.category == ModeCategory::Haliade {
            "HALIADE"
        } else {
            "PLAY"
        };
        draw_text_ex(
            title,
            56.0 * s,
            72.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (56.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );

        if self.category == ModeCategory::Root {
            for (i, vr) in Self::category_rects(&view).iter().enumerate() {
                let rect = view.rect(*vr);
                let hovered = vr.contains(mouse);
                let is_haliade = i == 1;
                let fill = if hovered {
                    SILVER
                } else if is_haliade {
                    crate::ui::rgb(0x0A1F12)
                } else {
                    INK
                };
                plate(rect, 16.0 * s, fill, 3.0 * s);
                let text_col = if hovered { INK } else { PAPER };
                let sub_col = if hovered {
                    INK
                } else if is_haliade {
                    ui.theme.success
                } else {
                    ui.theme.primary
                };
                let title = if is_haliade { "HALIADE" } else { "STANDARD" };
                let sub = if is_haliade {
                    ""
                } else {
                    "Throwing and surfing. The classics."
                };
                draw_text_ex(
                    title,
                    rect.x + 28.0 * s,
                    rect.y + 58.0 * s,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: (44.0 * s) as u16,
                        color: text_col,
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    sub,
                    rect.x + 28.0 * s,
                    rect.y + 92.0 * s,
                    TextParams {
                        font: ui.font("mono"),
                        font_size: (16.0 * s) as u16,
                        color: sub_col,
                        ..Default::default()
                    },
                );
                let items: [(&str, &str); 2] = if is_haliade {
                    [
                        ("Repair Dells", "Endless repairs. Some get thrown."),
                        ("Install Haliade", "The story, from BIOS to desktop."),
                    ]
                } else {
                    [
                        ("Classic Thrower", "Story, Endless, Range, Sandbox"),
                        ("Deller Surfers", "Outrun the Thrower."),
                    ]
                };
                for (j, (label, desc)) in items.iter().enumerate() {
                    let row = Rect::new(
                        rect.x + 20.0 * s,
                        rect.y + (130.0 + j as f32 * 104.0) * s,
                        rect.w - 40.0 * s,
                        92.0 * s,
                    );
                    plate(
                        row,
                        10.0 * s,
                        if hovered {
                            PAPER
                        } else {
                            crate::ui::rgb(0x241D45)
                        },
                        2.0 * s,
                    );
                    let rc = if hovered { INK } else { PAPER };
                    draw_text_ex(
                        label,
                        row.x + 18.0 * s,
                        row.y + 32.0 * s,
                        TextParams {
                            font: ui.font("condensed-bold"),
                            font_size: (26.0 * s) as u16,
                            color: rc,
                            ..Default::default()
                        },
                    );
                    draw_text_ex(
                        desc,
                        row.x + 18.0 * s,
                        row.y + 62.0 * s,
                        TextParams {
                            font: ui.font("regular"),
                            font_size: (16.0 * s) as u16,
                            color: if hovered {
                                INK
                            } else {
                                ui.theme.text_secondary
                            },
                            ..Default::default()
                        },
                    );
                }
            }
            self.back_button
                .draw(&ui.theme, ui.font("condensed-bold"), 20.0 * s);
        } else if self.category == ModeCategory::Haliade {
            for (kind, row, desc) in Self::haliade_rows(&view) {
                let rect = view.rect(row);
                let locked = kind == 2;
                let hovered = !locked && row.contains(mouse);
                let fill = if locked {
                    crate::ui::rgb(0x241D45)
                } else if hovered {
                    SILVER
                } else {
                    INK
                };
                plate(rect, 12.0 * s, fill, 3.0 * s);
                let text_col = if hovered { INK } else { PAPER };
                let (label, icon_name) = match kind {
                    0 => ("REPAIR DELLS", "icon_workshop"),
                    1 => {
                        if self.installed {
                            ("MANAGE HALIADE", "icon_story")
                        } else {
                            ("INSTALL HALIADE", "icon_story")
                        }
                    }
                    _ => ("NEXT SHIFT", "icon_lock"),
                };
                let desc = if kind == 1 && self.installed {
                    "Boot the installed system again."
                } else {
                    desc
                };
                if let Some(tex) = assets.art(icon_name) {
                    let d = vec2(36.0 * s, 36.0 * s);
                    draw_texture_ex(
                        tex,
                        rect.x + 18.0 * s,
                        rect.center().y - d.y / 2.0,
                        if locked {
                            ui.theme.text_disabled
                        } else {
                            ui.theme.success
                        },
                        DrawTextureParams {
                            dest_size: Some(d),
                            ..Default::default()
                        },
                    );
                }
                draw_text_ex(
                    label,
                    rect.x + 68.0 * s,
                    rect.y + 30.0 * s,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: (26.0 * s) as u16,
                        color: text_col,
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    desc,
                    rect.x + 68.0 * s,
                    rect.bottom() - 10.0 * s,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: (16.0 * s) as u16,
                        color: if hovered {
                            INK
                        } else {
                            ui.theme.text_secondary
                        },
                        ..Default::default()
                    },
                );
                if locked {
                    draw_text_ex(
                        "COMING LATER",
                        rect.right() - 190.0 * s,
                        rect.center().y + 6.0 * s,
                        TextParams {
                            font: ui.font("condensed-bold"),
                            font_size: (18.0 * s) as u16,
                            color: ui.theme.text_disabled,
                            ..Default::default()
                        },
                    );
                }
            }
            self.back_button
                .draw(&ui.theme, ui.font("condensed-bold"), 20.0 * s);
        } else if self.classic_open {
            for (mode, row, desc) in Self::variant_rows(&view) {
                let Some(btn) = self.mode_buttons.iter().find(|b| b.mode == mode) else {
                    continue;
                };
                let rect = view.rect(row);
                let hovered = btn.unlocked && row.contains(mouse);
                let fill = if !btn.unlocked {
                    crate::ui::rgb(0x241D45)
                } else if hovered {
                    SILVER
                } else {
                    INK
                };
                plate(rect, 12.0 * s, fill, 3.0 * s);
                let text_col = if hovered && btn.unlocked { INK } else { PAPER };
                let sub_col = if hovered && btn.unlocked {
                    INK
                } else {
                    ui.theme.text_secondary
                };
                let icon_name = match mode {
                    GameMode::Story => "icon_story",
                    GameMode::Endless => "icon_play",
                    GameMode::ThrowingRange => "icon_records",
                    GameMode::Sandbox => "icon_workshop",
                    _ => "icon_play",
                };
                if let Some(tex) = assets.art(icon_name) {
                    let d = vec2(36.0 * s, 36.0 * s);
                    draw_texture_ex(
                        tex,
                        rect.x + 18.0 * s,
                        rect.center().y - d.y / 2.0,
                        if btn.unlocked {
                            ui.theme.primary
                        } else {
                            ui.theme.text_disabled
                        },
                        DrawTextureParams {
                            dest_size: Some(d),
                            ..Default::default()
                        },
                    );
                }
                draw_text_ex(
                    btn.label,
                    rect.x + 68.0 * s,
                    rect.y + 30.0 * s,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: (26.0 * s) as u16,
                        color: text_col,
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    desc,
                    rect.x + 68.0 * s,
                    rect.bottom() - 10.0 * s,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: (16.0 * s) as u16,
                        color: sub_col,
                        ..Default::default()
                    },
                );
                if !btn.unlocked {
                    if let Some(tex) = assets.art("icon_lock") {
                        let d = vec2(28.0 * s, 28.0 * s);
                        draw_texture_ex(
                            tex,
                            rect.right() - 44.0 * s,
                            rect.center().y - d.y / 2.0,
                            ui.theme.text_disabled,
                            DrawTextureParams {
                                dest_size: Some(d),
                                ..Default::default()
                            },
                        );
                    }
                    draw_text_ex(
                        "LOCKED",
                        rect.right() - 130.0 * s,
                        rect.center().y + 6.0 * s,
                        TextParams {
                            font: ui.font("condensed-bold"),
                            font_size: (18.0 * s) as u16,
                            color: ui.theme.text_disabled,
                            ..Default::default()
                        },
                    );
                }
            }
            self.back_button
                .draw(&ui.theme, ui.font("condensed-bold"), 20.0 * s);
        } else {
            let doors = Self::door_rects(&view);
            let door_defs: [(&str, &str, &str, &str); 3] = [
                (
                    "dell_tower_panic",
                    "Classic Thrower",
                    "Car park",
                    "Story, Endless, Range, Sandbox",
                ),
                (
                    "dell_laptop_calm",
                    "Deller Surfers",
                    "Corridors",
                    "Outrun the Thrower. Get caught, get thrown.",
                ),
                (
                    "tower_fan",
                    "Dell Defense",
                    "Server closet",
                    "Hold the USB. Wave after wave.",
                ),
            ];
            for (i, door) in doors.iter().enumerate() {
                let (art_name, label, place, desc) = door_defs[i];
                let rect = view.rect(*door);
                let hovered = door.contains(mouse) && !(i == 1 && !self.surfers_unlocked);
                let fill = if hovered { SILVER } else { INK };
                plate(rect, 16.0 * s, fill, 4.0 * s);
                let text_col = if hovered { INK } else { PAPER };
                let art_rect = Rect::new(
                    rect.x + 16.0 * s,
                    rect.y + 16.0 * s,
                    rect.w - 32.0 * s,
                    170.0 * s,
                );
                plate(art_rect, 10.0 * s, crate::ui::rgb(0x2A2150), 0.0);
                if let Some(tex) = assets.art(art_name) {
                    let sc = ((art_rect.w - 24.0 * s) / tex.width())
                        .min((art_rect.h - 16.0 * s) / tex.height());
                    let d = vec2(tex.width() * sc, tex.height() * sc);
                    draw_texture_ex(
                        tex,
                        art_rect.center().x - d.x / 2.0,
                        art_rect.center().y - d.y / 2.0,
                        Color::new(1.0, 1.0, 1.0, 1.0),
                        DrawTextureParams {
                            dest_size: Some(d),
                            ..Default::default()
                        },
                    );
                }
                draw_text_ex(
                    label,
                    rect.x + 24.0 * s,
                    rect.y + 230.0 * s,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: (36.0 * s) as u16,
                        color: text_col,
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    place,
                    rect.x + 24.0 * s,
                    rect.y + 258.0 * s,
                    TextParams {
                        font: ui.font("condensed"),
                        font_size: (18.0 * s) as u16,
                        color: if hovered { INK } else { ui.theme.primary },
                        ..Default::default()
                    },
                );
                draw_text_ex(
                    desc,
                    rect.x + 24.0 * s,
                    rect.y + 292.0 * s,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: (16.0 * s) as u16,
                        color: if hovered {
                            INK
                        } else {
                            ui.theme.text_secondary
                        },
                        ..Default::default()
                    },
                );
                if i == 1 && self.surfers_unlocked {
                    let chip_v = Self::tutorial_chip_rect(door);
                    let chip = view.rect(chip_v);
                    let chip_hover = chip_v.contains(mouse);
                    plate(chip, 8.0 * s, if chip_hover { PAPER } else { INK }, 3.0 * s);
                    let label = "TUTORIAL";
                    let ld = measure_text(label, ui.font("condensed-bold"), (16.0 * s) as u16, 1.0);
                    draw_text_ex(
                        label,
                        chip.center().x - ld.width / 2.0,
                        chip.center().y + 6.0 * s,
                        TextParams {
                            font: ui.font("condensed-bold"),
                            font_size: (16.0 * s) as u16,
                            color: if chip_hover { INK } else { PAPER },
                            ..Default::default()
                        },
                    );
                }
                if i == 1 && !self.surfers_unlocked {
                    draw_text_ex(
                        "LOCKED",
                        rect.x + 24.0 * s,
                        rect.y + 342.0 * s,
                        TextParams {
                            font: ui.font("condensed-bold"),
                            font_size: (18.0 * s) as u16,
                            color: ui.theme.text_disabled,
                            ..Default::default()
                        },
                    );
                }
            }
            self.back_button
                .draw(&ui.theme, ui.font("condensed-bold"), 20.0 * s);
        }
    }

    pub fn draw_sandbox(&self, assets: &AssetManager, ui: &UiManager, throwing: &ThrowingGameplay) {
        // world first, toolbar and labels on top of it
        throwing.draw(assets, ui, &Progression::new());

        for obj in &self.sandbox_objects {
            match obj.object_type {
                SandboxObjectType::Dell => {
                    assets.draw_dell("main", obj.position, obj.rotation, 1.0, obj.color);
                }
                SandboxObjectType::Cube => {
                    let r = obj.rect();
                    draw_rectangle(r.x, r.y, r.w, r.h, obj.color);
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, ui.theme.border);
                }
                SandboxObjectType::Sphere => {
                    draw_circle(obj.position.x, obj.position.y, obj.size.x / 2.0, obj.color);
                    draw_circle_lines(
                        obj.position.x,
                        obj.position.y,
                        obj.size.x / 2.0,
                        2.0,
                        ui.theme.border,
                    );
                }
                SandboxObjectType::Platform => {
                    let r = obj.rect();
                    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.30, 0.28, 0.38, 1.0));
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, ui.theme.border);
                }
                SandboxObjectType::Explosive => {
                    let r = obj.rect();
                    let blink = (obj.lifetime * 6.0).sin() > 0.0;
                    draw_rectangle(
                        r.x,
                        r.y,
                        r.w,
                        r.h,
                        if blink {
                            Color::new(1.0, 0.35, 0.25, 1.0)
                        } else {
                            Color::new(0.55, 0.12, 0.10, 1.0)
                        },
                    );
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, ui.theme.border);
                }
            }
        }

        // toolbar
        let items = Self::sandbox_items();
        let bx = 24.0;
        let by = screen_height() - 88.0;
        use crate::ui::{plate, INK, PAPER, SILVER};
        for (i, r) in Self::sandbox_toolbar_rects(bx, by).iter().enumerate() {
            let (label, extra) = if i < items.len() {
                let selected = self.sandbox_selected == items[i].0;
                (items[i].1, selected)
            } else if i == items.len() {
                ("Clear [C]", false)
            } else {
                (
                    if self.sandbox_paused {
                        "Resume [Space]"
                    } else {
                        "Pause [Space]"
                    },
                    false,
                )
            };
            let hov = r.contains(Vec2::from(mouse_position()));
            let fill = if extra {
                SILVER
            } else if hov {
                PAPER
            } else {
                INK
            };
            plate(*r, 10.0, fill, 3.0);
            let tc = if extra || hov { INK } else { PAPER };
            let d = measure_text(label, ui.font("condensed-bold"), 20, 1.0);
            draw_text_ex(
                label,
                r.center().x - d.width / 2.0,
                r.center().y + 7.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 20,
                    color: tc,
                    ..Default::default()
                },
            );
        }

        let title = "SANDBOX";
        draw_text_ex(
            title,
            screen_width() / 2.0 - 70.0,
            88.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 26,
                color: PAPER,
                ..Default::default()
            },
        );
        let hint = "Click to spawn  ·  Space pause  ·  C clear  ·  Esc leave";
        let hd = measure_text(hint, ui.font("regular"), 16, 1.0);
        draw_text_ex(
            hint,
            screen_width() / 2.0 - hd.width / 2.0,
            112.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 16,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
    }

    pub fn draw_throwing_range(
        &self,
        assets: &AssetManager,
        ui: &UiManager,
        throwing: &ThrowingGameplay,
        progression: &Progression,
    ) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        for target in &self.throwing_range_targets {
            if target.active {
                let health_pct = target.health / target.max_health;
                let color = if health_pct > 0.5 {
                    ui.theme.success
                } else if health_pct > 0.25 {
                    ui.theme.warning
                } else {
                    ui.theme.error
                };

                draw_rectangle_rounded(
                    Rect::new(
                        target.position.x - target.size.x / 2.0,
                        target.position.y - target.size.y / 2.0,
                        target.size.x,
                        target.size.y,
                    ),
                    0.2,
                    12,
                    color,
                );
                draw_rectangle_rounded_lines(
                    Rect::new(
                        target.position.x - target.size.x / 2.0,
                        target.position.y - target.size.y / 2.0,
                        target.size.x,
                        target.size.y,
                    ),
                    0.2,
                    12,
                    2.0,
                    ui.theme.border,
                );

                let points_text = format!("+{}", target.points);
                let pts_dims = measure_text(&points_text, ui.font("bold"), 16, 1.0);
                draw_text_ex(
                    &points_text,
                    target.position.x - pts_dims.width / 2.0,
                    target.position.y + 5.0,
                    TextParams {
                        font: ui.font("bold"),
                        font_size: 16,
                        color: Color::new(1.0, 1.0, 1.0, 1.0),
                        ..Default::default()
                    },
                );
            } else {
                draw_text_ex(
                    "✓",
                    target.position.x - 10.0,
                    target.position.y + 10.0,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 24,
                        color: ui.theme.success,
                        ..Default::default()
                    },
                );
            }
        }

        throwing.draw(assets, ui, progression);

        // range info lives in its own strip at the top center, clear of the
        // distance HUD (left), bolts + pause plates (right) and bottom text
        let cx = screen_width() / 2.0;
        let strip = Rect::new(cx - 190.0, 14.0, 380.0, 86.0);
        crate::ui::plate(strip, 10.0, crate::ui::INK, 2.0);
        let title = "THROWING RANGE";
        let title_dims = measure_text(title, ui.font("condensed-bold"), 24, 1.0);
        draw_text_ex(
            title,
            cx - title_dims.width / 2.0,
            44.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 24,
                color: ui.theme.primary,
                ..Default::default()
            },
        );
        let score_text = format!(
            "SCORE {}  ·  SHOTS {}",
            self.throwing_range_score, self.throwing_range_shots
        );
        let score_dims = measure_text(&score_text, ui.font("bold"), 18, 1.0);
        draw_text_ex(
            &score_text,
            cx - score_dims.width / 2.0,
            76.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 18,
                color: crate::ui::PAPER,
                ..Default::default()
            },
        );

        let hint = "R reset · ESC pause";
        let hint_dims = measure_text(hint, ui.font("regular"), 13, 1.0);
        draw_text_ex(
            hint,
            cx - hint_dims.width / 2.0,
            screen_height() - 12.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 13,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
    }
}
