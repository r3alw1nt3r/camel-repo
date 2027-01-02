use macroquad::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DellMood {
    Calm,
    Panic,
    Angry,
    Ko,
}

pub struct AssetManager {
    textures: HashMap<String, Texture2D>,
    dell_textures: HashMap<String, Texture2D>,
    haliade_textures: HashMap<String, Texture2D>,
    art: HashMap<String, Texture2D>,
}

fn texture_from_bytes(data: &[u8], filter: FilterMode) -> Option<Texture2D> {
    let image = Image::from_file_with_format(data, None).ok()?;
    let texture = Texture2D::from_image(&image);
    texture.set_filter(filter);
    Some(texture)
}

// draw_texture_ex anchors top-left; everything here thinks in centers.
// forgetting the half-size offset is how sprites end up in the corner.
fn draw_centered(texture: &Texture2D, center: Vec2, dest: Vec2, rotation: f32, tint: Color) {
    let params = DrawTextureParams {
        dest_size: Some(dest),
        source: None,
        rotation,
        flip_x: false,
        flip_y: false,
        pivot: None,
    };
    draw_texture_ex(
        texture,
        center.x - dest.x / 2.0,
        center.y - dest.y / 2.0,
        tint,
        params,
    );
}

/// Mood text suffixes to try, best first, duplicates removed.
fn mood_fallbacks(mood: DellMood) -> Vec<&'static str> {
    let first = match mood {
        DellMood::Calm => "calm",
        DellMood::Panic => "panic",
        DellMood::Angry => "angry",
        DellMood::Ko => "ko",
    };
    let mut out = vec![first];
    for s in ["panic", "calm", "ko"] {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

impl AssetManager {
    pub async fn new() -> Self {
        let mut textures = HashMap::new();
        let mut dell_textures = HashMap::new();
        let mut haliade_textures = HashMap::new();
        let mut art = HashMap::new();

        Self::load_embedded_textures(&mut textures);
        Self::load_dell_assets(&mut dell_textures);
        Self::load_haliade_assets(&mut haliade_textures);
        Self::load_art(&mut art);

        Self {
            textures,
            dell_textures,
            haliade_textures,
            art,
        }
    }

    fn load_embedded_textures(textures: &mut HashMap<String, Texture2D>) {
        let embedded: Vec<(&str, &[u8])> = vec![
            (
                "particle",
                include_bytes!("../../assets/sprites/projectiles/particle.png"),
            ),
            (
                "spark",
                include_bytes!("../../assets/sprites/projectiles/spark.png"),
            ),
            (
                "smoke",
                include_bytes!("../../assets/sprites/projectiles/smoke.png"),
            ),
            (
                "background_menu",
                include_bytes!("../../assets/backgrounds/menu.png"),
            ),
            (
                "background_gameplay",
                include_bytes!("../../assets/backgrounds/gameplay.png"),
            ),
            (
                "background_installation",
                include_bytes!("../../assets/backgrounds/installation.png"),
            ),
            ("ui_panel", include_bytes!("../../assets/ui/panel.png")),
            ("ui_button", include_bytes!("../../assets/ui/button.png")),
            ("ui_slider", include_bytes!("../../assets/ui/slider.png")),
            ("logo", include_bytes!("../../assets/branding/logo.png")),
            (
                "haliade_symbol",
                include_bytes!("../../assets/branding/haliade_symbol.png"),
            ),
        ];

        for (name, data) in embedded {
            if let Some(texture) = texture_from_bytes(data, FilterMode::Nearest) {
                textures.insert(name.to_string(), texture);
            }
        }
    }

    fn load_dell_assets(dell_textures: &mut HashMap<String, Texture2D>) {
        // embedded so the game works from any working directory
        let embedded: Vec<(&str, &[u8])> = vec![
            (
                "main",
                include_bytes!("../../assets/branding/dell/dell.png"),
            ),
            (
                "classic",
                include_bytes!("../../assets/sprites/characters/dell_classic.png"),
            ),
            (
                "latitude",
                include_bytes!("../../assets/sprites/characters/dell_latitude.png"),
            ),
            (
                "xps",
                include_bytes!("../../assets/sprites/characters/dell_xps.png"),
            ),
            (
                "precision",
                include_bytes!("../../assets/sprites/characters/dell_precision.png"),
            ),
            (
                "inspiron",
                include_bytes!("../../assets/sprites/characters/dell_inspiron.png"),
            ),
            (
                "haliade_edition",
                include_bytes!("../../assets/sprites/characters/dell_haliade_edition.png"),
            ),
        ];
        for (name, data) in embedded {
            if let Some(texture) = texture_from_bytes(data, FilterMode::Linear) {
                dell_textures.insert(name.to_string(), texture);
            }
        }
    }

    fn load_haliade_assets(haliade_textures: &mut HashMap<String, Texture2D>) {
        let embedded: Vec<(&str, &[u8])> = vec![
            (
                "logo",
                include_bytes!("../../assets/branding/haliade/haliadesys_logo.png"),
            ),
            (
                "symbol",
                include_bytes!("../../assets/branding/haliade/symbol.png"),
            ),
            (
                "nacelle",
                include_bytes!("../../assets/branding/haliade/nacelle.png"),
            ),
            (
                "chronos",
                include_bytes!("../../assets/branding/haliade/chronos.png"),
            ),
            (
                "zeta",
                include_bytes!("../../assets/branding/haliade/zeta.png"),
            ),
            (
                "subspace",
                include_bytes!("../../assets/branding/haliade/subspace.png"),
            ),
            (
                "foundation",
                include_bytes!("../../assets/branding/haliade/foundation.png"),
            ),
        ];
        for (name, data) in embedded {
            if let Some(texture) = texture_from_bytes(data, FilterMode::Linear) {
                haliade_textures.insert(name.to_string(), texture);
            }
        }
    }

    fn load_art(art: &mut HashMap<String, Texture2D>) {
        // original "after-hours surplus" artwork (see docs/ASSET_PROVENANCE.md)
        let embedded: Vec<(&str, &[u8])> = vec![
            (
                "bg_menu",
                include_bytes!("../../assets/art/png/bg_menu.png"),
            ),
            (
                "bg_throw_carpark",
                include_bytes!("../../assets/art/png/bg_throw_carpark.png"),
            ),
            (
                "logo_title",
                include_bytes!("../../assets/art/png/logo_title.png"),
            ),
            (
                "mission_open_case",
                include_bytes!("../../assets/art/png/mission_open_case.png"),
            ),
            (
                "dell_tower_calm",
                include_bytes!("../../assets/art/png/dell_tower_calm.png"),
            ),
            (
                "dell_tower_panic",
                include_bytes!("../../assets/art/png/dell_tower_panic.png"),
            ),
            (
                "dell_tower_angry",
                include_bytes!("../../assets/art/png/dell_tower_angry.png"),
            ),
            (
                "dell_tower_ko",
                include_bytes!("../../assets/art/png/dell_tower_ko.png"),
            ),
            (
                "dell_laptop_calm",
                include_bytes!("../../assets/art/png/dell_laptop_calm.png"),
            ),
            (
                "dell_laptop_panic",
                include_bytes!("../../assets/art/png/dell_laptop_panic.png"),
            ),
            (
                "dell_laptop_ko",
                include_bytes!("../../assets/art/png/dell_laptop_ko.png"),
            ),
            (
                "tower_fan",
                include_bytes!("../../assets/art/png/tower_fan.png"),
            ),
            (
                "tower_snare",
                include_bytes!("../../assets/art/png/tower_snare.png"),
            ),
            (
                "tower_intern",
                include_bytes!("../../assets/art/png/tower_intern.png"),
            ),
            (
                "tower_air",
                include_bytes!("../../assets/art/png/tower_air.png"),
            ),
            (
                "tower_degauss",
                include_bytes!("../../assets/art/png/tower_degauss.png"),
            ),
            (
                "tower_update",
                include_bytes!("../../assets/art/png/tower_update.png"),
            ),
            (
                "icon_access",
                include_bytes!("../../assets/art/png/icon_access.png"),
            ),
            (
                "icon_audio",
                include_bytes!("../../assets/art/png/icon_audio.png"),
            ),
            (
                "icon_back",
                include_bytes!("../../assets/art/png/icon_back.png"),
            ),
            (
                "icon_bolt",
                include_bytes!("../../assets/art/png/icon_bolt.png"),
            ),
            (
                "icon_check",
                include_bytes!("../../assets/art/png/icon_check.png"),
            ),
            (
                "icon_colors",
                include_bytes!("../../assets/art/png/icon_colors.png"),
            ),
            (
                "icon_controls",
                include_bytes!("../../assets/art/png/icon_controls.png"),
            ),
            (
                "icon_display",
                include_bytes!("../../assets/art/png/icon_display.png"),
            ),
            (
                "icon_lock",
                include_bytes!("../../assets/art/png/icon_lock.png"),
            ),
            (
                "icon_pause",
                include_bytes!("../../assets/art/png/icon_pause.png"),
            ),
            (
                "icon_play",
                include_bytes!("../../assets/art/png/icon_play.png"),
            ),
            (
                "icon_quit",
                include_bytes!("../../assets/art/png/icon_quit.png"),
            ),
            (
                "icon_records",
                include_bytes!("../../assets/art/png/icon_records.png"),
            ),
            (
                "icon_settings",
                include_bytes!("../../assets/art/png/icon_settings.png"),
            ),
            ("visnux", include_bytes!("../../assets/art/png/visnux.png")),
            (
                "haliade_wallpaper",
                include_bytes!("../../assets/art/png/haliade_wallpaper.png"),
            ),
            (
                "visnuxskin",
                include_bytes!("../../assets/art/png/visnuxskin.png"),
            ),
            (
                "icon_story",
                include_bytes!("../../assets/art/png/icon_story.png"),
            ),
            (
                "icon_warn",
                include_bytes!("../../assets/art/png/icon_warn.png"),
            ),
            (
                "icon_workshop",
                include_bytes!("../../assets/art/png/icon_workshop.png"),
            ),
            (
                "dell_tower_micro_calm",
                include_bytes!("../../assets/art/png/dell_tower_micro_calm.png"),
            ),
            (
                "dell_tower_micro_panic",
                include_bytes!("../../assets/art/png/dell_tower_micro_panic.png"),
            ),
            (
                "dell_tower_micro_angry",
                include_bytes!("../../assets/art/png/dell_tower_micro_angry.png"),
            ),
            (
                "dell_tower_micro_ko",
                include_bytes!("../../assets/art/png/dell_tower_micro_ko.png"),
            ),
            (
                "dell_tower_precision_calm",
                include_bytes!("../../assets/art/png/dell_tower_precision_calm.png"),
            ),
            (
                "dell_tower_precision_panic",
                include_bytes!("../../assets/art/png/dell_tower_precision_panic.png"),
            ),
            (
                "dell_tower_precision_angry",
                include_bytes!("../../assets/art/png/dell_tower_precision_angry.png"),
            ),
            (
                "dell_tower_precision_ko",
                include_bytes!("../../assets/art/png/dell_tower_precision_ko.png"),
            ),
            (
                "dell_laptop_rugged_calm",
                include_bytes!("../../assets/art/png/dell_laptop_rugged_calm.png"),
            ),
            (
                "dell_laptop_rugged_panic",
                include_bytes!("../../assets/art/png/dell_laptop_rugged_panic.png"),
            ),
            (
                "dell_laptop_rugged_angry",
                include_bytes!("../../assets/art/png/dell_laptop_rugged_angry.png"),
            ),
            (
                "dell_laptop_rugged_ko",
                include_bytes!("../../assets/art/png/dell_laptop_rugged_ko.png"),
            ),
            (
                "dell_laptop_droplet_calm",
                include_bytes!("../../assets/art/png/dell_laptop_droplet_calm.png"),
            ),
            (
                "dell_laptop_droplet_panic",
                include_bytes!("../../assets/art/png/dell_laptop_droplet_panic.png"),
            ),
            (
                "dell_laptop_droplet_angry",
                include_bytes!("../../assets/art/png/dell_laptop_droplet_angry.png"),
            ),
            (
                "dell_laptop_droplet_ko",
                include_bytes!("../../assets/art/png/dell_laptop_droplet_ko.png"),
            ),
            (
                "upgrade_throw_speed",
                include_bytes!("../../assets/art/png/upgrade_throw_speed.png"),
            ),
            (
                "upgrade_spin_control",
                include_bytes!("../../assets/art/png/upgrade_spin_control.png"),
            ),
            (
                "upgrade_bounce",
                include_bytes!("../../assets/art/png/upgrade_bounce.png"),
            ),
            (
                "upgrade_critical_impact",
                include_bytes!("../../assets/art/png/upgrade_critical_impact.png"),
            ),
            (
                "upgrade_charge_efficiency",
                include_bytes!("../../assets/art/png/upgrade_charge_efficiency.png"),
            ),
            (
                "upgrade_combo_multiplier",
                include_bytes!("../../assets/art/png/upgrade_combo_multiplier.png"),
            ),
            (
                "upgrade_accuracy",
                include_bytes!("../../assets/art/png/upgrade_accuracy.png"),
            ),
            (
                "upgrade_special_throws",
                include_bytes!("../../assets/art/png/upgrade_special_throws.png"),
            ),
            (
                "upgrade_auto_thrower",
                include_bytes!("../../assets/art/png/upgrade_auto_thrower.png"),
            ),
            (
                "equip_cooling_pad",
                include_bytes!("../../assets/art/png/equip_cooling_pad.png"),
            ),
            (
                "equip_ssd_upgrade",
                include_bytes!("../../assets/art/png/equip_ssd_upgrade.png"),
            ),
            (
                "equip_ram_upgrade",
                include_bytes!("../../assets/art/png/equip_ram_upgrade.png"),
            ),
            (
                "equip_external_gpu",
                include_bytes!("../../assets/art/png/equip_external_gpu.png"),
            ),
            (
                "equip_mechanical_keyboard",
                include_bytes!("../../assets/art/png/equip_mechanical_keyboard.png"),
            ),
            (
                "equip_trackpad_enhancer",
                include_bytes!("../../assets/art/png/equip_trackpad_enhancer.png"),
            ),
            (
                "equip_battery_pack",
                include_bytes!("../../assets/art/png/equip_battery_pack.png"),
            ),
            (
                "equip_docking_station",
                include_bytes!("../../assets/art/png/equip_docking_station.png"),
            ),
        ];
        for (name, data) in embedded {
            if let Some(texture) = texture_from_bytes(data, FilterMode::Linear) {
                art.insert(name.to_string(), texture);
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&Texture2D> {
        self.textures.get(name)
    }

    pub fn art(&self, name: &str) -> Option<&Texture2D> {
        self.art.get(name)
    }

    pub fn get_dell(&self, name: &str) -> Option<&Texture2D> {
        if let Some(t) = self.dell_textures.get(name) {
            return Some(t);
        }
        if let Some(t) = self.textures.get(name) {
            return Some(t);
        }
        None
    }

    pub fn get_haliade(&self, name: &str) -> Option<&Texture2D> {
        if let Some(t) = self.haliade_textures.get(name) {
            return Some(t);
        }
        self.textures.get(name)
    }

    // pos is the sprite centre
    pub fn draw_dell(&self, model: &str, pos: Vec2, rotation: f32, scale: f32, color: Color) {
        if let Some(texture) = self.get_dell(model) {
            let dest = Vec2::new(texture.width() * scale, texture.height() * scale);
            draw_centered(texture, pos, dest, rotation, color);
        }
    }

    // pos is the sprite centre
    pub fn draw_haliade(&self, name: &str, pos: Vec2, scale: f32, color: Color) {
        if let Some(texture) = self.get_haliade(name) {
            let dest = Vec2::new(texture.width() * scale, texture.height() * scale);
            draw_centered(texture, pos, dest, 0.0, color);
        }
    }

    // the visnux skin is a standalone tree. it replaces the dell entirely,
    // it does not sit on top of one.
    pub fn draw_visnux_skin(&self, center: Vec2, dest: Vec2, rotation: f32) {
        if let Some(texture) = self.art.get("visnuxskin") {
            draw_centered(
                texture,
                center,
                dest,
                rotation,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        }
    }

    pub fn draw_art(&self, name: &str, center: Vec2, dest: Vec2, rotation: f32, tint: Color) {
        if let Some(texture) = self.art.get(name) {
            draw_centered(texture, center, dest, rotation, tint);
        }
    }

    pub fn draw_art_sized(&self, name: &str, center: Vec2, scale: f32, rotation: f32, tint: Color) {
        if let Some(texture) = self.art.get(name) {
            let dest = Vec2::new(texture.width() * scale, texture.height() * scale);
            draw_centered(texture, center, dest, rotation, tint);
        }
    }

    // towers and laptops have different sprites; moods swap the face
    pub fn draw_dell_sprite(
        &self,
        model: crate::game::garage::DellModel,
        mood: DellMood,
        center: Vec2,
        dest: Vec2,
        rotation: f32,
        tint: Color,
    ) {
        use crate::game::garage::DellModel::*;
        let stem = match model {
            Classic => "dell_tower",
            Micro => "dell_tower_micro",
            PrecisionTower => "dell_tower_precision",
            Rugged => "dell_laptop_rugged",
            Droplet => "dell_laptop_droplet",
            Latitude | XPS | Precision | Inspiron | HaliadeEdition => "dell_laptop",
        };
        // mood fallback chain: a missing mood texture must never make a
        // sprite invisible (dell_laptop has no "angry" art, for example).
        for suffix in mood_fallbacks(mood) {
            let name = format!("{stem}_{suffix}");
            if self.art.contains_key(&name) {
                self.draw_art(&name, center, dest, rotation, tint);
                return;
            }
        }
        self.draw_art(&format!("{stem}_calm"), center, dest, rotation, tint);
    }

    // cosmetic overlays drawn on the sprite rects; purely visual, no bonuses sneak in
    pub fn draw_cosmetic_overlay(
        &self,
        cosmetics: &[crate::game::garage::Cosmetic],
        center: Vec2,
        dest: Vec2,
    ) {
        use crate::game::garage::Cosmetic::*;
        use crate::ui::{plate, INK, PAPER, SODIUM};
        let rect = Rect::new(
            center.x - dest.x / 2.0,
            center.y - dest.y / 2.0,
            dest.x,
            dest.y,
        );
        for cos in cosmetics.iter().take(2) {
            match cos {
                HaliadeSticker => {
                    self.draw_haliade(
                        "logo",
                        vec2(rect.x + dest.x * 0.18, rect.y + dest.y * 0.16),
                        dest.x * 0.22 / 128.0,
                        Color::new(1.0, 1.0, 1.0, 1.0),
                    );
                }
                LinuxSticker => {
                    let c = vec2(rect.x + dest.x * 0.16, rect.y + dest.y * 0.18);
                    plate(
                        Rect::new(c.x - 10.0, c.y - 10.0, 20.0, 20.0),
                        5.0,
                        crate::ui::rgb(0xFFC15E),
                        2.0,
                    );
                }
                RustSticker => {
                    let c = vec2(rect.x + dest.x * 0.16, rect.y + dest.y * 0.18);
                    plate(
                        Rect::new(c.x - 10.0, c.y - 10.0, 20.0, 20.0),
                        5.0,
                        crate::ui::rgb(0xF2785C),
                        2.0,
                    );
                }
                DuctTape => {
                    draw_rectangle(
                        rect.x,
                        rect.center().y - dest.y * 0.04,
                        dest.x,
                        dest.y * 0.08,
                        Color::new(0.65, 0.68, 0.72, 0.85),
                    );
                }
                ScratchMarks => {
                    for i in 0..3 {
                        let sx = rect.x + dest.x * (0.62 + i as f32 * 0.08);
                        draw_line(
                            sx,
                            rect.y + dest.y * 0.55,
                            sx + dest.x * 0.10,
                            rect.y + dest.y * 0.75,
                            2.5,
                            PAPER,
                        );
                    }
                }
                CustomPaint => {
                    draw_rectangle(
                        rect.x,
                        rect.bottom() - dest.y * 0.10,
                        dest.x,
                        dest.y * 0.10,
                        Color::new(0.482, 0.302, 0.878, 0.8),
                    );
                }
                RGBLighting => {
                    let cols = [
                        crate::ui::rgb(0xFF5A66),
                        crate::ui::rgb(0x4FD675),
                        crate::ui::rgb(0x19B5FE),
                    ];
                    for (i, c) in cols.iter().enumerate() {
                        draw_rectangle(
                            rect.right() - 4.0 - i as f32 * 3.0,
                            rect.y + 4.0,
                            2.0,
                            dest.y - 8.0,
                            *c,
                        );
                    }
                }
                HolographicSkin => {
                    let c = vec2(rect.right() - dest.x * 0.14, rect.y + dest.y * 0.14);
                    for (dx, dy) in [(0.0, -9.0), (0.0, 9.0), (-9.0, 0.0), (9.0, 0.0)] {
                        draw_line(c.x, c.y, c.x + dx, c.y + dy, 2.5, crate::ui::rgb(0x7B4DE0));
                    }
                }
                GoldenLogo => {
                    draw_circle(rect.center().x, rect.center().y, dest.x * 0.07, SODIUM);
                    draw_circle_lines(rect.center().x, rect.center().y, dest.x * 0.07, 2.0, INK);
                }
                // standalone skin: callers draw the tree instead of the dell,
                // so there is nothing to overlay here
                VisnuxTree => {}
                GlitchEffect => {
                    crate::ui::plate_colored(
                        Rect::new(rect.x - 3.0, rect.y + 2.0, rect.w, rect.h),
                        8.0,
                        Color::new(1.0, 0.2, 0.6, 0.25),
                        0.0,
                        INK,
                    );
                    crate::ui::plate_colored(
                        Rect::new(rect.x + 3.0, rect.y - 2.0, rect.w, rect.h),
                        8.0,
                        Color::new(0.1, 0.8, 1.0, 0.25),
                        0.0,
                        INK,
                    );
                }
            }
        }
    }
}
