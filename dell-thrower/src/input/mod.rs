use crate::settings::Settings;
use macroquad::prelude::*;
use std::collections::HashSet;

// touch helpers. menus ride mouse_position() (macroquad mirrors one finger
// into mouse events for free); gameplay uses these so a tap is not just an
// invisible cursor while playing.

#[derive(Clone, Copy, Debug, Default)]
pub struct TouchAction {
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
}

impl TouchAction {
    fn from_state(down: bool, pressed: bool, released: bool) -> Self {
        Self {
            down,
            pressed,
            released,
        }
    }
    pub fn down(&self) -> bool {
        self.down
    }
    pub fn pressed(&self) -> bool {
        self.pressed
    }
    pub fn released(&self) -> bool {
        self.released
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stick {
    pub active: bool,
    pub delta: Vec2, // -1..1
}

#[derive(Clone, Debug)]
pub struct TouchUi {
    pub visible: bool,
    scale: f32,
    off: Vec2,
    // button state
    primary_down: bool,
    primary_prev: bool,
    secondary_down: bool,
    secondary_prev: bool,
    pause_down: bool,
    pause_prev: bool,
    // aim stick (left side drag)
    aim_touch: Option<u64>,
    aim_origin: Vec2,
    aim_delta: Vec2,
    // one-shot taps consumed by gameplay (screen coords)
    taps: Vec<Vec2>,
}

impl Default for TouchUi {
    fn default() -> Self {
        Self::new()
    }
}

impl TouchUi {
    pub fn new() -> Self {
        Self {
            visible: false,
            scale: 1.0,
            off: Vec2::ZERO,
            primary_down: false,
            primary_prev: false,
            secondary_down: false,
            secondary_prev: false,
            pause_down: false,
            pause_prev: false,
            aim_touch: None,
            aim_origin: Vec2::ZERO,
            aim_delta: Vec2::ZERO,
            taps: Vec::new(),
        }
    }

    pub fn begin_frame(&mut self, settings: &Settings) {
        self.visible = crate::settings::touch_ui_active(settings);
        self.scale = settings.touch_button_scale();
        self.off = vec2(
            settings.controls.touch_offset_x,
            settings.controls.touch_offset_y,
        );
        self.primary_prev = self.primary_down;
        self.secondary_prev = self.secondary_down;
        self.pause_prev = self.pause_down;
        self.primary_down = false;
        self.secondary_down = false;
        self.pause_down = false;
        self.taps.clear();

        if !self.visible {
            self.aim_touch = None;
            self.aim_delta = Vec2::ZERO;
            return;
        }

        let touches = touches();
        let mut seen_aim = false;
        let mut fresh_ids: HashSet<u64> = HashSet::new();
        for t in &touches {
            fresh_ids.insert(t.id);
            let p = t.position;
            if self.pause_rect().contains(p) {
                self.pause_down = true;
                continue;
            }
            if self.primary_rect().contains(p) {
                self.primary_down = true;
                continue;
            }
            if self.secondary_rect().contains(p) {
                self.secondary_down = true;
                continue;
            }
            // left side is stick country (pause area excluded)
            let in_aim_zone = p.x < screen_width() * 0.45 && p.y > screen_height() * 0.20;
            match self.aim_touch {
                Some(id) if id == t.id => {
                    seen_aim = true;
                    let max_r = 72.0 * self.scale;
                    let mut d = p - self.aim_origin;
                    let len = d.length();
                    if len > max_r {
                        d = d / len * max_r;
                    }
                    self.aim_delta = d / max_r;
                }
                None if in_aim_zone && matches!(t.phase, TouchPhase::Started) => {
                    self.aim_touch = Some(t.id);
                    self.aim_origin = p;
                    self.aim_delta = Vec2::ZERO;
                    seen_aim = true;
                }
                _ => {
                    // everything else is just a tap
                    if matches!(t.phase, TouchPhase::Started) {
                        self.taps.push(p);
                    }
                }
            }
        }
        if !seen_aim && self.aim_touch.is_some() {
            // finger gone (lifted, off-screen, whatever): stick is dead
            if let Some(id) = self.aim_touch {
                if !fresh_ids.contains(&id) {
                    self.aim_touch = None;
                    self.aim_delta = Vec2::ZERO;
                }
            }
        }
    }

    pub fn primary(&self) -> TouchAction {
        TouchAction::from_state(
            self.primary_down,
            self.primary_down && !self.primary_prev,
            !self.primary_down && self.primary_prev,
        )
    }

    pub fn secondary(&self) -> TouchAction {
        TouchAction::from_state(
            self.secondary_down,
            self.secondary_down && !self.secondary_prev,
            !self.secondary_down && self.secondary_prev,
        )
    }

    pub fn pause(&self) -> TouchAction {
        TouchAction::from_state(
            self.pause_down,
            self.pause_down && !self.pause_prev,
            !self.pause_down && self.pause_prev,
        )
    }

    pub fn aim_stick(&self) -> Stick {
        Stick {
            active: self.aim_touch.is_some(),
            delta: self.aim_delta,
        }
    }

    pub fn taps(&self) -> &[Vec2] {
        &self.taps
    }

    pub fn has_tap(&self) -> bool {
        !self.taps.is_empty()
    }

    // geometry (original desktop positions; buttons are drawn round)
    pub fn primary_rect(&self) -> Rect {
        let s = self.scale;
        let w = 132.0 * s;
        let h = 132.0 * s;
        Rect::new(
            screen_width() - w - 28.0 * s + self.off.x,
            screen_height() - h - 36.0 * s + self.off.y,
            w,
            h,
        )
    }

    pub fn secondary_rect(&self) -> Rect {
        let s = self.scale;
        let w = 104.0 * s;
        let h = 104.0 * s;
        let p = self.primary_rect();
        Rect::new(p.x - w - 18.0 * s, p.y + 28.0 * s, w, h)
    }

    pub fn pause_rect(&self) -> Rect {
        let s = self.scale;
        Rect::new(
            screen_width() - 72.0 * s - 18.0 + self.off.x,
            18.0 + self.off.y,
            72.0 * s,
            52.0 * s,
        )
    }

    pub fn draw(&self, primary_label: &str, secondary_label: &str) {
        if !self.visible {
            return;
        }
        self.draw_round_button(self.primary_rect(), primary_label, self.primary_down, true);
        if !secondary_label.is_empty() {
            self.draw_round_button(
                self.secondary_rect(),
                secondary_label,
                self.secondary_down,
                false,
            );
        }
        self.draw_round_button(self.pause_rect(), "PAUSE", self.pause_down, false);
        self.draw_stick();
    }

    fn draw_stick(&self) {
        let Some(_) = self.aim_touch else {
            let s = self.scale;
            let cx = 120.0 * s;
            let cy = screen_height() - 150.0 * s;
            draw_circle_lines(cx, cy, 54.0 * s, 2.0, Color::new(1.0, 1.0, 1.0, 0.10));
            // small center dot hint
            draw_circle(cx, cy, 6.0 * s, Color::new(1.0, 1.0, 1.0, 0.10));
            return;
        };
        let base = self.aim_origin;
        let max_r = 72.0 * self.scale;
        let knob = base + self.aim_delta * max_r;
        draw_circle(base.x, base.y, max_r, Color::new(0.0, 0.0, 0.0, 0.18));
        draw_circle_lines(base.x, base.y, max_r, 2.0, Color::new(1.0, 1.0, 1.0, 0.25));
        draw_circle(
            knob.x,
            knob.y,
            28.0 * self.scale,
            Color::new(1.0, 1.0, 1.0, 0.28),
        );
        draw_circle_lines(
            knob.x,
            knob.y,
            28.0 * self.scale,
            2.0,
            Color::new(1.0, 1.0, 1.0, 0.55),
        );
    }

    fn draw_round_button(&self, r: Rect, label: &str, down: bool, accent: bool) {
        let c = r.center();
        let rad = r.w.min(r.h) * 0.5;
        let bg = if down {
            Color::new(0.96, 0.96, 0.98, 0.30)
        } else if accent {
            Color::new(0.10, 0.08, 0.18, 0.30)
        } else {
            Color::new(0.10, 0.08, 0.18, 0.22)
        };
        let border = if down {
            Color::new(1.0, 1.0, 1.0, 0.80)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.40)
        };
        draw_circle(c.x, c.y, rad, bg);
        draw_circle_lines(c.x, c.y, rad, 2.0, border);
        let icon = Color::new(1.0, 1.0, 1.0, 0.90);
        let s = rad * 0.45;
        match label {
            "THROW" => {
                // arrow / launch icon
                draw_line(
                    c.x - s * 0.8,
                    c.y + s * 0.5,
                    c.x + s * 0.7,
                    c.y - s * 0.5,
                    3.0,
                    icon,
                );
                draw_line(
                    c.x + s * 0.7,
                    c.y - s * 0.5,
                    c.x + s * 0.1,
                    c.y - s * 0.55,
                    3.0,
                    icon,
                );
                draw_line(
                    c.x + s * 0.7,
                    c.y - s * 0.5,
                    c.x + s * 0.65,
                    c.y + s * 0.1,
                    3.0,
                    icon,
                );
                draw_circle(c.x - s * 0.85, c.y + s * 0.55, s * 0.18, icon);
            }
            "JUMP" => {
                // up chevron
                draw_line(c.x - s * 0.7, c.y + s * 0.2, c.x, c.y - s * 0.6, 3.0, icon);
                draw_line(c.x, c.y - s * 0.6, c.x + s * 0.7, c.y + s * 0.2, 3.0, icon);
                draw_line(
                    c.x - s * 0.6,
                    c.y + s * 0.65,
                    c.x + s * 0.6,
                    c.y + s * 0.65,
                    3.0,
                    icon,
                );
            }
            "SLIDE" => {
                // down chevron
                draw_line(c.x - s * 0.7, c.y - s * 0.2, c.x, c.y + s * 0.6, 3.0, icon);
                draw_line(c.x, c.y + s * 0.6, c.x + s * 0.7, c.y - s * 0.2, 3.0, icon);
                draw_line(
                    c.x - s * 0.6,
                    c.y - s * 0.65,
                    c.x + s * 0.6,
                    c.y - s * 0.65,
                    3.0,
                    icon,
                );
            }
            "TAP" | "HIT" => {
                // crosshair/tap dot
                draw_circle_lines(c.x, c.y, s * 0.55, 2.0, icon);
                draw_circle(c.x, c.y, s * 0.16, icon);
            }
            "PAUSE" | "II" => {
                let bw = s * 0.22;
                let bh = s * 0.9;
                draw_rectangle(c.x - bw * 1.5, c.y - bh / 2.0, bw, bh, icon);
                draw_rectangle(c.x + bw * 0.5, c.y - bh / 2.0, bw, bh, icon);
            }
            _ => {
                let font = (rad * 0.45) as u16;
                let dims = measure_text(label, None, font, 1.0);
                draw_text_ex(
                    label,
                    c.x - dims.width / 2.0,
                    c.y + dims.height * 0.35,
                    TextParams {
                        font: None,
                        font_size: font,
                        color: icon,
                        ..Default::default()
                    },
                );
            }
        }
    }
}

pub fn show_software_keyboard(show: bool) {
    #[cfg(target_os = "android")]
    {
        // miniquad-only toy. on desktop there is nothing to do.
        unsafe {
            let env = miniquad::native::android::attach_jni_env();
            let activity = miniquad::native::android::ACTIVITY;
            if !activity.is_null() {
                miniquad::call_void_method!(
                    env,
                    activity,
                    "showKeyboard",
                    "(Z)V",
                    show as std::os::raw::c_int
                );
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = show;
    }
}
