use crate::assets::AssetManager;
use crate::settings::Settings;
use macroquad::prelude::*;
use std::collections::HashMap;

// after-hours surplus tokens (UI_DESIGN_SYSTEM.md)
pub const fn rgb(h: u32) -> Color {
    Color::new(
        ((h >> 16) & 255) as f32 / 255.0,
        ((h >> 8) & 255) as f32 / 255.0,
        (h & 255) as f32 / 255.0,
        1.0,
    )
}

pub const INK: Color = rgb(0x17132B);
pub const NIGHT: Color = rgb(0x2A2150);
pub const DUSK: Color = rgb(0x4C3575);
pub const MAUVE: Color = rgb(0x8A4A7D);
pub const EMBER: Color = rgb(0xF2785C);
pub const SODIUM: Color = rgb(0xFFC15E);
pub const PAPER: Color = rgb(0xF4F6FA);
pub const SILVER: Color = rgb(0xD5DAE6);
pub const PANEL: Color = rgb(0x241D45);
pub const PANEL_HI: Color = rgb(0x332963);
pub const MUTED: Color = rgb(0xB9B4D4);
pub const DISABLED: Color = rgb(0x6F6994);
pub const CHASSIS: Color = rgb(0x3A3F52);
pub const CHASSIS_HI: Color = rgb(0x565D75);
pub const SUCCESS: Color = rgb(0x6EE7A0);
pub const WARNING: Color = rgb(0xFFD166);
pub const ERROR: Color = rgb(0xFF6B6B);

fn luminance(c: Color) -> f32 {
    let lin = |v: f32| {
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    let (hi, lo) = if luminance(a) >= luminance(b) {
        (luminance(a), luminance(b))
    } else {
        (luminance(b), luminance(a))
    };
    (hi + 0.05) / (lo + 0.05)
}

// ink or paper text on an accent fill, chosen by contrast
pub fn text_on_color(c: Color) -> Color {
    if contrast_ratio(c, INK) >= contrast_ratio(c, PAPER) {
        INK
    } else {
        PAPER
    }
}

pub struct View {
    pub s: f32,
    pub w: f32,
    pub h: f32,
}

impl View {
    pub fn new(ui_scale: f32) -> Self {
        let fit = (screen_width() / 1280.0).min(screen_height() / 720.0);
        let max_scale = screen_height() / 480.0;
        let mut s = (fit * ui_scale).min(max_scale).max(0.05);
        if crate::platform::is_android() {
            // phones report high px density; bump a bit for finger/readability
            s = (s * 1.12).min(max_scale);
        }
        Self {
            s,
            w: screen_width() / s,
            h: screen_height() / s,
        }
    }

    pub fn mouse(&self) -> Vec2 {
        Vec2::from(mouse_position()) / self.s
    }

    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        vec2(x * self.s, y * self.s)
    }

    pub fn rect(&self, r: Rect) -> Rect {
        Rect::new(r.x * self.s, r.y * self.s, r.w * self.s, r.h * self.s)
    }

    pub fn font(&self, size: u16) -> u16 {
        ((size as f32 * self.s).round() as u16).max(8)
    }
}

// chamfered asset-tag plate: top-left and bottom-right corners cut
pub fn plate(r: Rect, chamfer: f32, fill: Color, line_width: f32) {
    plate_colored(r, chamfer, fill, line_width, INK);
}

pub fn plate_colored(r: Rect, chamfer: f32, fill: Color, line_width: f32, line_color: Color) {
    let c = chamfer.clamp(0.0, (r.w.min(r.h)) / 2.0);
    let p = [
        vec2(r.x + c, r.y),
        vec2(r.right(), r.y),
        vec2(r.right(), r.bottom() - c),
        vec2(r.right() - c, r.bottom()),
        vec2(r.x, r.bottom()),
        vec2(r.x, r.y + c),
    ];
    if fill.a > 0.0 {
        for i in 1..5 {
            draw_triangle(p[0], p[i], p[i + 1], fill);
        }
    }
    if line_width > 0.0 {
        for i in 0..6 {
            let a = p[i];
            let b = p[(i + 1) % 6];
            draw_line(a.x, a.y, b.x, b.y, line_width, line_color);
        }
    }
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub background: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub primary: Color,
    pub primary_hover: Color,
    pub primary_pressed: Color,
    pub secondary: Color,
    pub secondary_hover: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_disabled: Color,
    pub border: Color,
    pub border_focus: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub overlay: Color,
    pub shadow: Color,
}

impl Theme {
    pub fn from_settings(settings: &Settings) -> Self {
        let (primary, secondary) = settings.get_accent_colors();
        Self::build(primary, secondary, settings.high_contrast())
    }

    pub fn haliade_default() -> Self {
        Self::from_colors(rgb(0x19B5FE), rgb(0x7B4DE0))
    }

    fn from_colors(primary: Color, secondary: Color) -> Self {
        Self::build(primary, secondary, false)
    }

    fn build(primary: Color, secondary: Color, high_contrast: bool) -> Self {
        let primary_hover = lighten(primary, 0.15);
        let primary_pressed = darken(primary, 0.1);
        let secondary_hover = lighten(secondary, 0.15);

        let (background, surface, surface_elevated, text_primary, text_secondary, border) =
            if high_contrast {
                (
                    rgb(0x0B0820),
                    rgb(0x1B1540),
                    rgb(0x2A2150),
                    Color::new(1.0, 1.0, 1.0, 1.0),
                    rgb(0xD8D2FF),
                    PAPER,
                )
            } else {
                (NIGHT, PANEL, PANEL_HI, PAPER, MUTED, INK)
            };

        Self {
            background,
            surface,
            surface_elevated,
            primary,
            primary_hover,
            primary_pressed,
            secondary,
            secondary_hover,
            accent: primary,
            accent_hover: primary_hover,
            text_primary,
            text_secondary,
            text_disabled: DISABLED,
            border,
            border_focus: primary,
            success: SUCCESS,
            warning: WARNING,
            error: ERROR,
            overlay: Color::new(0.09, 0.07, 0.17, 0.55),
            shadow: Color::new(0.09, 0.07, 0.17, 0.4),
        }
    }
}

fn lighten(c: Color, amount: f32) -> Color {
    Color::new(
        (c.r + amount).min(1.0),
        (c.g + amount).min(1.0),
        (c.b + amount).min(1.0),
        c.a,
    )
}

fn darken(c: Color, amount: f32) -> Color {
    Color::new(
        (c.r - amount).max(0.0),
        (c.g - amount).max(0.0),
        (c.b - amount).max(0.0),
        c.a,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Normal,
    Hover,
    Pressed,
    Disabled,
    Focused,
}

#[derive(Debug, Clone)]
pub struct Button {
    pub rect: Rect,
    pub label: String,
    pub state: ButtonState,
    pub enabled: bool,
    pub icon: Option<String>,
    pub style: ButtonStyle,
    pub animation: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Icon,
    Disabled,
}

impl Button {
    pub fn new(rect: Rect, label: impl Into<String>) -> Self {
        Self {
            rect,
            label: label.into(),
            state: ButtonState::Normal,
            enabled: true,
            icon: None,
            style: ButtonStyle::Primary,
            animation: 0.0,
        }
    }

    pub fn secondary(mut self) -> Self {
        self.style = ButtonStyle::Secondary;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.style = ButtonStyle::Ghost;
        self
    }

    pub fn danger(mut self) -> Self {
        self.style = ButtonStyle::Danger;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self.style = ButtonStyle::Icon;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }

    pub fn update(&mut self, dt: f32, mouse_pos: Vec2) -> bool {
        let was_hovered = self.state == ButtonState::Hover || self.state == ButtonState::Pressed;
        let is_hovered = self.enabled && self.rect.contains(mouse_pos);

        if !self.enabled {
            self.state = ButtonState::Disabled;
            self.animation = (self.animation - dt * 8.0).max(0.0);
        } else if is_mouse_button_down(MouseButton::Left) && is_hovered {
            self.state = ButtonState::Pressed;
            self.animation = (self.animation + dt * 12.0).min(1.0);
        } else if is_hovered {
            self.state = ButtonState::Hover;
            self.animation = (self.animation + dt * 8.0).min(1.0);
        } else {
            self.state = ButtonState::Normal;
            self.animation = (self.animation - dt * 8.0).max(0.0);
        }

        was_hovered
            && self.state == ButtonState::Hover
            && is_mouse_button_released(MouseButton::Left)
    }

    pub fn draw(&self, theme: &Theme, font: Option<&Font>, font_size: f32) {
        let (bg, border, text) = match (self.style, self.state) {
            (ButtonStyle::Disabled, _) => (theme.surface, theme.border, theme.text_disabled),
            (ButtonStyle::Primary, ButtonState::Disabled) => {
                (theme.surface, theme.border, theme.text_disabled)
            }
            (ButtonStyle::Primary, ButtonState::Pressed) => {
                (theme.primary_pressed, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Primary, ButtonState::Hover) => {
                (theme.primary_hover, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Primary, _) => (theme.primary, theme.primary, theme.text_primary),

            (ButtonStyle::Secondary, ButtonState::Disabled) => {
                (theme.surface, theme.border, theme.text_disabled)
            }
            (ButtonStyle::Secondary, ButtonState::Pressed) => {
                (theme.secondary, theme.secondary, theme.text_primary)
            }
            (ButtonStyle::Secondary, ButtonState::Hover) => {
                (theme.secondary_hover, theme.secondary, theme.text_primary)
            }
            (ButtonStyle::Secondary, _) => {
                (theme.surface_elevated, theme.secondary, theme.text_primary)
            }

            (ButtonStyle::Ghost, ButtonState::Disabled) => (
                Color::new(0.0, 0.0, 0.0, 0.0),
                Color::new(0.0, 0.0, 0.0, 0.0),
                theme.text_disabled,
            ),
            (ButtonStyle::Ghost, ButtonState::Pressed) => {
                (theme.primary, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Ghost, ButtonState::Hover) => (
                Color::new(theme.primary.r, theme.primary.g, theme.primary.b, 0.15),
                theme.primary,
                theme.text_primary,
            ),
            (ButtonStyle::Ghost, _) => (
                Color::new(0.0, 0.0, 0.0, 0.0),
                Color::new(0.0, 0.0, 0.0, 0.0),
                theme.text_secondary,
            ),

            (ButtonStyle::Danger, ButtonState::Disabled) => {
                (theme.surface, theme.border, theme.text_disabled)
            }
            (ButtonStyle::Danger, ButtonState::Pressed) => {
                (theme.error, theme.error, theme.text_primary)
            }
            (ButtonStyle::Danger, ButtonState::Hover) => (
                Color::new(theme.error.r, theme.error.g, theme.error.b, 0.8),
                theme.error,
                theme.text_primary,
            ),
            (ButtonStyle::Danger, _) => (theme.surface_elevated, theme.error, theme.error),

            (ButtonStyle::Icon, ButtonState::Disabled) => {
                (theme.surface, theme.border, theme.text_disabled)
            }
            (ButtonStyle::Icon, ButtonState::Pressed) => {
                (theme.primary_pressed, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Icon, ButtonState::Hover) => {
                (theme.primary_hover, theme.primary, theme.text_primary)
            }
            (ButtonStyle::Icon, _) => (theme.surface_elevated, theme.border, theme.text_primary),
        };

        let text = if self.enabled && bg.a > 0.5 && self.style != ButtonStyle::Ghost {
            text_on_color(bg)
        } else {
            text
        };

        let scale = 1.0 - self.animation * 0.02;
        let scaled_rect = Rect::new(
            self.rect.x + self.rect.w * (1.0 - scale) / 2.0,
            self.rect.y + self.rect.h * (1.0 - scale) / 2.0,
            self.rect.w * scale,
            self.rect.h * scale,
        );

        plate_colored(scaled_rect, 12.0, bg, 3.0, border);

        let label = if let Some(icon) = &self.icon {
            format!("{} {}", icon, self.label)
        } else {
            self.label.clone()
        };

        let text_dims = measure_text(&label, font, font_size as u16, 1.0);
        let text_x = scaled_rect.center().x - text_dims.width / 2.0;
        // macroquad renders the text rect at [y - offset_y, y - offset_y + height],
        // so the baseline that centers it is center - height/2 + offset_y
        let text_y = scaled_rect.center().y - text_dims.height / 2.0 + text_dims.offset_y;
        draw_text_ex(
            &label,
            text_x,
            text_y,
            TextParams {
                font,
                font_size: font_size as u16,
                color: text,
                font_scale: 1.0,
                font_scale_aspect: 1.0,
                rotation: 0.0,
            },
        );
    }
}

#[derive(Debug, Clone)]
pub struct Slider {
    pub rect: Rect,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub label: String,
    pub dragging: bool,
    pub show_value: bool,
}

impl Slider {
    pub fn new(rect: Rect, label: impl Into<String>, min: f32, max: f32, value: f32) -> Self {
        Self {
            rect,
            label: label.into(),
            min,
            max,
            value: value.clamp(min, max),
            dragging: false,
            show_value: true,
        }
    }

    pub fn update(&mut self, _dt: f32, mouse_pos: Vec2) -> bool {
        let handle_rect = self.handle_rect();
        let handle_hovered = handle_rect.contains(mouse_pos);

        if is_mouse_button_down(MouseButton::Left) && (handle_hovered || self.dragging) {
            if self.rect.contains(mouse_pos) || self.dragging {
                self.dragging = true;
                let t = ((mouse_pos.x - self.rect.x) / self.rect.w).clamp(0.0, 1.0);
                self.value = self.min + t * (self.max - self.min);
                return true;
            }
        } else {
            self.dragging = false;
        }
        false
    }

    fn handle_rect(&self) -> Rect {
        let t = (self.value - self.min) / (self.max - self.min);
        let handle_x = self.rect.x + t * self.rect.w - 8.0;
        Rect::new(handle_x, self.rect.y - 6.0, 16.0, self.rect.h + 12.0)
    }

    pub fn draw(&self, theme: &Theme, font: Option<&Font>, font_size: f32) {
        let _label_dims = measure_text(&self.label, font, font_size as u16, 1.0);
        draw_text_ex(
            &self.label,
            self.rect.x,
            self.rect.y - 8.0,
            TextParams {
                font,
                font_size: font_size as u16,
                color: theme.text_primary,
                ..Default::default()
            },
        );

        let track = Rect::new(self.rect.x, self.rect.center().y - 7.0, self.rect.w, 14.0);
        plate(track, 7.0, INK, 0.0);

        let t = ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0);
        let fill_w = self.rect.w * t;
        if fill_w > 2.0 {
            plate(
                Rect::new(self.rect.x, track.y, fill_w, track.h),
                7.0,
                theme.primary,
                0.0,
            );
        }

        let handle_x = self.rect.x + fill_w - 8.0;
        let knob_fill = if self.dragging { theme.primary } else { PAPER };
        plate(
            Rect::new(handle_x, self.rect.center().y - 15.0, 16.0, 30.0),
            6.0,
            knob_fill,
            3.0,
        );

        if self.show_value {
            let val_text = format!("{:.0}%", self.value * 100.0);
            let val_dims = measure_text(&val_text, font, (font_size - 2.0) as u16, 1.0);
            draw_text_ex(
                &val_text,
                self.rect.x + self.rect.w + 12.0,
                self.rect.center().y + val_dims.height / 2.0,
                TextParams {
                    font,
                    font_size: (font_size - 2.0) as u16,
                    color: theme.text_secondary,
                    ..Default::default()
                },
            );
        }
    }
}

#[derive(Debug, Clone)]
pub struct Checkbox {
    pub rect: Rect,
    pub label: String,
    pub checked: bool,
    pub animation: f32,
    pressed_inside: bool,
}

impl Checkbox {
    pub fn new(rect: Rect, label: impl Into<String>, checked: bool) -> Self {
        Self {
            rect,
            label: label.into(),
            checked,
            animation: if checked { 1.0 } else { 0.0 },
            pressed_inside: false,
        }
    }

    pub fn update(&mut self, dt: f32, mouse_pos: Vec2) -> bool {
        let target = if self.checked { 1.0 } else { 0.0 };
        self.animation += (target - self.animation) * dt * 12.0;

        if is_mouse_button_pressed(MouseButton::Left) && self.rect.contains(mouse_pos) {
            self.pressed_inside = true;
        }
        let clicked = self.pressed_inside
            && self.rect.contains(mouse_pos)
            && is_mouse_button_released(MouseButton::Left);
        if is_mouse_button_released(MouseButton::Left) {
            self.pressed_inside = false;
        }
        if clicked {
            self.checked = !self.checked;
        }
        clicked
    }

    pub fn draw(&self, theme: &Theme, font: Option<&Font>, font_size: f32) {
        // toggle: 72x36 plate, knob slides, On/Off word, then label
        let toggle = Rect::new(self.rect.x, self.rect.center().y - 18.0, 72.0, 36.0);
        let on = self.animation > 0.5;
        let fill = if on { theme.primary } else { INK };
        plate(toggle, 10.0, fill, 3.0);
        let knob_x = toggle.x + 5.0 + self.animation * (toggle.w - 31.0);
        plate(
            Rect::new(knob_x, toggle.y + 5.0, 26.0, 26.0),
            8.0,
            PAPER,
            3.0,
        );
        let state_text = if on { "On" } else { "Off" };
        draw_text_ex(
            state_text,
            toggle.right() + 10.0,
            self.rect.center().y + 6.0,
            TextParams {
                font,
                font_size: font_size as u16,
                color: theme.text_secondary,
                ..Default::default()
            },
        );
        draw_text_ex(
            &self.label,
            toggle.right() + 44.0,
            self.rect.center().y + 6.0,
            TextParams {
                font,
                font_size: font_size as u16,
                color: theme.text_primary,
                ..Default::default()
            },
        );
    }
}

#[derive(Debug, Clone)]
pub struct ColorPicker {
    pub rect: Rect,
    pub color: Color,
    pub open: bool,
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}

impl ColorPicker {
    pub fn new(rect: Rect, color: Color) -> Self {
        let (h, s, v) = rgb_to_hsv(color.r, color.g, color.b);
        Self {
            rect,
            color,
            open: false,
            hue: h,
            saturation: s,
            value: v,
        }
    }

    pub fn update(&mut self, _dt: f32, mouse_pos: Vec2) -> bool {
        let clicked_main =
            self.rect.contains(mouse_pos) && is_mouse_button_released(MouseButton::Left);
        if clicked_main {
            self.open = !self.open;
            return true;
        }

        if self.open {
            let picker_rect = Rect::new(self.rect.x, self.rect.bottom() + 4.0, 200.0, 200.0);
            if picker_rect.contains(mouse_pos) && is_mouse_button_down(MouseButton::Left) {
                let rel_x = (mouse_pos.x - picker_rect.x) / picker_rect.w;
                let rel_y = (mouse_pos.y - picker_rect.y) / picker_rect.h;
                self.saturation = rel_x.clamp(0.0, 1.0);
                self.value = 1.0 - rel_y.clamp(0.0, 1.0);
                self.update_color();
                return true;
            }

            let hue_rect = Rect::new(
                picker_rect.x,
                picker_rect.bottom() + 8.0,
                picker_rect.w,
                16.0,
            );
            if hue_rect.contains(mouse_pos) && is_mouse_button_down(MouseButton::Left) {
                self.hue = (mouse_pos.x - hue_rect.x) / hue_rect.w;
                self.update_color();
                return true;
            }

            if is_mouse_button_released(MouseButton::Left)
                && !picker_rect.contains(mouse_pos)
                && !hue_rect.contains(mouse_pos)
            {
                self.open = false;
            }
        }

        false
    }

    fn update_color(&mut self) {
        self.color = hsv_to_rgb(self.hue, self.saturation, self.value);
    }

    pub fn draw(&self, theme: &Theme, _font: Option<&Font>, _font_size: f32) {
        draw_rectangle_rounded(self.rect, 0.2, 6, self.color);
        draw_rectangle_rounded_lines(self.rect, 0.2, 6, 2.0, theme.border);

        if self.open {
            let picker_rect = Rect::new(self.rect.x, self.rect.bottom() + 4.0, 200.0, 200.0);
            draw_rectangle_rounded(picker_rect, 0.1, 8, theme.surface_elevated);
            draw_rectangle_rounded_lines(picker_rect, 0.1, 8, 1.0, theme.border);

            for x in (0..200).step_by(4) {
                for y in (0..200).step_by(4) {
                    let s = x as f32 / 200.0;
                    let v = 1.0 - y as f32 / 200.0;
                    let c = hsv_to_rgb(self.hue, s, v);
                    draw_rectangle(
                        picker_rect.x + x as f32,
                        picker_rect.y + y as f32,
                        4.0,
                        4.0,
                        c,
                    );
                }
            }

            let cursor_x = picker_rect.x + self.saturation * picker_rect.w;
            let cursor_y = picker_rect.y + (1.0 - self.value) * picker_rect.h;
            draw_circle_lines(cursor_x, cursor_y, 8.0, 2.0, Color::new(1.0, 1.0, 1.0, 1.0));
            draw_circle_lines(cursor_x, cursor_y, 6.0, 2.0, Color::new(0.0, 0.0, 0.0, 1.0));

            let hue_rect = Rect::new(
                picker_rect.x,
                picker_rect.bottom() + 8.0,
                picker_rect.w,
                16.0,
            );
            draw_rectangle_rounded(hue_rect, 0.5, 8, theme.surface);
            for x in 0..200 {
                let h = x as f32 / 200.0;
                let c = hsv_to_rgb(h, 1.0, 1.0);
                draw_rectangle(hue_rect.x + x as f32, hue_rect.y, 1.0, hue_rect.h, c);
            }
            let hue_cursor_x = hue_rect.x + self.hue * hue_rect.w;
            draw_rectangle(
                hue_cursor_x - 2.0,
                hue_rect.y - 2.0,
                4.0,
                hue_rect.h + 4.0,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        }
    }
}

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };

    let s = if max == 0.0 { 0.0 } else { delta / max };
    let v = max;
    (h, s, v)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color {
    let c = v * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = match (h * 6.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    Color::new(r + m, g + m, b + m, 1.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncAction {
    ExportSave,
    ImportSave,
    ConnectAccount,
    DisconnectAccount,
    SyncNow,
    ResolveKeepLocal,
    ResolveKeepRemote,
}

pub struct UiManager {
    pub theme: Theme,
    pub fonts: HashMap<String, Font>,
    pub font_regular: Font,
    pub font_bold: Font,
    pub font_condensed: Font,
    pub font_condensed_bold: Font,
    pub tooltips: Vec<Tooltip>,
    screen_shake: f32,
    screen_shake_timer: f32,
    settings_tab: usize,
    settings_return: bool,
    settings_dirty: bool,
    reset_requested: bool,
    capture_binding: Option<usize>,
    picker_secondary: bool,
    picker_hue: f32,
    hex_text: String,
    hex_editing: bool,
    hex_error: bool,
    reset_hold: f32,
    prev_mouse_down: bool,
    picker_texture: Option<Texture2D>,
    picker_texture_hue: f32,
    slider_dragging: Option<Rect>,
    sync_action: Option<SyncAction>,
    pub sync_status: String,
    pub sync_message: String,
    pub sync_last: String,
    pub sync_account: String,
    pub sync_conflict: bool,
}

#[derive(Debug, Clone)]
pub struct Tooltip {
    text: String,
    pos: Vec2,
    timer: f32,
}

impl UiManager {
    pub async fn new(_assets: &AssetManager, settings: &Settings) -> Self {
        fn load_font(name: &str, bytes: &[u8]) -> Font {
            match load_ttf_font_from_bytes(bytes) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("[fonts] {name} failed to load, using default font: {e}");
                    Font::default()
                }
            }
        }

        let font_regular = load_font(
            "Inter-Regular",
            include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
        );
        let font_bold = load_font(
            "Inter-Bold",
            include_bytes!("../../assets/fonts/Inter-Bold.ttf"),
        );
        let font_mono = load_font(
            "JetBrainsMono-Regular",
            include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf"),
        );
        let font_condensed = load_font(
            "BarlowCondensed-SemiBold",
            include_bytes!("../../assets/fonts/BarlowCondensed-SemiBold.ttf"),
        );
        let font_condensed_bold = load_font(
            "BarlowCondensed-ExtraBold",
            include_bytes!("../../assets/fonts/BarlowCondensed-ExtraBold.ttf"),
        );

        let mut fonts = HashMap::new();
        fonts.insert("regular".to_string(), font_regular.clone());
        fonts.insert("bold".to_string(), font_bold.clone());
        fonts.insert("mono".to_string(), font_mono.clone());
        fonts.insert("condensed".to_string(), font_condensed.clone());
        fonts.insert("condensed-bold".to_string(), font_condensed_bold.clone());

        Self {
            theme: Theme::from_settings(settings),
            fonts,
            font_regular,
            font_bold,
            font_condensed,
            font_condensed_bold,
            tooltips: Vec::new(),
            screen_shake: 0.0,
            screen_shake_timer: 0.0,
            settings_tab: 0,
            settings_return: false,
            settings_dirty: false,
            reset_requested: false,
            capture_binding: None,
            picker_secondary: false,
            picker_hue: 0.55,
            hex_text: String::new(),
            hex_editing: false,
            hex_error: false,
            reset_hold: 0.0,
            prev_mouse_down: false,
            picker_texture: None,
            picker_texture_hue: -1.0,
            slider_dragging: None,
            sync_action: None,
            sync_status: "Not connected".to_string(),
            sync_message: "Local save only.".to_string(),
            sync_last: "never".to_string(),
            sync_account: "none".to_string(),
            sync_conflict: false,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.screen_shake_timer > 0.0 {
            self.screen_shake_timer -= dt;
            self.screen_shake = self.screen_shake_timer * 8.0;
        } else {
            self.screen_shake = 0.0;
        }

        self.tooltips.retain_mut(|t| {
            t.timer -= dt;
            t.timer > 0.0
        });
    }

    fn settings_view(settings: &Settings) -> View {
        View::new(settings.ui_scale() * if settings.larger_text() { 1.2 } else { 1.0 })
    }

    fn settings_narrow(view: &View) -> bool {
        view.w < 980.0
    }

    fn back_rect(view: &View) -> Rect {
        if Self::settings_narrow(view) {
            Rect::new(view.w - 152.0, 16.0, 136.0, 52.0)
        } else {
            Rect::new(1092.0, 32.0, 140.0, 52.0)
        }
    }

    fn rail_row_rect(view: &View, i: usize) -> Rect {
        if Self::settings_narrow(view) {
            let cols = 3usize;
            let gap = 8.0;
            let w = ((view.w - 32.0 - gap * (cols as f32 - 1.0)) / cols as f32).max(90.0);
            let col = (i % cols) as f32;
            let row = (i / cols) as f32;
            Rect::new(16.0 + col * (w + gap), 92.0 + row * 52.0, w, 44.0)
        } else {
            Rect::new(48.0, 112.0 + i as f32 * 68.0, 240.0, 56.0)
        }
    }

    fn settings_content_rect(view: &View) -> Rect {
        if Self::settings_narrow(view) {
            let top = 92.0 + 2.0 * 52.0 + 16.0;
            Rect::new(
                16.0,
                top,
                (view.w - 32.0).max(200.0),
                (view.h - top - 16.0).max(200.0),
            )
        } else {
            Rect::new(312.0, 112.0, 544.0, 560.0)
        }
    }

    fn binding_ref<'a>(settings: &'a Settings, idx: usize) -> &'a crate::settings::KeyBinding {
        match idx {
            0 => &settings.controls.throw_key,
            1 => &settings.controls.charge_key,
            2 => &settings.controls.pause_key,
            _ => &settings.controls.menu_key,
        }
    }

    fn binding_mut(settings: &mut Settings, idx: usize) -> &mut crate::settings::KeyBinding {
        match idx {
            0 => &mut settings.controls.throw_key,
            1 => &mut settings.controls.charge_key,
            2 => &mut settings.controls.pause_key,
            _ => &mut settings.controls.menu_key,
        }
    }

    fn binding_desc(b: &crate::settings::KeyBinding) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(k) = &b.key {
            parts.push(k.clone());
        }
        if let Some(m) = &b.mouse_button {
            parts.push(format!("{m} mouse"));
        }
        if parts.is_empty() {
            "Unbound".to_string()
        } else {
            parts.join(" + ")
        }
    }

    fn assign_binding(
        settings: &mut Settings,
        idx: usize,
        new_key: Option<String>,
        new_mouse: Option<String>,
    ) {
        let old_key = Self::binding_mut(settings, idx).key.clone();
        let old_mouse = Self::binding_mut(settings, idx).mouse_button.clone();
        for other in 0..4 {
            if other == idx {
                continue;
            }
            let ob = Self::binding_mut(settings, other);
            if new_key.is_some() && ob.key == new_key {
                ob.key = old_key.clone();
            }
            if new_mouse.is_some() && ob.mouse_button == new_mouse {
                ob.mouse_button = old_mouse.clone();
            }
        }
        let b = Self::binding_mut(settings, idx);
        b.key = new_key;
        b.mouse_button = new_mouse;
    }

    fn color_to_hex(c: Color) -> String {
        format!(
            "#{:02X}{:02X}{:02X}",
            (c.r * 255.0).round() as u8,
            (c.g * 255.0).round() as u8,
            (c.b * 255.0).round() as u8
        )
    }

    fn parse_hex(s: &str) -> Option<Color> {
        let t = s.trim().strip_prefix('#').unwrap_or(s.trim());
        let hex = |v: &str| u32::from_str_radix(v, 16).ok();
        if t.len() == 3 {
            let r = hex(&t[0..1])? * 17;
            let g = hex(&t[1..2])? * 17;
            let b = hex(&t[2..3])? * 17;
            Some(Color::new(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
                1.0,
            ))
        } else if t.len() == 6 {
            let r = hex(&t[0..2])?;
            let g = hex(&t[2..4])?;
            let b = hex(&t[4..6])?;
            Some(Color::new(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
                1.0,
            ))
        } else {
            None
        }
    }

    fn active_color(settings: &Settings, secondary: bool) -> Color {
        if secondary {
            settings.colors.custom.secondary.clone().into()
        } else {
            settings.colors.custom.primary.clone().into()
        }
    }

    fn set_active_color(settings: &mut Settings, secondary: bool, c: Color) {
        if secondary {
            settings.set_custom_secondary(c);
        } else {
            settings.set_custom_primary(c);
        }
    }

    // cached gradient texture: drawing the SV square per-frame was 40k rects of regret
    fn ensure_picker_texture(&mut self, hue: f32) {
        if self.picker_texture.is_some() && (hue - self.picker_texture_hue).abs() < 0.002 {
            return;
        }
        let (w, h) = (160u16, 90u16);
        let mut bytes = Vec::with_capacity(w as usize * h as usize * 4);
        for y in 0..h {
            for x in 0..w {
                let c = hsv_to_rgb(
                    hue,
                    x as f32 / (w - 1) as f32,
                    1.0 - y as f32 / (h - 1) as f32,
                );
                bytes.push((c.r * 255.0) as u8);
                bytes.push((c.g * 255.0) as u8);
                bytes.push((c.b * 255.0) as u8);
                bytes.push(255);
            }
        }
        let img = Image {
            width: w,
            height: h,
            bytes,
        };
        self.picker_texture = Some(Texture2D::from_image(&img));
        self.picker_texture_hue = hue;
    }

    fn slider_value(
        &mut self,
        mouse: Vec2,
        track: Rect,
        down: bool,
        min: f32,
        max: f32,
    ) -> Option<f32> {
        if !down {
            self.slider_dragging = None;
            return None;
        }
        let expanded = Rect::new(
            track.x - 8.0,
            track.y - 16.0,
            track.w + 16.0,
            track.h + 32.0,
        );
        // one owner per drag: a shared bool made every slider answer while any slider was held
        if self.slider_dragging.is_none() && expanded.contains(mouse) {
            self.slider_dragging = Some(track);
        }
        if self.slider_dragging == Some(track) {
            let t = ((mouse.x - track.x) / track.w).clamp(0.0, 1.0);
            Some(min + t * (max - min))
        } else {
            None
        }
    }

    fn clicked(&self, mouse: Vec2, rect: Rect) -> bool {
        rect.contains(mouse) && is_mouse_button_released(MouseButton::Left) && self.prev_mouse_down
    }

    pub fn update_settings(
        &mut self,
        dt: f32,
        settings: &mut Settings,
        audio: &mut crate::audio::AudioManager,
        _assets: &mut AssetManager,
    ) {
        self.theme = Theme::from_settings(settings);
        let view = Self::settings_view(settings);
        let mouse = view.mouse();
        let screen_mouse = Vec2::from(mouse_position());
        let mouse_down_now = is_mouse_button_down(MouseButton::Left);
        let mut audio_changed = false;

        if self.hex_editing {
            let mut done = false;
            while let Some(ch) = get_char_pressed() {
                if ch == '\r' || ch == '\n' {
                    if let Some(c) = Self::parse_hex(&self.hex_text) {
                        Self::set_active_color(settings, self.picker_secondary, c);
                        self.settings_dirty = true;
                        self.hex_error = false;
                    } else {
                        self.hex_error = true;
                    }
                    done = true;
                } else if ch == '\u{8}' {
                    self.hex_text.pop();
                } else if ch.is_ascii_hexdigit() || ch == '#' {
                    if self.hex_text.len() < 7 {
                        self.hex_text.push(ch);
                    }
                }
            }
            if is_key_pressed(KeyCode::Escape) {
                self.hex_editing = false;
                self.hex_error = false;
                let c = Self::active_color(settings, self.picker_secondary);
                self.hex_text = Self::color_to_hex(c);
            } else if done {
                self.hex_editing = false;
                let c = Self::active_color(settings, self.picker_secondary);
                self.hex_text = Self::color_to_hex(c);
            }
            self.prev_mouse_down = mouse_down_now;
            return;
        }

        if let Some(idx) = self.capture_binding {
            if is_key_pressed(KeyCode::Escape) {
                self.capture_binding = None;
            } else if is_mouse_button_pressed(MouseButton::Left)
                || is_mouse_button_pressed(MouseButton::Right)
                || is_mouse_button_pressed(MouseButton::Middle)
            {
                let name = if is_mouse_button_pressed(MouseButton::Left) {
                    "Left"
                } else if is_mouse_button_pressed(MouseButton::Right) {
                    "Right"
                } else {
                    "Middle"
                }
                .to_string();
                Self::assign_binding(settings, idx, None, Some(name));
                self.settings_dirty = true;
                self.capture_binding = None;
                audio.play_sound("menu_select");
            } else if let Some(kc) = get_keys_pressed().into_iter().next() {
                if kc != KeyCode::Escape {
                    Self::assign_binding(settings, idx, Some(format!("{kc:?}")), None);
                    self.settings_dirty = true;
                    self.capture_binding = None;
                    audio.play_sound("menu_select");
                }
            }
            self.prev_mouse_down = mouse_down_now;
            return;
        }

        let view = Self::settings_view(settings);
        if settings.controls.menu_key.pressed() {
            self.settings_return = true;
            self.prev_mouse_down = mouse_down_now;
            return;
        }
        if self.clicked(mouse, Self::back_rect(&view)) {
            self.settings_return = true;
            self.prev_mouse_down = mouse_down_now;
            return;
        }

        for i in 0..6 {
            if self.clicked(mouse, Self::rail_row_rect(&view, i)) {
                if i == 5 {
                    // account & sync is locked for the alpha; no content behind it
                    audio.play_sound("error_beep");
                    self.prev_mouse_down = mouse_down_now;
                    return;
                }
                self.settings_tab = i;
                audio.play_sound("menu_navigate");
                self.prev_mouse_down = mouse_down_now;
                return;
            }
        }

        let content_v = Self::settings_content_rect(&view);
        let cx = content_v.x + 20.0;
        let cw = (content_v.w - 40.0).max(120.0);
        let mut row_y = content_v.y + 28.0;

        match self.settings_tab {
            0 => {
                let rect = Rect::new(cx, row_y, cw, 64.0);
                if self.clicked(mouse, rect) {
                    settings.display.fullscreen = !settings.display.fullscreen;
                    self.settings_dirty = true;
                    macroquad::window::set_fullscreen(settings.display.fullscreen);
                    audio.play_sound("menu_select");
                }
                row_y += 72.0;
                let rect = Rect::new(cx, row_y, cw, 64.0);
                if self.clicked(mouse, rect) {
                    settings.display.vsync = !settings.display.vsync;
                    self.settings_dirty = true;
                    audio.play_sound("menu_select");
                }
                row_y += 72.0;
                let rect = Rect::new(cx, row_y, cw, 64.0);
                let left = Rect::new(cx + cw - 190.0, row_y + 8.0, 44.0, 48.0);
                let right = Rect::new(cx + cw - 44.0, row_y + 8.0, 44.0, 48.0);
                if self.clicked(mouse, left) {
                    settings.display.graphics_quality =
                        settings.display.graphics_quality.stepped(-1);
                    self.settings_dirty = true;
                    audio.play_sound("menu_navigate");
                }
                if self.clicked(mouse, right) {
                    settings.display.graphics_quality =
                        settings.display.graphics_quality.stepped(1);
                    self.settings_dirty = true;
                    audio.play_sound("menu_navigate");
                }
                let _ = rect;
                row_y += 72.0;
                let track = Rect::new(cx, row_y + 34.0, cw, 14.0);
                if let Some(v) = self.slider_value(mouse, track, mouse_down_now, 0.75, 1.5) {
                    if (v - settings.accessibility.ui_scale).abs() > 0.001 {
                        settings.accessibility.ui_scale = v;
                        self.settings_dirty = true;
                    }
                }
            }
            1 => {
                let sliders: [(f32, &str); 3] = [
                    (settings.audio.master_volume, "Master volume"),
                    (settings.audio.music_volume, "Music volume"),
                    (settings.audio.sfx_volume, "Effects volume"),
                ];
                for (idx, (_val, _label)) in sliders.iter().enumerate() {
                    let track = Rect::new(cx, row_y + 34.0, cw, 14.0);
                    if let Some(v) = self.slider_value(mouse, track, mouse_down_now, 0.0, 1.0) {
                        match idx {
                            0 => settings.audio.master_volume = v,
                            1 => settings.audio.music_volume = v,
                            _ => settings.audio.sfx_volume = v,
                        }
                        self.settings_dirty = true;
                        audio_changed = true;
                    }
                    row_y += 72.0;
                }
                let rect = Rect::new(cx, row_y, cw, 64.0);
                if self.clicked(mouse, rect) {
                    let mute = !settings.audio.mute;
                    settings.audio.mute = mute;
                    audio.set_mute(mute);
                    self.settings_dirty = true;
                    audio_changed = true;
                }
            }
            2 => {
                if crate::platform::is_android() {
                    let rect = Rect::new(cx, row_y, cw, 56.0);
                    if self.clicked(mouse, rect) {
                        settings.controls.touch_controls = !settings.controls.touch_controls;
                        self.settings_dirty = true;
                        audio.play_sound("menu_select");
                    }
                    row_y += 68.0;
                    let track = Rect::new(cx, row_y + 34.0, cw, 14.0);
                    if let Some(v) = self.slider_value(mouse, track, mouse_down_now, 0.8, 1.5) {
                        if (v - settings.controls.touch_button_scale).abs() > 0.001 {
                            settings.controls.touch_button_scale = v;
                            self.settings_dirty = true;
                        }
                    }
                    row_y += 78.0;
                    let track = Rect::new(cx, row_y + 34.0, cw, 14.0);
                    if let Some(v) = self.slider_value(mouse, track, mouse_down_now, 0.5, 2.0) {
                        if (v - settings.controls.touch_sensitivity).abs() > 0.001 {
                            settings.controls.touch_sensitivity = v;
                            self.settings_dirty = true;
                        }
                    }
                    row_y += 78.0;
                    let track = Rect::new(cx, row_y + 34.0, cw, 14.0);
                    if let Some(v) = self.slider_value(mouse, track, mouse_down_now, -220.0, 220.0)
                    {
                        if (v - settings.controls.touch_offset_x).abs() > 0.5 {
                            settings.controls.touch_offset_x = v;
                            self.settings_dirty = true;
                        }
                    }
                    row_y += 78.0;
                    let track = Rect::new(cx, row_y + 34.0, cw, 14.0);
                    if let Some(v) = self.slider_value(mouse, track, mouse_down_now, -220.0, 220.0)
                    {
                        if (v - settings.controls.touch_offset_y).abs() > 0.5 {
                            settings.controls.touch_offset_y = v;
                            self.settings_dirty = true;
                        }
                    }
                    row_y += 78.0;
                } else {
                    for idx in 0..4 {
                        let rect = Rect::new(cx, row_y, cw, 56.0);
                        if self.clicked(mouse, rect) {
                            self.capture_binding = Some(idx);
                            audio.play_sound("menu_select");
                            self.prev_mouse_down = mouse_down_now;
                            return;
                        }
                        row_y += 64.0;
                    }
                    let track = Rect::new(cx, row_y + 34.0, cw, 14.0);
                    if let Some(v) = self.slider_value(mouse, track, mouse_down_now, 0.25, 2.0) {
                        if (v - settings.controls.mouse_sensitivity).abs() > 0.001 {
                            settings.controls.mouse_sensitivity = v;
                            self.settings_dirty = true;
                        }
                    }
                    row_y += 80.0;
                }
                // hold-to-confirm: one stray click must not eat a save file
                let rect = Rect::new(cx, row_y, cw, 56.0);
                if rect.contains(mouse) && mouse_down_now {
                    self.reset_hold += dt;
                    if self.reset_hold >= 2.0 {
                        self.reset_requested = true;
                        self.reset_hold = 0.0;
                    }
                } else {
                    self.reset_hold = (self.reset_hold - dt * 2.0).max(0.0);
                }
            }
            3 => {
                let dy = (content_v.y + 10.0) - 132.0;
                let presets = crate::settings::ColorPalette::all();
                let cell_w = 88.0;
                let cell_h = 84.0;
                for (i, preset) in presets.iter().enumerate() {
                    let col = (i % 5) as f32;
                    let rowi = (i / 5) as f32;
                    let rect = Rect::new(
                        cx + col * (cell_w + 12.0),
                        150.0 + dy + rowi * (cell_h + 8.0),
                        cell_w,
                        54.0,
                    );
                    if self.clicked(mouse, rect) {
                        settings.set_preset(*preset);
                        self.settings_dirty = true;
                        self.hex_error = false;
                        let c = Self::active_color(settings, self.picker_secondary);
                        self.hex_text = Self::color_to_hex(c);
                        audio.play_sound("menu_select");
                        self.prev_mouse_down = mouse_down_now;
                        return;
                    }
                }
                let prim = Rect::new(cx, 330.0 + dy, 150.0, 44.0);
                let sec = Rect::new(cx + 162.0, 330.0 + dy, 150.0, 44.0);
                if self.clicked(mouse, prim) {
                    self.picker_secondary = false;
                    let c = Self::active_color(settings, false);
                    self.hex_text = Self::color_to_hex(c);
                    self.hex_error = false;
                }
                if self.clicked(mouse, sec) {
                    self.picker_secondary = true;
                    let c = Self::active_color(settings, true);
                    self.hex_text = Self::color_to_hex(c);
                    self.hex_error = false;
                }
                let picker = Rect::new(cx, 390.0, 320.0, 180.0);
                let hue_rect = Rect::new(cx, 582.0, 320.0, 20.0);
                let cur = Self::active_color(settings, self.picker_secondary);
                let (mut h, mut sat, mut val) = rgb_to_hsv(cur.r, cur.g, cur.b);
                if picker.contains(mouse) && mouse_down_now {
                    sat = ((mouse.x - picker.x) / picker.w).clamp(0.0, 1.0);
                    val = 1.0 - ((mouse.y - picker.y) / picker.h).clamp(0.0, 1.0);
                    h = self.picker_hue;
                    let c = hsv_to_rgb(h, sat, val);
                    Self::set_active_color(settings, self.picker_secondary, c);
                    self.settings_dirty = true;
                    self.hex_text = Self::color_to_hex(c);
                    self.hex_error = false;
                }
                if hue_rect.contains(mouse) && mouse_down_now {
                    h = ((mouse.x - hue_rect.x) / hue_rect.w).clamp(0.0, 1.0);
                    self.picker_hue = h;
                    let c = hsv_to_rgb(h, sat, val);
                    Self::set_active_color(settings, self.picker_secondary, c);
                    self.settings_dirty = true;
                    self.hex_text = Self::color_to_hex(c);
                    self.hex_error = false;
                }
                self.picker_hue = h;
                self.ensure_picker_texture(h);
                let hex_rect = Rect::new(cx + 340.0, 390.0 + dy, 148.0, 44.0);
                if self.clicked(mouse, hex_rect) {
                    self.hex_editing = true;
                    self.hex_text =
                        Self::color_to_hex(Self::active_color(settings, self.picker_secondary));
                    self.hex_error = false;
                }
                let reset_rect = Rect::new(904.0, 600.0, 304.0, 52.0);
                if self.clicked(mouse, reset_rect) {
                    settings.reset_colors();
                    self.settings_dirty = true;
                    self.hex_error = false;
                    let c = Self::active_color(settings, self.picker_secondary);
                    self.hex_text = Self::color_to_hex(c);
                    audio.play_sound("menu_select");
                }
            }
            4 => {
                let toggles: [(bool, &str); 6] = [
                    (settings.accessibility.reduced_motion, "Reduced motion"),
                    (settings.accessibility.screen_shake, "Screen shake"),
                    (settings.accessibility.flashing_reduction, "Reduce flashing"),
                    (settings.accessibility.high_contrast, "High contrast"),
                    (settings.accessibility.larger_text, "Larger text"),
                    (settings.accessibility.show_next_step, "Show next step"),
                ];
                for (idx, (_val, _label)) in toggles.iter().enumerate() {
                    let rect = Rect::new(cx, row_y, cw, 56.0);
                    if self.clicked(mouse, rect) {
                        match idx {
                            0 => {
                                settings.accessibility.reduced_motion =
                                    !settings.accessibility.reduced_motion
                            }
                            1 => {
                                settings.accessibility.screen_shake =
                                    !settings.accessibility.screen_shake
                            }
                            2 => {
                                settings.accessibility.flashing_reduction =
                                    !settings.accessibility.flashing_reduction
                            }
                            3 => {
                                settings.accessibility.high_contrast =
                                    !settings.accessibility.high_contrast
                            }
                            4 => {
                                settings.accessibility.larger_text =
                                    !settings.accessibility.larger_text
                            }
                            _ => {
                                settings.accessibility.show_next_step =
                                    !settings.accessibility.show_next_step
                            }
                        }
                        self.settings_dirty = true;
                        audio.play_sound("menu_select");
                    }
                    row_y += 64.0;
                }
            }
            5 => {
                // locked for 0.1.0-alpha: tab cannot be opened, nothing to handle
            }
            _ => {}
        }

        if audio_changed {
            audio.set_master_volume(settings.audio.master_volume);
            audio.set_music_volume(settings.audio.music_volume);
            audio.set_sfx_volume(settings.audio.sfx_volume);
            if self.prev_mouse_down && !mouse_down_now {
                audio.play_sound("menu_select");
            }
        }
        self.theme = Theme::from_settings(settings);
        self.prev_mouse_down = mouse_down_now;
        let _ = screen_mouse;
    }

    fn draw_toggle_row(
        &self,
        view: &View,
        row_v: Rect,
        label: &str,
        checked: bool,
        note: Option<&str>,
    ) {
        let s = view.s;
        let rect = view.rect(row_v);
        let label_color = self.theme.text_primary;
        draw_text_ex(
            label,
            rect.x,
            rect.center().y + 7.0 * s,
            TextParams {
                font: self.font("condensed"),
                font_size: (22.0 * s) as u16,
                color: label_color,
                ..Default::default()
            },
        );
        if let Some(note) = note {
            let label_w = measure_text(label, self.font("condensed"), (22.0 * s) as u16, 1.0).width;
            draw_text_ex(
                note,
                rect.x + label_w + 10.0 * s,
                rect.center().y + 7.0 * s,
                TextParams {
                    font: self.font("regular"),
                    font_size: (14.0 * s) as u16,
                    color: self.theme.text_secondary,
                    ..Default::default()
                },
            );
        }
        let toggle = Rect::new(
            rect.right() - 72.0 * s,
            rect.center().y - 18.0 * s,
            72.0 * s,
            36.0 * s,
        );
        plate(
            toggle,
            10.0 * s,
            if checked { self.theme.primary } else { INK },
            3.0 * s,
        );
        let knob_x = toggle.x + 5.0 * s + if checked { toggle.w - 31.0 * s } else { 0.0 };
        plate(
            Rect::new(knob_x, toggle.y + 5.0 * s, 26.0 * s, 26.0 * s),
            8.0 * s,
            PAPER,
            3.0 * s,
        );
    }

    fn draw_slider_row(
        &self,
        view: &View,
        label: &str,
        value_text: &str,
        track_v: Rect,
        frac: f32,
    ) {
        let s = view.s;
        let label_x = track_v.x * s;
        let label_y = (track_v.y - 12.0) * s;
        draw_text_ex(
            label,
            label_x,
            label_y,
            TextParams {
                font: self.font("condensed"),
                font_size: (20.0 * s) as u16,
                color: self.theme.text_primary,
                ..Default::default()
            },
        );
        let vt = measure_text(value_text, self.font("mono"), (16.0 * s) as u16, 1.0);
        draw_text_ex(
            value_text,
            label_x + track_v.w * s - vt.width,
            label_y,
            TextParams {
                font: self.font("mono"),
                font_size: (16.0 * s) as u16,
                color: self.theme.text_secondary,
                ..Default::default()
            },
        );
        let track = view.rect(track_v);
        plate(track, 7.0 * s, INK, 0.0);
        let fw = track.w * frac.clamp(0.0, 1.0);
        if fw > 2.0 {
            plate(
                Rect::new(track.x, track.y, fw, track.h),
                7.0 * s,
                self.theme.primary,
                0.0,
            );
        }
        let knob_x = track.x + fw - 8.0 * s;
        plate(
            Rect::new(knob_x, track.center().y - 15.0 * s, 16.0 * s, 30.0 * s),
            6.0 * s,
            PAPER,
            3.0 * s,
        );
    }

    pub fn draw_settings(&self, assets: &AssetManager, settings: &Settings) {
        let view = Self::settings_view(settings);
        let s = view.s;
        let mouse = view.mouse();
        let narrow = Self::settings_narrow(&view);

        if let Some(tex) = assets.art("bg_menu") {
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
                self.theme.background,
            );
        }
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.45),
        );

        draw_text_ex(
            "Settings",
            if narrow { 20.0 * s } else { 48.0 * s },
            if narrow { 56.0 * s } else { 78.0 * s },
            TextParams {
                font: self.font("condensed-bold"),
                font_size: ((if narrow { 44.0 } else { 56.0 }) * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        let back = Self::back_rect(&view);
        let back_hovered = back.contains(mouse);
        plate(
            view.rect(back),
            12.0 * s,
            if back_hovered { SILVER } else { INK },
            3.0 * s,
        );
        if let Some(tex) = assets.art("icon_back") {
            let d = vec2(24.0 * s, 24.0 * s);
            let bp = view.p(back.x + 14.0, back.y + 14.0);
            draw_texture_ex(
                tex,
                bp.x,
                bp.y,
                if back_hovered {
                    INK
                } else {
                    self.theme.primary
                },
                DrawTextureParams {
                    dest_size: Some(d),
                    ..Default::default()
                },
            );
        }
        let back_text_pos = view.p(back.x + 46.0, back.y + 36.0);
        draw_text_ex(
            "Back",
            back_text_pos.x,
            back_text_pos.y,
            TextParams {
                font: self.font("condensed-bold"),
                font_size: (26.0 * s) as u16,
                color: if back_hovered { INK } else { PAPER },
                ..Default::default()
            },
        );

        let tabs: [(&str, &str); 6] = [
            ("icon_display", "Display"),
            ("icon_audio", "Audio"),
            ("icon_controls", "Controls"),
            ("icon_colors", "Colors"),
            ("icon_access", "Accessibility"),
            ("icon_lock", "Account & Sync"),
        ];
        for (i, (icon, label)) in tabs.iter().enumerate() {
            let row_v = Self::rail_row_rect(&view, i);
            let rect = view.rect(row_v);
            let locked = i == 5;
            let selected = !locked && self.settings_tab == i;
            let hovered = !locked && row_v.contains(mouse);
            let fill = if locked {
                rgb(0x241D45)
            } else if selected || hovered {
                SILVER
            } else {
                INK
            };
            plate(rect, 10.0 * s, fill, 3.0 * s);
            if let Some(tex) = assets.art(icon) {
                let d = vec2(
                    (if narrow { 20.0 } else { 30.0 }) * s,
                    (if narrow { 20.0 } else { 30.0 }) * s,
                );
                draw_texture_ex(
                    tex,
                    rect.x + 10.0 * s,
                    rect.center().y - d.y / 2.0,
                    if locked {
                        self.theme.text_disabled
                    } else if selected || hovered {
                        INK
                    } else {
                        self.theme.primary
                    },
                    DrawTextureParams {
                        dest_size: Some(d),
                        ..Default::default()
                    },
                );
            }
            let label_size = if narrow { 17.0 } else { 24.0 };
            draw_text_ex(
                label,
                rect.x + (if narrow { 36.0 } else { 58.0 }) * s,
                rect.center().y + 7.0 * s,
                TextParams {
                    font: self.font("condensed-bold"),
                    font_size: (label_size * s) as u16,
                    color: if locked {
                        self.theme.text_disabled
                    } else if selected || hovered {
                        INK
                    } else {
                        PAPER
                    },
                    ..Default::default()
                },
            );
        }

        let content_v = Self::settings_content_rect(&view);
        let content = view.rect(content_v);
        plate(content, 16.0 * s, PANEL, 3.0 * s);

        let cx = content_v.x + 20.0;
        let cw = (content_v.w - 40.0).max(120.0);
        let mut row_y = content_v.y + 28.0;

        match self.settings_tab {
            0 => {
                self.draw_toggle_row(
                    &view,
                    Rect::new(cx, row_y, cw, 64.0),
                    "Fullscreen",
                    settings.display.fullscreen,
                    None,
                );
                row_y += 72.0;
                self.draw_toggle_row(
                    &view,
                    Rect::new(cx, row_y, cw, 64.0),
                    "VSync",
                    settings.display.vsync,
                    Some("(restart)"),
                );
                row_y += 72.0;
                let rect = view.rect(Rect::new(cx, row_y, cw, 64.0));
                draw_text_ex(
                    "Quality",
                    rect.x,
                    rect.center().y + 7.0 * s,
                    TextParams {
                        font: self.font("condensed"),
                        font_size: (22.0 * s) as u16,
                        color: self.theme.text_primary,
                        ..Default::default()
                    },
                );
                let left = Rect::new(cx + cw - 190.0, row_y + 8.0, 44.0, 48.0);
                let mid = Rect::new(cx + cw - 146.0, row_y + 8.0, 102.0, 48.0);
                let right = Rect::new(cx + cw - 44.0, row_y + 8.0, 44.0, 48.0);
                for (r, t) in [(left, "<"), (right, ">")] {
                    let rr = view.rect(r);
                    let hov = r.contains(mouse);
                    plate(rr, 10.0 * s, if hov { SILVER } else { INK }, 3.0 * s);
                    let d = measure_text(t, self.font("condensed-bold"), (26.0 * s) as u16, 1.0);
                    draw_text_ex(
                        t,
                        rr.center().x - d.width / 2.0,
                        rr.center().y + 9.0 * s,
                        TextParams {
                            font: self.font("condensed-bold"),
                            font_size: (26.0 * s) as u16,
                            color: if hov { INK } else { PAPER },
                            ..Default::default()
                        },
                    );
                }
                let mr = view.rect(mid);
                plate(mr, 10.0 * s, INK, 3.0 * s);
                let qname = settings.display.graphics_quality.name();
                let d = measure_text(qname, self.font("condensed-bold"), (22.0 * s) as u16, 1.0);
                draw_text_ex(
                    qname,
                    mr.center().x - d.width / 2.0,
                    mr.center().y + 8.0 * s,
                    TextParams {
                        font: self.font("condensed-bold"),
                        font_size: (22.0 * s) as u16,
                        color: PAPER,
                        ..Default::default()
                    },
                );
                row_y += 72.0;
                let frac = ((settings.accessibility.ui_scale - 0.75) / 0.75).clamp(0.0, 1.0);
                self.draw_slider_row(
                    &view,
                    "UI scale",
                    &format!("{:.0}%", settings.accessibility.ui_scale * 100.0),
                    Rect::new(cx, row_y + 34.0, cw, 14.0),
                    frac,
                );
            }
            1 => {
                let audio_rows: [(f32, &str); 3] = [
                    (settings.audio.master_volume, "Master volume"),
                    (settings.audio.music_volume, "Music volume"),
                    (settings.audio.sfx_volume, "Effects volume"),
                ];
                for (val, label) in audio_rows {
                    self.draw_slider_row(
                        &view,
                        label,
                        &format!("{:.0}%", val * 100.0),
                        Rect::new(cx, row_y + 34.0, cw, 14.0),
                        val,
                    );
                    row_y += 72.0;
                }
                self.draw_toggle_row(
                    &view,
                    Rect::new(cx, row_y, cw, 64.0),
                    "Mute",
                    settings.audio.mute,
                    None,
                );
            }
            2 => {
                if crate::platform::is_android() {
                    self.draw_toggle_row(
                        &view,
                        Rect::new(cx, row_y, cw, 56.0),
                        "Touch controls",
                        settings.controls.touch_controls,
                        None,
                    );
                    row_y += 68.0;
                    let frac = ((settings.controls.touch_button_scale - 0.8) / 0.7).clamp(0.0, 1.0);
                    self.draw_slider_row(
                        &view,
                        "Button size",
                        &format!("{:.0}%", settings.controls.touch_button_scale * 100.0),
                        Rect::new(cx, row_y + 34.0, cw, 14.0),
                        frac,
                    );
                    row_y += 78.0;
                    let frac = ((settings.controls.touch_sensitivity - 0.5) / 1.5).clamp(0.0, 1.0);
                    self.draw_slider_row(
                        &view,
                        "Touch sensitivity",
                        &format!("x{:.2}", settings.controls.touch_sensitivity),
                        Rect::new(cx, row_y + 34.0, cw, 14.0),
                        frac,
                    );
                    row_y += 78.0;
                    let frac = ((settings.controls.touch_offset_x + 220.0) / 440.0).clamp(0.0, 1.0);
                    self.draw_slider_row(
                        &view,
                        "Button position X",
                        &format!("{:+.0}", settings.controls.touch_offset_x),
                        Rect::new(cx, row_y + 34.0, cw, 14.0),
                        frac,
                    );
                    row_y += 78.0;
                    let frac = ((settings.controls.touch_offset_y + 220.0) / 440.0).clamp(0.0, 1.0);
                    self.draw_slider_row(
                        &view,
                        "Button position Y",
                        &format!("{:+.0}", settings.controls.touch_offset_y),
                        Rect::new(cx, row_y + 34.0, cw, 14.0),
                        frac,
                    );
                    row_y += 78.0;
                } else {
                    let labels = ["Throw", "Charge", "Pause", "Back"];
                    for idx in 0..4 {
                        let rect_v = Rect::new(cx, row_y, cw, 56.0);
                        let rect = view.rect(rect_v);
                        let capturing = self.capture_binding == Some(idx);
                        let hovered = rect_v.contains(mouse);
                        plate(
                            rect,
                            10.0 * s,
                            if capturing || hovered { SILVER } else { INK },
                            3.0 * s,
                        );
                        let tc = if capturing || hovered { INK } else { PAPER };
                        draw_text_ex(
                            labels[idx],
                            rect.x + 16.0 * s,
                            rect.center().y + 7.0 * s,
                            TextParams {
                                font: self.font("condensed"),
                                font_size: (22.0 * s) as u16,
                                color: tc,
                                ..Default::default()
                            },
                        );
                        let desc = if capturing {
                            "Press a key, Esc cancels".to_string()
                        } else {
                            Self::binding_desc(Self::binding_ref(settings, idx))
                        };
                        let dd = measure_text(&desc, self.font("mono"), (16.0 * s) as u16, 1.0);
                        draw_text_ex(
                            &desc,
                            rect.right() - 16.0 * s - dd.width,
                            rect.center().y + 6.0 * s,
                            TextParams {
                                font: self.font("mono"),
                                font_size: (16.0 * s) as u16,
                                color: tc,
                                ..Default::default()
                            },
                        );
                        row_y += 64.0;
                    }
                    let frac =
                        ((settings.controls.mouse_sensitivity - 0.25) / 1.75).clamp(0.0, 1.0);
                    self.draw_slider_row(
                        &view,
                        "Mouse sensitivity",
                        &format!("x{:.2}", settings.controls.mouse_sensitivity),
                        Rect::new(cx, row_y + 34.0, cw, 14.0),
                        frac,
                    );
                    row_y += 80.0;
                }
                let rect = view.rect(Rect::new(cx, row_y, cw, 56.0));
                plate(rect, 12.0 * s, INK, 3.0 * s);
                let frac = (self.reset_hold / 2.0).clamp(0.0, 1.0);
                if frac > 0.01 {
                    plate(
                        Rect::new(rect.x, rect.y, rect.w * frac, rect.h),
                        12.0 * s,
                        rgb(0xFF6B6B),
                        0.0,
                    );
                }
                let label = "Hold to reset progress";
                let d = measure_text(label, self.font("condensed-bold"), (22.0 * s) as u16, 1.0);
                draw_text_ex(
                    label,
                    rect.center().x - d.width / 2.0,
                    rect.center().y + 8.0 * s,
                    TextParams {
                        font: self.font("condensed-bold"),
                        font_size: (22.0 * s) as u16,
                        color: PAPER,
                        ..Default::default()
                    },
                );
            }
            3 => {
                self.draw_colors_tab(assets, &view, settings);
            }
            4 => {
                let rows: [(bool, &str); 6] = [
                    (settings.accessibility.reduced_motion, "Reduced motion"),
                    (settings.accessibility.screen_shake, "Screen shake"),
                    (settings.accessibility.flashing_reduction, "Reduce flashing"),
                    (settings.accessibility.high_contrast, "High contrast"),
                    (settings.accessibility.larger_text, "Larger text"),
                    (settings.accessibility.show_next_step, "Show next step"),
                ];
                for (val, label) in rows {
                    self.draw_toggle_row(&view, Rect::new(cx, row_y, cw, 56.0), label, val, None);
                    row_y += 64.0;
                }
            }
            5 => {
                self.draw_account_sync_tab(assets, &view, cx, cw, row_y);
            }
            _ => {}
        }
    }

    pub fn take_sync_action(&mut self) -> Option<SyncAction> {
        self.sync_action.take()
    }

    fn draw_account_sync_tab(
        &self,
        assets: &AssetManager,
        view: &View,
        cx: f32,
        cw: f32,
        row_y: f32,
    ) {
        // locked for alpha. nothing behind this tab, on purpose.
        let s = view.s;
        let cxp = cx + cw / 2.0;
        if let Some(tex) = assets.art("icon_lock") {
            let d = vec2(72.0 * s, 72.0 * s);
            let p = view.p(cxp, row_y + 90.0);
            draw_texture_ex(
                tex,
                p.x - d.x / 2.0,
                p.y - d.y / 2.0,
                self.theme.text_disabled,
                DrawTextureParams {
                    dest_size: Some(d),
                    ..Default::default()
                },
            );
        }
        let title = "ACCOUNT & SYNC";
        let td = measure_text(title, self.font("condensed-bold"), (26.0 * s) as u16, 1.0);
        let tp = view.p(cxp - td.width / (2.0 * s), row_y + 150.0);
        draw_text_ex(
            title,
            tp.x,
            tp.y,
            TextParams {
                font: self.font("condensed-bold"),
                font_size: (26.0 * s) as u16,
                color: self.theme.text_disabled,
                ..Default::default()
            },
        );
        let msg = "Will be released in future updates!";
        let md = measure_text(msg, self.font("regular"), (18.0 * s) as u16, 1.0);
        let mp = view.p(cxp - md.width / (2.0 * s), row_y + 186.0);
        draw_text_ex(
            msg,
            mp.x,
            mp.y,
            TextParams {
                font: self.font("regular"),
                font_size: (18.0 * s) as u16,
                color: self.theme.text_secondary,
                ..Default::default()
            },
        );
    }

    fn draw_colors_tab(&self, assets: &AssetManager, view: &View, settings: &Settings) {
        let s = view.s;
        let mouse = view.mouse();
        let content_v = Self::settings_content_rect(view);
        let cx = content_v.x + 20.0;
        let y0 = content_v.y + 10.0;
        let dy = y0 - 132.0;

        draw_text_ex(
            "Preset",
            cx * s,
            (132.0 + dy) * s,
            TextParams {
                font: self.font("condensed-bold"),
                font_size: (22.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        let presets = crate::settings::ColorPalette::all();
        for (i, preset) in presets.iter().enumerate() {
            let col = (i % 5) as f32;
            let rowi = (i / 5) as f32;
            let tile_v = Rect::new(cx + col * 100.0, 150.0 + dy + rowi * 92.0, 88.0, 54.0);
            let tile = view.rect(tile_v);
            let (prim, sec) = if *preset == crate::settings::ColorPalette::Custom {
                (
                    settings.colors.custom.primary.clone().into(),
                    settings.colors.custom.secondary.clone().into(),
                )
            } else {
                preset.colors()
            };
            plate(tile, 8.0 * s, prim, 0.0);
            draw_triangle(
                vec2(tile.x, tile.bottom()),
                vec2(tile.right(), tile.bottom()),
                vec2(tile.right(), tile.y),
                sec,
            );
            if settings.colors.preset == *preset {
                plate_colored(
                    tile,
                    8.0 * s,
                    Color::new(0.0, 0.0, 0.0, 0.0),
                    3.0 * s,
                    PAPER,
                );
            }
            let label = preset.name();
            let d = measure_text(label, self.font("condensed"), (16.0 * s) as u16, 1.0);
            draw_text_ex(
                label,
                tile.center().x - d.width / 2.0,
                tile.bottom() + 18.0 * s,
                TextParams {
                    font: self.font("condensed"),
                    font_size: (16.0 * s) as u16,
                    color: if settings.colors.preset == *preset {
                        PAPER
                    } else {
                        self.theme.text_secondary
                    },
                    ..Default::default()
                },
            );
            let _ = mouse;
        }

        draw_text_ex(
            "Editing",
            cx * s,
            (362.0 + dy) * s,
            TextParams {
                font: self.font("condensed-bold"),
                font_size: (20.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        for (i, label) in ["Primary", "Secondary"].iter().enumerate() {
            let r_v = Rect::new(cx + 90.0 + i as f32 * 162.0, 330.0 + dy, 150.0, 44.0);
            let selected = self.picker_secondary == (i == 1);
            let rect = view.rect(r_v);
            plate(rect, 10.0 * s, if selected { SILVER } else { INK }, 3.0 * s);
            let d = measure_text(label, self.font("condensed-bold"), (20.0 * s) as u16, 1.0);
            draw_text_ex(
                label,
                rect.center().x - d.width / 2.0,
                rect.center().y + 7.0 * s,
                TextParams {
                    font: self.font("condensed-bold"),
                    font_size: (20.0 * s) as u16,
                    color: if selected { INK } else { PAPER },
                    ..Default::default()
                },
            );
        }

        let picker_v = Rect::new(cx, 390.0 + dy, 320.0, 180.0);
        let picker = view.rect(picker_v);
        let cur = Self::active_color(settings, self.picker_secondary);
        let (hue, sat, val) = rgb_to_hsv(cur.r, cur.g, cur.b);
        if let Some(tex) = &self.picker_texture {
            draw_texture_ex(
                tex,
                picker.x,
                picker.y,
                Color::new(1.0, 1.0, 1.0, 1.0),
                DrawTextureParams {
                    dest_size: Some(vec2(picker.w, picker.h)),
                    ..Default::default()
                },
            );
        } else {
            plate(picker, 8.0 * s, cur, 0.0);
        }
        plate_colored(
            picker,
            8.0 * s,
            Color::new(0.0, 0.0, 0.0, 0.0),
            3.0 * s,
            INK,
        );
        let cxp = picker.x + sat * picker.w;
        let cyp = picker.y + (1.0 - val) * picker.h;
        draw_circle_lines(cxp, cyp, 9.0 * s, 3.0 * s, PAPER);
        draw_circle_lines(cxp, cyp, 9.0 * s, 1.0 * s, INK);

        let hue_rect = view.rect(Rect::new(cx, 582.0 + dy, 320.0, 20.0));
        for i in 0..64 {
            let c = hsv_to_rgb(i as f32 / 64.0, 1.0, 1.0);
            draw_rectangle(
                hue_rect.x + i as f32 * hue_rect.w / 64.0,
                hue_rect.y,
                hue_rect.w / 64.0 + 1.0,
                hue_rect.h,
                c,
            );
        }
        plate_colored(
            hue_rect,
            6.0 * s,
            Color::new(0.0, 0.0, 0.0, 0.0),
            3.0 * s,
            INK,
        );
        let hx = hue_rect.x + hue * hue_rect.w;
        draw_rectangle(
            hx - 2.0 * s,
            hue_rect.y - 3.0 * s,
            4.0 * s,
            hue_rect.h + 6.0 * s,
            PAPER,
        );

        let hex_rect = view.rect(Rect::new(cx + 340.0, 390.0 + dy, 148.0, 44.0));
        plate_colored(
            hex_rect,
            10.0 * s,
            INK,
            if self.hex_editing { 3.0 * s } else { 3.0 * s },
            if self.hex_editing {
                self.theme.primary
            } else {
                INK
            },
        );
        draw_text_ex(
            "Hex",
            hex_rect.x,
            hex_rect.y - 10.0 * s,
            TextParams {
                font: self.font("condensed"),
                font_size: (18.0 * s) as u16,
                color: self.theme.text_secondary,
                ..Default::default()
            },
        );
        let hex_display = if self.hex_editing {
            self.hex_text.clone()
        } else {
            Self::color_to_hex(cur)
        };
        draw_text_ex(
            &hex_display,
            hex_rect.x + 12.0 * s,
            hex_rect.center().y + 6.0 * s,
            TextParams {
                font: self.font("mono"),
                font_size: (18.0 * s) as u16,
                color: PAPER,
                ..Default::default()
            },
        );
        if self.hex_error {
            draw_text_ex(
                "Use 6 hex digits",
                hex_rect.x,
                hex_rect.bottom() + 20.0 * s,
                TextParams {
                    font: self.font("regular"),
                    font_size: (14.0 * s) as u16,
                    color: ERROR,
                    ..Default::default()
                },
            );
        }
        let chip = view.rect(Rect::new(cx + 340.0, 470.0 + dy, 148.0, 84.0));
        plate(chip, 10.0 * s, cur, 3.0 * s);

        let ratio = contrast_ratio(cur, PANEL);
        let (note, note_col) = if ratio >= 3.0 {
            ("Contrast OK", SUCCESS)
        } else {
            ("Low contrast on panels", WARNING)
        };
        let note_y = chip.bottom() + 24.0 * s;
        if ratio < 3.0 {
            if let Some(tex) = assets.art("icon_warn") {
                let d = vec2(18.0 * s, 18.0 * s);
                draw_texture_ex(
                    tex,
                    chip.x,
                    note_y - 14.0 * s,
                    note_col,
                    DrawTextureParams {
                        dest_size: Some(d),
                        ..Default::default()
                    },
                );
            }
            draw_text_ex(
                note,
                chip.x + 24.0 * s,
                note_y,
                TextParams {
                    font: self.font("regular"),
                    font_size: (15.0 * s) as u16,
                    color: note_col,
                    ..Default::default()
                },
            );
        } else {
            draw_text_ex(
                note,
                chip.x,
                note_y,
                TextParams {
                    font: self.font("regular"),
                    font_size: (15.0 * s) as u16,
                    color: note_col,
                    ..Default::default()
                },
            );
        }
    }

    pub fn should_return_from_settings(&self) -> bool {
        self.settings_return
    }

    pub fn reset_settings_screen(&mut self) {
        if self.settings_tab == 5 {
            self.settings_tab = 0;
        }
        self.settings_return = false;
        self.settings_dirty = false;
        self.reset_requested = false;
        self.capture_binding = None;
        self.reset_hold = 0.0;
        self.hex_editing = false;
        self.hex_error = false;
        self.slider_dragging = None;
    }

    pub fn take_settings_dirty(&mut self) -> bool {
        let was = self.settings_dirty;
        self.settings_dirty = false;
        was
    }

    pub fn take_reset_requested(&mut self) -> bool {
        let was = self.reset_requested;
        self.reset_requested = false;
        was
    }

    pub fn update_credits(&mut self, _dt: f32) -> bool {
        // really any key. yes, that one too.
        // but not keys keys keys o algo o algo
        !get_keys_pressed().is_empty() || is_mouse_button_released(MouseButton::Left)
    }

    pub fn draw_credits(&self, assets: &AssetManager) {
        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);

        // section headers (titles) + body lines
        struct Section {
            title: &'static str,
            body: Vec<&'static str>,
        }
        let sections = [
            Section {
                title: "CREATED BY",
                body: vec!["hakuu", "Made with love, caffeine and not with a DELL."],
            },
            Section {
                title: "SPECIAL THANKS",
                body: vec![
                    "Gretagen",
                    "For the distro, inspiration and excessive Dell trauma.",
                    "The HaliadeSYS contributors",
                    "The chmod +x larp community",
                ],
            },
            Section {
                title: "BUILT WITH",
                body: vec!["Rust", "Macroquad", "A questionable amount of debugging"],
            },
            Section {
                title: "A SPECIAL MESSAGE",
                body: vec![
                    "If it works, don't touch it.",
                    "If it doesn't, throw it. (especially if it's a dell)",
                    "No Dells were intentionally treated well.",
                    "Some were not so lucky.",
                    "(Love y'all <3)",
                ],
            },
        ];

        // scale for high-dpi/mobile so text stays readable
        let fit = ((screen_height() - 120.0) / 700.0).clamp(0.7, 2.4);
        let header_lines = ["DELL THROWER 2", "THE DELLENING"];
        let header_h = 84.0 * fit;
        let header_top = ((screen_height() - 700.0 * fit) / 2.0 - 8.0 * fit).max(12.0 * fit);

        for (i, line) in header_lines.iter().enumerate() {
            let size = ((if i == 0 { 44.0 } else { 30.0 }) * fit) as u16;
            let color = if i == 0 {
                self.theme.primary
            } else {
                self.theme.text_secondary
            };
            let dims = measure_text(line, self.font("condensed-bold"), size, 1.0);
            draw_text_ex(
                line,
                center.x - dims.width / 2.0,
                header_top + i as f32 * 42.0 * fit,
                TextParams {
                    font: self.font("condensed-bold"),
                    font_size: size,
                    color,
                    ..Default::default()
                },
            );
        }

        // render sections centered, with spacing
        let mut y = header_top + header_h + 16.0 * fit;
        for sec in &sections {
            // section title
            let title_size = (21.0 * fit) as u16;
            let td = measure_text(sec.title, self.font("condensed-bold"), title_size, 1.0);
            draw_text_ex(
                sec.title,
                center.x - td.width / 2.0,
                y,
                TextParams {
                    font: self.font("condensed-bold"),
                    font_size: title_size,
                    color: self.theme.primary,
                    ..Default::default()
                },
            );
            y += 30.0 * fit;
            // body lines
            for line in &sec.body {
                let ld = measure_text(line, self.font("regular"), (16.0 * fit) as u16, 1.0);
                draw_text_ex(
                    line,
                    center.x - ld.width / 2.0,
                    y,
                    TextParams {
                        font: self.font("regular"),
                        font_size: (16.0 * fit) as u16,
                        color: self.theme.text_secondary,
                        ..Default::default()
                    },
                );
                y += 23.0 * fit;
            }
            y += 10.0 * fit;
        }

        // footer
        let footer = "Thanks for playing. Now go repair something.";
        let fd = measure_text(footer, self.font("regular"), 17, 1.0);
        draw_text_ex(
            footer,
            center.x - fd.width / 2.0,
            y + 10.0,
            TextParams {
                font: self.font("regular"),
                font_size: 17,
                color: self.theme.success,
                ..Default::default()
            },
        );

        if let Some(tex) = assets.art("visnux") {
            let ew = 220.0;
            let eh = ew * (tex.height() as f32 / tex.width() as f32);
            draw_texture_ex(
                tex,
                center.x - ew / 2.0,
                screen_height() - eh - 24.0,
                Color::new(1.0, 1.0, 1.0, 0.07),
                DrawTextureParams {
                    dest_size: Some(vec2(ew, eh)),
                    ..Default::default()
                },
            );
        }

        // return hint
        let hint = "press any key to go back to throwing dells";
        let hd = measure_text(hint, self.font("condensed-bold"), 16, 1.0);
        draw_text_ex(
            hint,
            center.x - hd.width / 2.0,
            screen_height() - 48.0,
            TextParams {
                font: self.font("condensed-bold"),
                font_size: 16,
                color: self.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    pub fn show_tooltip(&mut self, text: &str, pos: Vec2) {
        self.tooltips.push(Tooltip {
            text: text.to_string(),
            pos,
            timer: 3.0,
        });
    }

    pub fn draw_tooltips(&self) {
        for tooltip in &self.tooltips {
            let dims = measure_text(&tooltip.text, Some(&self.font_regular), 14, 1.0);
            let pad = 8.0;
            let bg_rect = Rect::new(
                tooltip.pos.x - pad,
                tooltip.pos.y - pad,
                dims.width + pad * 2.0,
                dims.height + pad * 2.0,
            );
            draw_rectangle_rounded(bg_rect, 0.2, 6, self.theme.surface_elevated);
            draw_rectangle_rounded_lines(bg_rect, 0.2, 6, 1.0, self.theme.border);
            draw_text_ex(
                &tooltip.text,
                tooltip.pos.x,
                tooltip.pos.y + dims.height,
                TextParams {
                    font: Some(&self.font_regular),
                    font_size: 14,
                    color: self.theme.text_primary,
                    ..Default::default()
                },
            );
        }
    }

    pub fn trigger_screen_shake(&mut self, intensity: f32) {
        self.screen_shake_timer = intensity.max(self.screen_shake_timer);
    }

    pub fn get_screen_shake_offset(&self) -> Vec2 {
        if self.screen_shake > 0.0 {
            Vec2::new(
                (rand::gen_range(-1.0, 1.0) * self.screen_shake) as f32,
                (rand::gen_range(-1.0, 1.0) * self.screen_shake) as f32,
            )
        } else {
            Vec2::ZERO
        }
    }

    pub fn font(&self, name: &str) -> Option<&Font> {
        self.fonts.get(name)
    }
}

fn chamfer_for(rect: Rect, roundness: f32) -> f32 {
    (rect.w.min(rect.h) * roundness).clamp(0.0, rect.w.min(rect.h) / 2.0)
}

pub fn draw_rectangle_rounded(rect: Rect, roundness: f32, _segments: u32, color: Color) {
    plate(rect, chamfer_for(rect, roundness), color, 0.0);
}

pub fn draw_rectangle_rounded_lines(
    rect: Rect,
    roundness: f32,
    _segments: u32,
    thickness: f32,
    color: Color,
) {
    plate_colored(
        rect,
        chamfer_for(rect, roundness),
        Color::new(0.0, 0.0, 0.0, 0.0),
        thickness,
        color,
    );
}
