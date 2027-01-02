use macroquad::prelude::*;

use crate::assets::AssetManager;
use crate::settings::Settings;
use crate::ui::{plate, UiManager, View, INK, PANEL, PAPER, SILVER, SODIUM};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Play,
    Continue,
    Story,
    Workshop,
    Records,
    Settings,
    Credits,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SplashPhase {
    Land,
    Title,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuLink {
    Credits,
    Quit,
}

pub struct MainMenu {
    splash_timer: f32,
    splash_phase: SplashPhase,
    menu_entered: bool,
    entry_time: f32,
    entry_played: bool,
    focus: usize,
    pressed_row: Option<usize>,
    pressed_link: Option<MenuLink>,
    triggered: Option<MenuAction>,
    pending_action: Option<MenuAction>,
    play_throw_timer: f32,
    confirm_quit: bool,
    time: f32,
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

impl MainMenu {
    pub fn new() -> Self {
        Self {
            splash_timer: 0.0,
            splash_phase: SplashPhase::Land,
            menu_entered: false,
            entry_time: 0.0,
            entry_played: false,
            focus: 0,
            pressed_row: None,
            pressed_link: None,
            triggered: None,
            pending_action: None,
            play_throw_timer: 0.0,
            confirm_quit: false,
            time: 0.0,
        }
    }

    pub fn on_entered(&mut self) {
        self.menu_entered = true;
        self.entry_time = 0.0;
        self.confirm_quit = false;
        self.play_throw_timer = 0.0;
        self.pending_action = None;
    }

    fn view(settings: &Settings) -> View {
        let scale = settings.ui_scale() * if settings.larger_text() { 1.2 } else { 1.0 };
        View::new(scale)
    }

    // (rows, compact) in virtual 1280x720 units
    fn row_rects(view: &View) -> ([Rect; 4], bool) {
        let compact = view.h < 660.0;
        if compact {
            let rows = [
                Rect::new(56.0, 172.0, 400.0, 64.0),
                Rect::new(56.0, 252.0, 360.0, 48.0),
                Rect::new(56.0, 304.0, 360.0, 48.0),
                Rect::new(56.0, 356.0, 360.0, 48.0),
            ];
            (rows, compact)
        } else {
            let rows = [
                Rect::new(72.0, 300.0, 400.0, 84.0),
                Rect::new(56.0, 396.0, 360.0, 56.0),
                Rect::new(56.0, 460.0, 360.0, 56.0),
                Rect::new(56.0, 524.0, 360.0, 56.0),
            ];
            (rows, compact)
        }
    }

    fn link_rects(view: &View) -> (Rect, Rect) {
        let y = view.h - 76.0;
        (
            Rect::new(56.0, y, 80.0, 40.0),
            Rect::new(150.0, y, 70.0, 40.0),
        )
    }

    fn row_action(&self, idx: usize, show_continue: bool) -> MenuAction {
        match idx {
            0 => {
                if show_continue {
                    MenuAction::Continue
                } else {
                    MenuAction::Play
                }
            }
            1 => MenuAction::Workshop,
            2 => MenuAction::Records,
            _ => MenuAction::Settings,
        }
    }

    fn activate(&mut self, action: MenuAction, reduced_motion: bool) {
        if matches!(action, MenuAction::Play | MenuAction::Continue) && !reduced_motion {
            self.pending_action = Some(action);
            self.play_throw_timer = 0.0001;
        } else {
            self.triggered = Some(action);
        }
    }

    pub fn update(&mut self, dt: f32, show_continue: &mut bool, settings: &Settings) {
        self.time += dt;
        if self.menu_entered {
            self.entry_time += dt;
            if self.entry_time > 1.2 {
                self.entry_played = true;
            }
        }

        // play throw-at-camera sequence runs to completion first
        if self.play_throw_timer > 0.0 {
            self.play_throw_timer += dt;
            if self.play_throw_timer >= 0.3 {
                self.play_throw_timer = 0.0;
                if let Some(a) = self.pending_action.take() {
                    self.triggered = Some(a);
                }
            }
            return;
        }

        let view = Self::view(settings);
        let (rows, _) = Self::row_rects(&view);
        let (credits_rect, quit_rect) = Self::link_rects(&view);
        let mouse = view.mouse();
        let reduced = settings.reduced_motion();

        if self.confirm_quit {
            let yes = Rect::new(view.w / 2.0 - 170.0, view.h / 2.0 + 30.0, 160.0, 52.0);
            let no = Rect::new(view.w / 2.0 + 20.0, view.h / 2.0 + 30.0, 160.0, 52.0);
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                self.triggered = Some(MenuAction::Quit);
                self.confirm_quit = false;
                return;
            }
            if settings.controls.menu_key.pressed() {
                self.confirm_quit = false;
                return;
            }
            if mouse_pos_in(mouse, yes) && is_mouse_button_released(MouseButton::Left) {
                self.triggered = Some(MenuAction::Quit);
                self.confirm_quit = false;
            } else if mouse_pos_in(mouse, no) && is_mouse_button_released(MouseButton::Left) {
                self.confirm_quit = false;
            }
            return;
        }

        // keyboard focus (shared with mouse hover)
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.focus = (self.focus + 1) % 4;
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.focus = (self.focus + 3) % 4;
        }
        if settings.controls.menu_key.pressed() {
            self.confirm_quit = true;
            return;
        }
        if is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::KpEnter)
            || is_key_pressed(KeyCode::Space)
        {
            let action = self.row_action(self.focus, *show_continue);
            self.activate(action, reduced);
            return;
        }

        // mouse hover sets focus; activate only if press began on the same row
        for (i, row) in rows.iter().enumerate() {
            if mouse_pos_in(mouse, *row) {
                self.focus = i;
                break;
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            self.pressed_row = rows.iter().position(|r| mouse_pos_in(mouse, *r));
            self.pressed_link = if mouse_pos_in(mouse, credits_rect) {
                Some(MenuLink::Credits)
            } else if mouse_pos_in(mouse, quit_rect) {
                Some(MenuLink::Quit)
            } else {
                None
            };
        }
        if is_mouse_button_released(MouseButton::Left) {
            if let Some(i) = self.pressed_row {
                if mouse_pos_in(mouse, rows[i]) {
                    let action = self.row_action(i, *show_continue);
                    self.activate(action, reduced);
                }
            } else if let Some(link) = self.pressed_link {
                match link {
                    MenuLink::Credits if mouse_pos_in(mouse, credits_rect) => {
                        self.triggered = Some(MenuAction::Credits);
                    }
                    MenuLink::Quit if mouse_pos_in(mouse, quit_rect) => {
                        self.confirm_quit = true;
                    }
                    _ => {}
                }
            }
            self.pressed_row = None;
            self.pressed_link = None;
        }
    }

    pub fn update_splash(&mut self, dt: f32) {
        self.splash_timer += dt;
        // any input skips, after a beat so the launch click cannot skip it for you
        if self.splash_timer > 0.15
            && (!get_keys_pressed().is_empty() || is_mouse_button_pressed(MouseButton::Left))
        {
            self.splash_phase = SplashPhase::Done;
            return;
        }
        match self.splash_phase {
            SplashPhase::Land => {
                if self.splash_timer > 0.45 {
                    self.splash_phase = SplashPhase::Title;
                    self.splash_timer = 0.0;
                }
            }
            SplashPhase::Title => {
                if self.splash_timer > 0.75 {
                    self.splash_phase = SplashPhase::Done;
                }
            }
            SplashPhase::Done => {}
        }
    }

    pub fn splash_done(&self) -> bool {
        self.splash_phase == SplashPhase::Done
    }

    pub fn get_action(&mut self) -> Option<MenuAction> {
        self.triggered.take()
    }

    fn draw_cover(assets: &AssetManager, name: &str) {
        if let Some(tex) = assets.art(name) {
            let scale = (screen_width() / tex.width()).max(screen_height() / tex.height());
            let dest = vec2(tex.width() * scale, tex.height() * scale);
            let x = (screen_width() - dest.x) / 2.0;
            let y = (screen_height() - dest.y) / 2.0;
            draw_texture_ex(
                tex,
                x,
                y,
                Color::new(1.0, 1.0, 1.0, 1.0),
                DrawTextureParams {
                    dest_size: Some(dest),
                    ..Default::default()
                },
            );
        }
    }

    pub fn draw(
        &self,
        assets: &AssetManager,
        ui: &UiManager,
        show_continue: bool,
        bolts: u64,
        settings: &Settings,
    ) {
        Self::draw_cover(assets, "bg_menu");

        let view = Self::view(settings);
        let s = view.s;
        let reduced = settings.reduced_motion();

        // ink scrim, left third
        let scrim = Color::new(INK.r, INK.g, INK.b, 0.55);
        let pts = [
            view.p(0.0, 0.0),
            view.p(500.0, 0.0),
            view.p(580.0, view.h),
            view.p(0.0, view.h),
        ];
        draw_triangle(pts[0], pts[1], pts[2], scrim);
        draw_triangle(pts[0], pts[2], pts[3], scrim);

        let (rows, compact) = Self::row_rects(&view);
        let entry_t = if self.entry_played || reduced {
            1.0
        } else {
            self.entry_time
        };

        // title (shipped lettering, never retyped)
        let title_scale = if compact { 0.6 } else { 1.0 };
        let title_w = 520.0 * title_scale;
        let title_h = 202.0 * title_scale;
        let drop = (1.0 - ease_out(entry_t / 0.35)) * -46.0;
        let title_y = (if compact { 16.0 } else { 32.0 }) + drop;
        assets.draw_art(
            "logo_title",
            view.p(52.0 + title_w / 2.0, title_y + title_h / 2.0),
            vec2(title_w * s, title_h * s),
            0.0,
            Color::new(1.0, 1.0, 1.0, 1.0),
        );

        // THE DELLENING subtitle under the logo (prominent)
        let tag = "THE DELLENING";
        let td = measure_text(tag, ui.font("condensed-bold"), (35.0 * s) as u16, 1.0);
        let tx = 52.0 + title_w / 2.0 - td.width / 2.0;
        let ty = title_y + title_h + 14.0 * s;
        draw_text_ex(
            tag,
            view.p(tx, ty).x,
            view.p(tx, ty).y,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (35.0 * s) as u16,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        // easter egg: the visnux tree stands in the skyline, on the ground line
        if let Some(tex) = assets.art("visnux") {
            let ew = 104.0 * s;
            let eh = ew * (tex.height() as f32 / tex.width() as f32);
            let base = view.p(606.0, 552.0);
            draw_texture_ex(
                tex,
                base.x - ew / 2.0,
                base.y - eh,
                Color::new(1.0, 1.0, 1.0, 0.92),
                DrawTextureParams {
                    dest_size: Some(vec2(ew, eh)),
                    ..Default::default()
                },
            );
        }

        let icons = [
            "icon_play",
            "icon_workshop",
            "icon_records",
            "icon_settings",
        ];
        let labels = [
            if show_continue { "Continue" } else { "Play" },
            "Workshop",
            "Records",
            "Settings",
        ];
        for (i, row) in rows.iter().enumerate() {
            let selected = self.focus == i;
            let slide = if reduced {
                0.0
            } else {
                (1.0 - ease_out((entry_t - 0.12 - i as f32 * 0.04) / 0.3)) * -40.0
            };
            let mut r = *row;
            if selected {
                r.x += 16.0;
            }
            r.x += slide;
            let rect = view.rect(r);
            let fill = if selected { SILVER } else { INK };
            let text_color = if selected { INK } else { PAPER };
            if selected {
                // focus ring: paper outline floating 5px off the silver plate
                crate::ui::plate_colored(
                    Rect::new(
                        rect.x - 5.0 * s,
                        rect.y - 5.0 * s,
                        rect.w + 10.0 * s,
                        rect.h + 10.0 * s,
                    ),
                    14.0 * s,
                    Color::new(0.0, 0.0, 0.0, 0.0),
                    3.0 * s,
                    PAPER,
                );
            }
            plate(rect, 12.0 * s, fill, 3.0 * s);

            let icon_size = if selected { 44.0 } else { 36.0 };
            let icon_center = vec2(rect.x + 46.0 * s, rect.center().y);
            let icon_tint = if selected { INK } else { ui.theme.primary };
            if let Some(tex) = assets.art(icons[i]) {
                let d = vec2(icon_size * s, icon_size * s);
                draw_texture_ex(
                    tex,
                    icon_center.x - d.x / 2.0,
                    icon_center.y - d.y / 2.0,
                    icon_tint,
                    DrawTextureParams {
                        dest_size: Some(d),
                        ..Default::default()
                    },
                );
            }

            let font_size = (30.0 * s) as u16;
            draw_text_ex(
                labels[i],
                rect.x + 76.0 * s,
                rect.center().y + 8.0 * s + if i == 0 && !compact { -8.0 * s } else { 0.0 },
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size,
                    color: text_color,
                    ..Default::default()
                },
            );
            if i == 0 {
                let sub = if show_continue {
                    "Carry on where you left off"
                } else {
                    "Throw the Dell"
                };
                draw_text_ex(
                    sub,
                    rect.x + 78.0 * s,
                    rect.center().y + 30.0 * s,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: (16.0 * s) as u16,
                        color: if selected {
                            INK
                        } else {
                            ui.theme.text_secondary
                        },
                        ..Default::default()
                    },
                );
            }
        }

        // no thrower on screen: the dell launches itself from the pile every cycle.
        // the unseen hand is implied by the motion, which is funnier anyway.
        let cycle = if reduced { 0.0 } else { self.time % 7.6 };
        let rest = view.p(1120.0, 600.0);
        let flying = !reduced && cycle >= 6.7 && self.play_throw_timer <= 0.0;
        if self.play_throw_timer <= 0.0 && !flying {
            let mut c = rest;
            if !reduced {
                if cycle < 0.4 {
                    // a fresh tower rises out of the pile to replace the last one
                    c.y += (1.0 - ease_out(cycle / 0.4)) * 90.0 * s;
                } else if cycle < 6.2 {
                    c.y += (self.time / 0.6).sin() * 1.5 * s;
                } else {
                    // windup shake: something off-screen is winding up
                    c.x += (self.time * 40.0).sin() * 2.0 * s;
                }
            }
            let mood = if cycle >= 6.2 && !reduced {
                "dell_tower_panic"
            } else {
                "dell_tower_calm"
            };
            assets.draw_art_sized(mood, c, 0.57 * s, 0.0, Color::new(1.0, 1.0, 1.0, 1.0));
        }
        if flying {
            let t = ((cycle - 6.7) / 0.9).clamp(0.0, 1.0);
            let ctrl = view.p(1080.0, 120.0);
            let to = view.p(1330.0, 40.0);
            let a = rest.lerp(ctrl, t);
            let b = ctrl.lerp(to, t);
            let pos = a.lerp(b, t);
            assets.draw_art_sized(
                "dell_tower_panic",
                pos,
                0.57 * s,
                t * 4.0,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        }

        // play throw-at-camera wipe
        if self.play_throw_timer > 0.0 {
            let t = (self.play_throw_timer / 0.3).clamp(0.0, 1.0);
            let center = rest.lerp(view.p(view.w / 2.0, view.h / 2.0), ease_out(t));
            let size = vec2(150.0 * s, 223.0 * s)
                .lerp(vec2(view.w * s * 1.4, view.h * s * 1.4), ease_out(t));
            assets.draw_art(
                "dell_tower_panic",
                center,
                size,
                t * 0.8,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        }

        // bolts plate, bottom-right
        let bolts_rect_v = Rect::new(view.w - 204.0, view.h - 74.0, 164.0, 46.0);
        let bolts_rect = view.rect(bolts_rect_v);
        plate(bolts_rect, 10.0 * s, INK, 3.0 * s);
        if let Some(tex) = assets.art("icon_bolt") {
            let d = vec2(26.0 * s, 26.0 * s);
            draw_texture_ex(
                tex,
                bolts_rect.x + 12.0 * s,
                bolts_rect.center().y - d.y / 2.0,
                SODIUM,
                DrawTextureParams {
                    dest_size: Some(d),
                    ..Default::default()
                },
            );
        }
        draw_text_ex(
            &bolts.to_string(),
            bolts_rect.x + 48.0 * s,
            bolts_rect.center().y + 8.0 * s,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: (26.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        let version = concat!("v", env!("CARGO_PKG_VERSION"));
        let vd = measure_text(version, ui.font("mono"), (12.0 * s) as u16, 1.0);
        draw_text_ex(
            version,
            bolts_rect.right() - vd.width,
            bolts_rect.bottom() + 16.0 * s,
            TextParams {
                font: ui.font("mono"),
                font_size: (12.0 * s) as u16,
                color: Color::new(PAPER.r, PAPER.g, PAPER.b, 0.6),
                ..Default::default()
            },
        );

        // secondary links
        let (credits_rect, quit_rect) = Self::link_rects(&view);
        let mouse = view.mouse();
        for (rect_v, label) in [(credits_rect, "Credits"), (quit_rect, "Quit")] {
            let rect = view.rect(rect_v);
            let hovered = rect.contains(vec2(mouse.x * s, mouse.y * s));
            draw_text_ex(
                label,
                rect.x,
                rect.center().y + 6.0 * s,
                TextParams {
                    font: ui.font("condensed"),
                    font_size: (20.0 * s) as u16,
                    color: if hovered { ui.theme.primary } else { PAPER },
                    ..Default::default()
                },
            );
        }

        if self.confirm_quit {
            draw_rectangle(
                0.0,
                0.0,
                screen_width(),
                screen_height(),
                Color::new(INK.r, INK.g, INK.b, 0.7),
            );
            let panel = view.rect(Rect::new(
                view.w / 2.0 - 230.0,
                view.h / 2.0 - 90.0,
                460.0,
                180.0,
            ));
            plate(panel, 16.0 * s, PANEL, 3.0 * s);
            let q = "Quit Dell Thrower 2?";
            let qd = measure_text(q, ui.font("condensed-bold"), (32.0 * s) as u16, 1.0);
            draw_text_ex(
                q,
                panel.center().x - qd.width / 2.0,
                panel.y + 52.0 * s,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: (32.0 * s) as u16,
                    color: PAPER,
                    ..Default::default()
                },
            );
            let yes = view.rect(Rect::new(
                view.w / 2.0 - 170.0,
                view.h / 2.0 + 30.0,
                160.0,
                52.0,
            ));
            let no = view.rect(Rect::new(
                view.w / 2.0 + 20.0,
                view.h / 2.0 + 30.0,
                160.0,
                52.0,
            ));
            plate(yes, 12.0 * s, SILVER, 3.0 * s);
            plate(no, 12.0 * s, INK, 3.0 * s);
            for (r, label, col) in [(yes, "Yes", INK), (no, "No", PAPER)] {
                let d = measure_text(label, ui.font("condensed-bold"), (24.0 * s) as u16, 1.0);
                draw_text_ex(
                    label,
                    r.center().x - d.width / 2.0,
                    r.center().y + 8.0 * s,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: (24.0 * s) as u16,
                        color: col,
                        ..Default::default()
                    },
                );
            }
        }
    }

    pub fn draw_splash(&self, assets: &AssetManager, ui: &UiManager) {
        Self::draw_cover(assets, "bg_menu");
        let s = (screen_width() / 1280.0).min(screen_height() / 720.0);
        let center = vec2(screen_width() / 2.0, screen_height() / 2.0 - 60.0 * s);

        // tower lands, squashes, title appears (1.2 s card, skippable)
        let (pos_y, squash_x, squash_y, alpha) = match self.splash_phase {
            SplashPhase::Land => {
                let t = (self.splash_timer / 0.45).clamp(0.0, 1.0);
                let fall = (1.0 - t * t) * -420.0 * s;
                let squash = if t > 0.82 { (t - 0.82) / 0.18 } else { 0.0 };
                (fall, 1.0 + squash * 0.25, 1.0 - squash * 0.25, 1.0)
            }
            SplashPhase::Title => (0.0, 1.0, 1.0, 1.0),
            SplashPhase::Done => (0.0, 1.0, 1.0, 0.0),
        };
        let dest = vec2(264.0 * 0.9 * s * squash_x, 392.0 * 0.9 * s * squash_y);
        assets.draw_art(
            "dell_tower_calm",
            center + vec2(0.0, pos_y),
            dest,
            0.0,
            Color::new(1.0, 1.0, 1.0, alpha),
        );

        if self.splash_phase == SplashPhase::Title {
            let a = ease_out(self.splash_timer / 0.4);
            let w = 620.0 * s;
            let h = 240.0 * s;
            assets.draw_art(
                "logo_title",
                vec2(screen_width() / 2.0, center.y + 280.0 * s),
                vec2(w, h),
                0.0,
                Color::new(1.0, 1.0, 1.0, a),
            );
            let _ = ui;
        }
    }
}

fn mouse_pos_in(mouse: Vec2, r: Rect) -> bool {
    r.contains(mouse)
}
