use crate::save::Saveable;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Settings {
    pub display: DisplaySettings,
    pub audio: AudioSettings,
    pub controls: ControlSettings,
    pub colors: ColorSettings,
    pub accessibility: AccessibilitySettings,
    #[serde(default)]
    pub sync: SyncSettings,
}

// who this device is. the token lives in its own private file (crate::sync);
// this settings file gets shown and exported casually, keep secrets out.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SyncSettings {
    #[serde(default = "default_server_url")]
    pub server_url: String,
    #[serde(default = "default_device_id")]
    pub device_id: String,
    #[serde(default)]
    pub device_name: String,
}

fn default_server_url() -> String {
    std::env::var("DELL_THROWER_SYNC_URL").unwrap_or_default()
}

fn default_device_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self {
            server_url: default_server_url(),
            device_id: default_device_id(),
            device_name: format!("{} device", std::env::consts::OS),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DisplaySettings {
    pub fullscreen: bool,
    pub vsync: bool,
    pub resolution: Option<(u32, u32)>,
    pub graphics_quality: GraphicsQuality,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum GraphicsQuality {
    Low,
    Medium,
    High,
    Ultra,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AudioSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub mute: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ControlSettings {
    pub throw_key: KeyBinding,
    pub charge_key: KeyBinding,
    pub menu_key: KeyBinding,
    pub pause_key: KeyBinding,
    pub mouse_sensitivity: f32,
    #[serde(default = "default_true")]
    pub touch_controls: bool,
    #[serde(default = "default_one")]
    pub touch_sensitivity: f32,
    #[serde(default = "default_one")]
    pub touch_button_scale: f32,
    #[serde(default)]
    pub touch_offset_x: f32,
    #[serde(default)]
    pub touch_offset_y: f32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct KeyBinding {
    pub key: Option<String>,
    pub mouse_button: Option<String>,
}

impl KeyBinding {
    pub fn key_code(&self) -> Option<KeyCode> {
        match self.key.as_deref() {
            Some("Space") => Some(KeyCode::Space),
            Some("Apostrophe") => Some(KeyCode::Apostrophe),
            Some("Comma") => Some(KeyCode::Comma),
            Some("Minus") => Some(KeyCode::Minus),
            Some("Period") => Some(KeyCode::Period),
            Some("Slash") => Some(KeyCode::Slash),
            Some("Key0") => Some(KeyCode::Key0),
            Some("Key1") => Some(KeyCode::Key1),
            Some("Key2") => Some(KeyCode::Key2),
            Some("Key3") => Some(KeyCode::Key3),
            Some("Key4") => Some(KeyCode::Key4),
            Some("Key5") => Some(KeyCode::Key5),
            Some("Key6") => Some(KeyCode::Key6),
            Some("Key7") => Some(KeyCode::Key7),
            Some("Key8") => Some(KeyCode::Key8),
            Some("Key9") => Some(KeyCode::Key9),
            Some("Semicolon") => Some(KeyCode::Semicolon),
            Some("Equal") => Some(KeyCode::Equal),
            Some("A") => Some(KeyCode::A),
            Some("B") => Some(KeyCode::B),
            Some("C") => Some(KeyCode::C),
            Some("D") => Some(KeyCode::D),
            Some("E") => Some(KeyCode::E),
            Some("F") => Some(KeyCode::F),
            Some("G") => Some(KeyCode::G),
            Some("H") => Some(KeyCode::H),
            Some("I") => Some(KeyCode::I),
            Some("J") => Some(KeyCode::J),
            Some("K") => Some(KeyCode::K),
            Some("L") => Some(KeyCode::L),
            Some("M") => Some(KeyCode::M),
            Some("N") => Some(KeyCode::N),
            Some("O") => Some(KeyCode::O),
            Some("P") => Some(KeyCode::P),
            Some("Q") => Some(KeyCode::Q),
            Some("R") => Some(KeyCode::R),
            Some("S") => Some(KeyCode::S),
            Some("T") => Some(KeyCode::T),
            Some("U") => Some(KeyCode::U),
            Some("V") => Some(KeyCode::V),
            Some("W") => Some(KeyCode::W),
            Some("X") => Some(KeyCode::X),
            Some("Y") => Some(KeyCode::Y),
            Some("Z") => Some(KeyCode::Z),
            Some("LeftBracket") => Some(KeyCode::LeftBracket),
            Some("Backslash") => Some(KeyCode::Backslash),
            Some("RightBracket") => Some(KeyCode::RightBracket),
            Some("GraveAccent") => Some(KeyCode::GraveAccent),
            Some("World1") => Some(KeyCode::World1),
            Some("World2") => Some(KeyCode::World2),
            Some("Escape") => Some(KeyCode::Escape),
            Some("Enter") => Some(KeyCode::Enter),
            Some("Tab") => Some(KeyCode::Tab),
            Some("Backspace") => Some(KeyCode::Backspace),
            Some("Insert") => Some(KeyCode::Insert),
            Some("Delete") => Some(KeyCode::Delete),
            Some("Right") => Some(KeyCode::Right),
            Some("Left") => Some(KeyCode::Left),
            Some("Down") => Some(KeyCode::Down),
            Some("Up") => Some(KeyCode::Up),
            Some("PageUp") => Some(KeyCode::PageUp),
            Some("PageDown") => Some(KeyCode::PageDown),
            Some("Home") => Some(KeyCode::Home),
            Some("End") => Some(KeyCode::End),
            Some("CapsLock") => Some(KeyCode::CapsLock),
            Some("ScrollLock") => Some(KeyCode::ScrollLock),
            Some("NumLock") => Some(KeyCode::NumLock),
            Some("PrintScreen") => Some(KeyCode::PrintScreen),
            Some("Pause") => Some(KeyCode::Pause),
            Some("F1") => Some(KeyCode::F1),
            Some("F2") => Some(KeyCode::F2),
            Some("F3") => Some(KeyCode::F3),
            Some("F4") => Some(KeyCode::F4),
            Some("F5") => Some(KeyCode::F5),
            Some("F6") => Some(KeyCode::F6),
            Some("F7") => Some(KeyCode::F7),
            Some("F8") => Some(KeyCode::F8),
            Some("F9") => Some(KeyCode::F9),
            Some("F10") => Some(KeyCode::F10),
            Some("F11") => Some(KeyCode::F11),
            Some("F12") => Some(KeyCode::F12),
            Some("F13") => Some(KeyCode::F13),
            Some("F14") => Some(KeyCode::F14),
            Some("F15") => Some(KeyCode::F15),
            Some("F16") => Some(KeyCode::F16),
            Some("F17") => Some(KeyCode::F17),
            Some("F18") => Some(KeyCode::F18),
            Some("F19") => Some(KeyCode::F19),
            Some("F20") => Some(KeyCode::F20),
            Some("F21") => Some(KeyCode::F21),
            Some("F22") => Some(KeyCode::F22),
            Some("F23") => Some(KeyCode::F23),
            Some("F24") => Some(KeyCode::F24),
            Some("F25") => Some(KeyCode::F25),
            Some("Kp0") => Some(KeyCode::Kp0),
            Some("Kp1") => Some(KeyCode::Kp1),
            Some("Kp2") => Some(KeyCode::Kp2),
            Some("Kp3") => Some(KeyCode::Kp3),
            Some("Kp4") => Some(KeyCode::Kp4),
            Some("Kp5") => Some(KeyCode::Kp5),
            Some("Kp6") => Some(KeyCode::Kp6),
            Some("Kp7") => Some(KeyCode::Kp7),
            Some("Kp8") => Some(KeyCode::Kp8),
            Some("Kp9") => Some(KeyCode::Kp9),
            Some("KpDecimal") => Some(KeyCode::KpDecimal),
            Some("KpDivide") => Some(KeyCode::KpDivide),
            Some("KpMultiply") => Some(KeyCode::KpMultiply),
            Some("KpSubtract") => Some(KeyCode::KpSubtract),
            Some("KpAdd") => Some(KeyCode::KpAdd),
            Some("KpEnter") => Some(KeyCode::KpEnter),
            Some("KpEqual") => Some(KeyCode::KpEqual),
            Some("LeftShift") => Some(KeyCode::LeftShift),
            Some("LeftControl") => Some(KeyCode::LeftControl),
            Some("LeftAlt") => Some(KeyCode::LeftAlt),
            Some("LeftSuper") => Some(KeyCode::LeftSuper),
            Some("RightShift") => Some(KeyCode::RightShift),
            Some("RightControl") => Some(KeyCode::RightControl),
            Some("RightAlt") => Some(KeyCode::RightAlt),
            Some("RightSuper") => Some(KeyCode::RightSuper),
            Some("Menu") => Some(KeyCode::Menu),
            Some("Back") => Some(KeyCode::Back),
            Some("Unknown") => Some(KeyCode::Unknown),
            _ => None,
        }
    }

    pub fn mouse_button(&self) -> Option<MouseButton> {
        match self.mouse_button.as_deref() {
            Some("Left") => Some(MouseButton::Left),
            Some("Middle") => Some(MouseButton::Middle),
            Some("Right") => Some(MouseButton::Right),
            _ => None,
        }
    }

    pub fn down(&self) -> bool {
        self.key_code().is_some_and(is_key_down)
            || self.mouse_button().is_some_and(is_mouse_button_down)
    }

    pub fn pressed(&self) -> bool {
        // consume-once per frame: one physical press yields exactly one action,
        // no matter how many screens poll it or how transitions shuffle states mid-frame
        self.key_code().is_some_and(claim_key_edge)
            || self.mouse_button().is_some_and(claim_mouse_edge)
    }

    pub fn released(&self) -> bool {
        self.key_code().is_some_and(is_key_released)
            || self.mouse_button().is_some_and(is_mouse_button_released)
    }
}

// one physical press must produce exactly one action per frame, even when a state
// transition lets a second screen poll the same edge later in that frame
struct EdgeLatch<T: Eq + std::hash::Hash + Copy> {
    frame: u64,
    consumed: HashSet<T>,
}

impl<T: Eq + std::hash::Hash + Copy> Default for EdgeLatch<T> {
    fn default() -> Self {
        Self {
            frame: u64::MAX,
            consumed: HashSet::new(),
        }
    }
}

impl<T: Eq + std::hash::Hash + Copy> EdgeLatch<T> {
    fn claim(&mut self, frame: u64, item: T, edge_now: bool) -> bool {
        if frame != self.frame {
            self.frame = frame;
            self.consumed.clear();
        }
        edge_now && self.consumed.insert(item)
    }
}

thread_local! {
    static FRAME_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static KEY_LATCH: RefCell<EdgeLatch<KeyCode>> = RefCell::new(EdgeLatch::default());
    static MOUSE_LATCH: RefCell<EdgeLatch<MouseButton>> = RefCell::new(EdgeLatch::default());
}

thread_local! {
    static TOUCH_SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn touch_seen() -> bool {
    TOUCH_SEEN.with(|t| t.get()) || cfg!(target_os = "android")
}

// touch controls appear once real fingers showed up (always on android),
// unless the player switched them off
pub fn touch_ui_active(settings: &Settings) -> bool {
    settings.controls.touch_controls && touch_seen()
}

// called once per game-loop iteration, before any screen polls input
pub fn begin_input_frame() {
    FRAME_ID.with(|f| f.set(f.get() + 1));
    if !touches().is_empty() {
        TOUCH_SEEN.with(|t| t.set(true));
    }
}

fn claim_key_edge(code: KeyCode) -> bool {
    let frame = FRAME_ID.with(|f| f.get());
    KEY_LATCH.with(|l| l.borrow_mut().claim(frame, code, is_key_pressed(code)))
}

fn claim_mouse_edge(button: MouseButton) -> bool {
    let frame = FRAME_ID.with(|f| f.get());
    MOUSE_LATCH.with(|l| {
        l.borrow_mut()
            .claim(frame, button, is_mouse_button_pressed(button))
    })
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ColorSettings {
    pub preset: ColorPalette,
    pub custom: CustomColors,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ColorPalette {
    Haliade,
    Cyan,
    Purple,
    Red,
    Orange,
    Green,
    Blue,
    Rose,
    Amber,
    Custom,
}

impl ColorPalette {
    pub fn all() -> &'static [ColorPalette] {
        &[
            ColorPalette::Haliade,
            ColorPalette::Cyan,
            ColorPalette::Purple,
            ColorPalette::Red,
            ColorPalette::Orange,
            ColorPalette::Green,
            ColorPalette::Blue,
            ColorPalette::Rose,
            ColorPalette::Amber,
            ColorPalette::Custom,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            ColorPalette::Haliade => "Haliade",
            ColorPalette::Cyan => "Cyan",
            ColorPalette::Purple => "Purple",
            ColorPalette::Red => "Red",
            ColorPalette::Orange => "Orange",
            ColorPalette::Green => "Green",
            ColorPalette::Blue => "Blue",
            ColorPalette::Rose => "Rose",
            ColorPalette::Amber => "Amber",
            ColorPalette::Custom => "Custom",
        }
    }

    pub fn colors(&self) -> (Color, Color) {
        // design-doc hexes; custom falls back to the haliade pair below
        fn rgb(h: u32) -> Color {
            Color::new(
                ((h >> 16) & 255) as f32 / 255.0,
                ((h >> 8) & 255) as f32 / 255.0,
                (h & 255) as f32 / 255.0,
                1.0,
            )
        }
        match self {
            ColorPalette::Haliade => (rgb(0x19B5FE), rgb(0x7B4DE0)),
            ColorPalette::Cyan => (rgb(0x22D3D8), rgb(0x1596D1)),
            ColorPalette::Purple => (rgb(0xA875FF), rgb(0x6E45D6)),
            ColorPalette::Red => (rgb(0xFF5A66), rgb(0xC92F6B)),
            ColorPalette::Orange => (rgb(0xFF9B3D), rgb(0xD9602B)),
            ColorPalette::Green => (rgb(0x4FD675), rgb(0x1F9C6B)),
            ColorPalette::Blue => (rgb(0x5C93FF), rgb(0x3B5BD6)),
            ColorPalette::Rose => (rgb(0xFF78A8), rgb(0xC9488E)),
            ColorPalette::Amber => (rgb(0xFFC43D), rgb(0xD98E1F)),
            ColorPalette::Custom => (rgb(0x19B5FE), rgb(0x7B4DE0)),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CustomColors {
    pub primary: ColorData,
    pub secondary: ColorData,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ColorData {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl From<Color> for ColorData {
    fn from(c: Color) -> Self {
        Self {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
        }
    }
}

impl From<ColorData> for Color {
    fn from(d: ColorData) -> Self {
        Color::new(d.r, d.g, d.b, d.a)
    }
}

fn default_true() -> bool {
    true
}

fn default_one() -> f32 {
    1.0
}

// motion/scale live here only now. display_settings used to duplicate them and drift apart.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AccessibilitySettings {
    #[serde(default)]
    pub reduced_motion: bool,
    #[serde(default = "default_true")]
    pub screen_shake: bool,
    #[serde(default)]
    pub flashing_reduction: bool,
    #[serde(default = "default_one")]
    pub ui_scale: f32,
    #[serde(default)]
    pub high_contrast: bool,
    #[serde(default)]
    pub larger_text: bool,
    #[serde(default)]
    pub show_next_step: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            display: DisplaySettings {
                fullscreen: false,
                vsync: true,
                resolution: None,
                graphics_quality: GraphicsQuality::High,
            },
            audio: AudioSettings {
                master_volume: 0.8,
                // greta's menu track runs hot (mean -5.9 dBFS); 0.3 * 0.8 master = 24% effective on first launch.
                // only reached when no settings file exists, saved preferences are never rewritten by this default.
                music_volume: 0.3,
                sfx_volume: 0.8,
                mute: false,
            },
            controls: ControlSettings {
                throw_key: KeyBinding {
                    key: Some("Space".to_string()),
                    mouse_button: Some("Left".to_string()),
                },
                charge_key: KeyBinding {
                    key: Some("LeftShift".to_string()),
                    mouse_button: None,
                },
                menu_key: KeyBinding {
                    key: Some("Escape".to_string()),
                    mouse_button: None,
                },
                pause_key: KeyBinding {
                    key: Some("P".to_string()),
                    mouse_button: None,
                },
                mouse_sensitivity: 1.0,
                touch_controls: true,
                touch_sensitivity: 1.0,
                touch_button_scale: 1.25,
                touch_offset_x: 0.0,
                touch_offset_y: 0.0,
            },
            colors: ColorSettings {
                preset: ColorPalette::Haliade,
                custom: CustomColors {
                    primary: ColorData::from(Color::new(0.098, 0.710, 0.996, 1.0)),
                    secondary: ColorData::from(Color::new(0.482, 0.302, 0.878, 1.0)),
                },
            },
            sync: SyncSettings::default(),
            accessibility: AccessibilitySettings {
                reduced_motion: false,
                screen_shake: true,
                flashing_reduction: false,
                ui_scale: 1.0,
                high_contrast: false,
                larger_text: false,
                show_next_step: false,
            },
        }
    }
}

impl Settings {
    pub async fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(data) = std::fs::read_to_string(&path) {
                if let Ok(settings) = serde_json::from_str(&data) {
                    return settings;
                }
            }
        }
        Self::default()
    }

    pub async fn save(&self) {
        let path = Self::config_path();
        if let Ok(data) = serde_json::to_string_pretty(self) {
            crate::platform::write_atomic(&path, &data).ok();
        }
    }

    fn config_path() -> PathBuf {
        crate::platform::config_dir().join("settings.json")
    }

    pub fn get_accent_colors(&self) -> (Color, Color) {
        if self.colors.preset == ColorPalette::Custom {
            (
                self.colors.custom.primary.clone().into(),
                self.colors.custom.secondary.clone().into(),
            )
        } else {
            self.colors.preset.colors()
        }
    }

    pub fn set_preset(&mut self, preset: ColorPalette) {
        self.colors.preset = preset;
        if preset != ColorPalette::Custom {
            let (primary, secondary) = preset.colors();
            self.colors.custom.primary = primary.into();
            self.colors.custom.secondary = secondary.into();
        }
    }

    pub fn set_custom_primary(&mut self, color: Color) {
        self.colors.custom.primary = color.into();
        self.colors.preset = ColorPalette::Custom;
    }

    pub fn set_custom_secondary(&mut self, color: Color) {
        self.colors.custom.secondary = color.into();
        self.colors.preset = ColorPalette::Custom;
    }

    pub fn reset_colors(&mut self) {
        self.colors = ColorSettings::default();
    }

    pub fn ui_scale(&self) -> f32 {
        self.accessibility.ui_scale.clamp(0.75, 1.5)
    }

    pub fn reduced_motion(&self) -> bool {
        self.accessibility.reduced_motion
    }

    pub fn screen_shake_enabled(&self) -> bool {
        self.accessibility.screen_shake
    }

    pub fn flashing_reduction(&self) -> bool {
        self.accessibility.flashing_reduction
    }

    pub fn high_contrast(&self) -> bool {
        self.accessibility.high_contrast
    }

    pub fn show_next_step(&self) -> bool {
        self.accessibility.show_next_step
    }

    pub fn larger_text(&self) -> bool {
        self.accessibility.larger_text
    }

    pub fn touch_sensitivity(&self) -> f32 {
        self.controls.touch_sensitivity.clamp(0.5, 2.0)
    }

    pub fn touch_button_scale(&self) -> f32 {
        self.controls.touch_button_scale.clamp(0.8, 1.5)
    }

    pub fn particle_cap(&self) -> usize {
        match self.display.graphics_quality {
            GraphicsQuality::Low => 100,
            GraphicsQuality::Medium => 300,
            GraphicsQuality::High => 600,
            GraphicsQuality::Ultra => 1200,
        }
    }
}

impl GraphicsQuality {
    pub fn name(&self) -> &'static str {
        match self {
            GraphicsQuality::Low => "Low",
            GraphicsQuality::Medium => "Medium",
            GraphicsQuality::High => "High",
            GraphicsQuality::Ultra => "Ultra",
        }
    }

    pub fn stepped(&self, delta: i32) -> GraphicsQuality {
        let all = [
            GraphicsQuality::Low,
            GraphicsQuality::Medium,
            GraphicsQuality::High,
            GraphicsQuality::Ultra,
        ];
        let idx = all.iter().position(|q| q == self).unwrap_or(2) as i32;
        all[(idx + delta).clamp(0, 3) as usize]
    }
}

impl Default for ColorSettings {
    fn default() -> Self {
        Self {
            preset: ColorPalette::Haliade,
            custom: CustomColors {
                primary: ColorData::from(Color::new(0.098, 0.710, 0.996, 1.0)),
                secondary: ColorData::from(Color::new(0.482, 0.302, 0.878, 1.0)),
            },
        }
    }
}

impl Saveable for Settings {
    fn save_path() -> PathBuf {
        Self::config_path()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_latch_fires_once_per_frame() {
        let mut latch: EdgeLatch<KeyCode> = EdgeLatch::default();
        assert!(latch.claim(1, KeyCode::Escape, true));
        assert!(
            !latch.claim(1, KeyCode::Escape, true),
            "same press, same frame: no second action"
        );
        assert!(!latch.claim(1, KeyCode::Space, false), "no edge, no claim");
        assert!(
            latch.claim(2, KeyCode::Escape, true),
            "next frame, fresh press counts again"
        );
        assert!(
            latch.claim(2, KeyCode::Space, true),
            "other keys unaffected"
        );
    }

    #[test]
    fn fresh_default_menu_music_is_quiet() {
        // first launch only: effective gain = music * master must land near 20-25%
        let s = Settings::default();
        let effective = s.audio.music_volume * s.audio.master_volume;
        assert!(
            (0.20..=0.25).contains(&effective),
            "effective fresh music gain {effective}"
        );
        assert!(!s.audio.mute);
    }
}
