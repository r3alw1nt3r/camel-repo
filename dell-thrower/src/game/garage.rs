use macroquad::prelude::*;

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::game::progression::{Progression, Upgrade, UpgradeCategory};
use crate::settings::Settings;
use crate::ui::{plate, Button, ButtonStyle, UiManager};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GarageTab {
    Dells,
    Equipment,
    Cosmetics,
    Upgrades,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DellCardKind {
    Owned,
    Shop,
    Story,
}

pub struct Garage {
    current_tab: GarageTab,
    selected_dell: Option<DellModel>,
    selected_equipment: Option<Equipment>,
    selected_cosmetic: Option<Cosmetic>,
    scroll_offset: f32,
    return_to_menu: bool,
    feedback: Option<(String, f32)>,
    tabs: Vec<TabButton>,
}

#[derive(Clone, Debug)]
struct TabButton {
    rect: Rect,
    tab: GarageTab,
    button: Button,
}

impl Garage {
    pub fn new() -> Self {
        let tabs = vec![
            TabButton {
                rect: Rect::new(0.0, 0.0, 150.0, 50.0),
                tab: GarageTab::Dells,
                button: Button::new(Rect::new(0.0, 0.0, 150.0, 50.0), "DELLS"),
            },
            TabButton {
                rect: Rect::new(0.0, 0.0, 150.0, 50.0),
                tab: GarageTab::Equipment,
                button: Button::new(Rect::new(0.0, 0.0, 150.0, 50.0), "EQUIPMENT"),
            },
            TabButton {
                rect: Rect::new(0.0, 0.0, 150.0, 50.0),
                tab: GarageTab::Cosmetics,
                button: Button::new(Rect::new(0.0, 0.0, 150.0, 50.0), "COSMETICS"),
            },
            TabButton {
                rect: Rect::new(0.0, 0.0, 150.0, 50.0),
                tab: GarageTab::Upgrades,
                button: Button::new(Rect::new(0.0, 0.0, 150.0, 50.0), "UPGRADES"),
            },
        ];

        Self {
            current_tab: GarageTab::Dells,
            selected_dell: None,
            selected_equipment: None,
            selected_cosmetic: None,
            scroll_offset: 0.0,
            return_to_menu: false,
            feedback: None,
            tabs,
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        // clear last visit's exit request first: a stale true made re-entry
        // bounce straight back to the menu before anyone touched a key
        self.return_to_menu = false;
        // wheel and arrows scroll; left/right cycle tabs. one selection model for every input.
        let wheel = mouse_wheel();
        if wheel.1 != 0.0 {
            self.scroll_offset = (self.scroll_offset - wheel.1 * 40.0).max(0.0);
        }
        if is_key_down(KeyCode::Up) {
            self.scroll_offset = (self.scroll_offset - 500.0 * dt).max(0.0);
        }
        if is_key_down(KeyCode::Down) {
            self.scroll_offset += 500.0 * dt;
        }
        if let Some((_, t)) = &mut self.feedback {
            *t -= dt;
            if *t <= 0.0 {
                self.feedback = None;
            }
        }
        let order = [
            GarageTab::Dells,
            GarageTab::Equipment,
            GarageTab::Cosmetics,
            GarageTab::Upgrades,
        ];
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Left) {
            let idx = order
                .iter()
                .position(|t| *t == self.current_tab)
                .unwrap_or(0);
            let next = if is_key_pressed(KeyCode::Right) {
                (idx + 1) % 4
            } else {
                (idx + 3) % 4
            };
            self.current_tab = order[next];
            self.scroll_offset = 0.0;
            audio.play_sound("menu_navigate");
        }

        let center_x = screen_width() / 2.0;
        let tab_y = 100.0;
        let total_width = self.tabs.len() as f32 * 160.0;
        let start_x = center_x - total_width / 2.0;

        for (i, tab) in self.tabs.iter_mut().enumerate() {
            tab.rect = Rect::new(start_x + i as f32 * 160.0, tab_y, 150.0, 50.0);
            tab.button.rect = tab.rect;
            tab.button.style = if tab.tab == self.current_tab {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Secondary
            };
            if tab.button.update(dt, mouse_pos()) {
                self.current_tab = tab.tab;
                self.scroll_offset = 0.0;
                audio.play_sound("menu_select");
            }
        }

        match self.current_tab {
            GarageTab::Dells => self.update_dells_tab(dt, progression, audio),
            GarageTab::Equipment => self.update_equipment_tab(dt, progression, audio),
            GarageTab::Cosmetics => self.update_cosmetics_tab(dt, progression, audio),
            GarageTab::Upgrades => self.update_upgrades_tab(dt, progression, audio),
        }
        // clamp to the content: no scrolling past the last row
        self.scroll_offset = self.scroll_offset.min(self.max_scroll_offset(progression));

        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
        }
    }

    fn set_feedback(&mut self, msg: &str) {
        self.feedback = Some((msg.to_string(), 2.5));
    }

    fn try_buy_dell(
        &mut self,
        progression: &mut Progression,
        model: DellModel,
        audio: &mut AudioManager,
    ) -> bool {
        if progression.save_data.unlocked_dells.contains(&model) {
            progression.save_data.equip_dell(model);
            audio.play_sound("upgrade");
            return true;
        }
        match model.price() {
            Some(price) if progression.spend_currency(price) => {
                // bought is not equipped: the player picks their dell deliberately
                progression.save_data.unlock_dell(model);
                self.set_feedback("Unlocked! Click again to equip");
                audio.play_sound("coin");
                false
            }
            Some(_) => {
                audio.play_sound("error_beep");
                self.set_feedback("Not enough bolts");
                false
            }
            None => {
                audio.play_sound("error_beep");
                self.set_feedback(model.unlock_hint());
                false
            }
        }
    }

    fn try_buy_equipment(
        &mut self,
        progression: &mut Progression,
        equip: Equipment,
        audio: &mut AudioManager,
    ) -> bool {
        if progression.save_data.equipment.contains(&equip) {
            progression.save_data.equip_equipment(equip);
            audio.play_sound("upgrade");
            return true;
        }
        if progression.spend_currency(equip.price()) {
            progression.save_data.unlock_equipment(equip);
            progression.save_data.equip_equipment(equip);
            audio.play_sound("coin");
            true
        } else {
            audio.play_sound("error_beep");
            self.set_feedback("Not enough bolts");
            false
        }
    }

    fn try_buy_cosmetic(
        &mut self,
        progression: &mut Progression,
        cosmetic: Cosmetic,
        audio: &mut AudioManager,
    ) -> bool {
        if progression.save_data.cosmetics.contains(&cosmetic) {
            progression.save_data.equip_cosmetic(cosmetic);
            audio.play_sound("upgrade");
            return true;
        }
        if progression.spend_currency(cosmetic.price()) {
            progression.save_data.unlock_cosmetic(cosmetic);
            progression.save_data.equip_cosmetic(cosmetic);
            audio.play_sound("coin");
            true
        } else {
            audio.play_sound("error_beep");
            self.set_feedback("Not enough bolts");
            false
        }
    }

    fn max_scroll_offset(&self, progression: &Progression) -> f32 {
        // derive the content end from the real laid-out rects. the builders bake
        // the current offset into y, so add it back to get the offset-zero bottom.
        let zero_bottom = match self.current_tab {
            GarageTab::Dells => {
                self.dell_cards(progression)
                    .iter()
                    .map(|(_, r, _)| r.bottom())
                    .fold(0.0_f32, f32::max)
                    + self.scroll_offset
            }
            GarageTab::Equipment => {
                self.equipment_rows(progression)
                    .iter()
                    .map(|(_, r, _)| r.bottom())
                    .fold(0.0_f32, f32::max)
                    + self.scroll_offset
            }
            GarageTab::Cosmetics => {
                self.cosmetic_cells(progression)
                    .iter()
                    .map(|(_, r, _)| r.bottom())
                    .fold(0.0_f32, f32::max)
                    + self.scroll_offset
            }
            GarageTab::Upgrades => {
                let n = Upgrade::all().len();
                if n == 0 {
                    0.0
                } else {
                    self.upgrade_row_rect(n - 1).bottom() + self.scroll_offset
                }
            }
        };
        // 24px breathing room below the final row
        (zero_bottom + 24.0 - screen_height()).max(0.0)
    }

    fn dell_cards(&self, progression: &Progression) -> Vec<(DellModel, Rect, DellCardKind)> {
        let unlocked = &progression.save_data.unlocked_dells;
        let owned: Vec<DellModel> = unlocked.clone();
        let shop: Vec<DellModel> = DellModel::all()
            .into_iter()
            .filter(|m| !unlocked.contains(m) && m.price().is_some())
            .collect();
        let story: Vec<DellModel> = DellModel::all()
            .into_iter()
            .filter(|m| !unlocked.contains(m) && m.price().is_none())
            .collect();

        let mut cards = Vec::new();
        let mut top = 180.0 - self.scroll_offset;
        for (list, kind) in [
            (&owned, DellCardKind::Owned),
            (&shop, DellCardKind::Shop),
            (&story, DellCardKind::Story),
        ] {
            for (i, model) in list.iter().enumerate() {
                let row = i / 3;
                let col = i % 3;
                let x = (screen_width() - 810.0) / 2.0 + col as f32 * 280.0;
                let y = top + row as f32 * 162.0;
                cards.push((*model, Rect::new(x, y, 250.0, 132.0), kind));
            }
            let rows = ((list.len() + 2) / 3) as f32;
            top += rows * 162.0 + 40.0;
        }
        cards
    }

    fn update_dells_tab(
        &mut self,
        _dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        let cards = self.dell_cards(progression);
        for (model, rect, kind) in &cards {
            if rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
                match kind {
                    DellCardKind::Owned | DellCardKind::Shop => {
                        if self.try_buy_dell(progression, *model, audio) {
                            self.selected_dell = Some(*model);
                        }
                    }
                    DellCardKind::Story => {
                        audio.play_sound("error_beep");
                        self.set_feedback(model.unlock_hint());
                    }
                }
            }
        }
    }

    fn equipment_rows(&self, progression: &Progression) -> Vec<(Equipment, Rect, bool)> {
        // (item, rect, purchasable-in-shop)
        let mut rows = Vec::new();
        let start_x = (screen_width() - 560.0) / 2.0;
        let mut y = 176.0 - self.scroll_offset;
        for equip in &progression.save_data.equipment {
            rows.push((*equip, Rect::new(start_x, y, 560.0, 104.0), false));
            y += 120.0;
        }
        y += 20.0;
        for equip in Equipment::all() {
            if !progression.save_data.equipment.contains(&equip) {
                rows.push((equip, Rect::new(start_x, y, 560.0, 104.0), true));
                y += 120.0;
            }
        }
        rows
    }

    fn update_equipment_tab(
        &mut self,
        _dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        let rows = self.equipment_rows(progression);
        for (equip, rect, shop) in &rows {
            if rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
                if *shop {
                    if self.try_buy_equipment(progression, *equip, audio) {
                        self.selected_equipment = Some(*equip);
                    }
                } else if progression.save_data.equipped_equipment.contains(equip) {
                    progression.save_data.unequip_equipment(*equip);
                    self.selected_equipment = Some(*equip);
                    audio.play_sound("menu_navigate");
                } else {
                    progression.save_data.equip_equipment(*equip);
                    self.selected_equipment = Some(*equip);
                    audio.play_sound("upgrade");
                }
            }
        }
    }

    fn cosmetic_cells(&self, progression: &Progression) -> Vec<(Cosmetic, Rect, bool)> {
        let mut cells = Vec::new();
        let start_x = (screen_width() - 630.0) / 2.0;
        let mut top = 180.0 - self.scroll_offset;
        let place = |list: &[Cosmetic],
                     shop: bool,
                     top: &mut f32,
                     cells: &mut Vec<(Cosmetic, Rect, bool)>| {
            for (i, cosmetic) in list.iter().enumerate() {
                let row = i / 5;
                let col = i % 5;
                let x = start_x + col as f32 * 130.0;
                let y = *top + row as f32 * 130.0;
                cells.push((*cosmetic, Rect::new(x, y, 110.0, 110.0), shop));
            }
            *top += ((list.len() + 4) / 5) as f32 * 130.0 + 36.0;
        };
        place(
            &progression.save_data.cosmetics.clone(),
            false,
            &mut top,
            &mut cells,
        );
        let shop: Vec<Cosmetic> = Cosmetic::all()
            .into_iter()
            .filter(|c| !progression.save_data.cosmetics.contains(c))
            .collect();
        place(&shop, true, &mut top, &mut cells);
        cells
    }

    fn update_cosmetics_tab(
        &mut self,
        _dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        let cells = self.cosmetic_cells(progression);
        for (cosmetic, rect, shop) in &cells {
            if rect.contains(mouse_pos()) && is_mouse_button_released(MouseButton::Left) {
                if *shop {
                    if self.try_buy_cosmetic(progression, *cosmetic, audio) {
                        self.selected_cosmetic = Some(*cosmetic);
                    }
                } else if progression.save_data.equipped_cosmetics.contains(cosmetic) {
                    progression.save_data.unequip_cosmetic(*cosmetic);
                    self.selected_cosmetic = Some(*cosmetic);
                    audio.play_sound("menu_navigate");
                } else {
                    progression.save_data.equip_cosmetic(*cosmetic);
                    self.selected_cosmetic = Some(*cosmetic);
                    audio.play_sound("upgrade");
                }
            }
        }
    }

    fn upgrade_slug(category: UpgradeCategory) -> &'static str {
        match category {
            // ThrowPower stays a variant only so old saves deserialize;
            // it is not purchasable, so it gets no icon mapping.
            UpgradeCategory::ThrowSpeed => "throw_speed",
            UpgradeCategory::SpinControl => "spin_control",
            UpgradeCategory::Bounce => "bounce",
            UpgradeCategory::CriticalImpact => "critical_impact",
            UpgradeCategory::ChargeEfficiency => "charge_efficiency",
            UpgradeCategory::ComboMultiplier => "combo_multiplier",
            UpgradeCategory::Accuracy => "accuracy",
            UpgradeCategory::SpecialThrows => "special_throws",
            UpgradeCategory::AutoThrower => "auto_thrower",
            // never reached: ThrowPower is not in Upgrade::all()
            _ => "",
        }
    }

    fn upgrade_row_rect(&self, i: usize) -> Rect {
        let start_x = (screen_width() - 640.0) / 2.0;
        Rect::new(
            start_x,
            180.0 - self.scroll_offset + i as f32 * 66.0,
            640.0,
            58.0,
        )
    }

    fn update_upgrades_tab(
        &mut self,
        _dt: f32,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        let mouse = mouse_pos();
        for (i, upgrade) in Upgrade::all().iter().enumerate() {
            let rect = self.upgrade_row_rect(i);
            if rect.contains(mouse) && is_mouse_button_released(MouseButton::Left) {
                let level = progression.get_upgrade_level(upgrade.category);
                if level >= upgrade.max_level {
                    self.set_feedback("Already maxed out");
                    audio.play_sound("error_beep");
                } else if progression.buy_upgrade(upgrade.category, audio) {
                    self.set_feedback(&format!("{} upgraded", upgrade.name));
                } else {
                    self.set_feedback("Not enough bolts");
                    audio.play_sound("error_beep");
                }
            }
        }
    }

    pub fn should_return(&self) -> bool {
        self.return_to_menu
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        match self.current_tab {
            GarageTab::Dells => self.draw_dells_tab(assets, ui, progression),
            GarageTab::Equipment => self.draw_equipment_tab(assets, ui, progression),
            GarageTab::Cosmetics => self.draw_cosmetics_tab(assets, ui, progression),
            GarageTab::Upgrades => self.draw_upgrades_tab(assets, ui, progression),
        }

        // opaque header drawn after the list: scrolled rows slide under it
        // instead of painting over the title and tabs
        draw_rectangle(0.0, 0.0, screen_width(), 158.0, ui.theme.background);
        let title = "GARAGE";
        let title_dims = measure_text(title, ui.font("condensed-bold"), 40, 1.0);
        draw_text_ex(
            title,
            screen_width() / 2.0 - title_dims.width / 2.0,
            50.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 40,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

        for tab in &self.tabs {
            tab.button.draw(&ui.theme, ui.font("condensed-bold"), 18.0);
        }

        if let Some((msg, _)) = &self.feedback {
            let hint_dims = measure_text(msg, ui.font("regular"), 14, 1.0);
            draw_text_ex(
                msg,
                screen_width() / 2.0 - hint_dims.width / 2.0,
                screen_height() - 30.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 14,
                    color: ui.theme.warning,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_dells_tab(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        use crate::ui::{plate_colored, text_on_color, INK, PAPER, SILVER};
        let cards = self.dell_cards(progression);
        let equipped = progression.save_data.equipped_dell;
        let mut prev_kind: Option<DellCardKind> = None;

        for (model, rect, kind) in &cards {
            if rect.y > screen_height() || rect.bottom() < 150.0 {
                prev_kind = Some(*kind);
                continue;
            }
            if prev_kind != Some(*kind) {
                prev_kind = Some(*kind);
                let header = match kind {
                    DellCardKind::Owned => "YOUR DELLS",
                    DellCardKind::Shop => "IN THE SHOP",
                    DellCardKind::Story => "LOCKED",
                };
                draw_text_ex(
                    header,
                    rect.x,
                    rect.y - 10.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 16,
                        color: ui.theme.text_secondary,
                        ..Default::default()
                    },
                );
            }

            let is_equipped = *model == equipped;
            let is_selected = self.selected_dell == Some(*model);
            let bg = if is_equipped {
                ui.theme.primary
            } else {
                ui.theme.surface
            };
            plate(*rect, 12.0, bg, 3.0);
            if is_selected {
                plate_colored(
                    Rect::new(rect.x - 3.0, rect.y - 3.0, rect.w + 6.0, rect.h + 6.0),
                    14.0,
                    Color::new(0.0, 0.0, 0.0, 0.0),
                    3.0,
                    PAPER,
                );
            }

            let tint = match kind {
                DellCardKind::Owned => Color::new(1.0, 1.0, 1.0, 1.0),
                DellCardKind::Shop => Color::new(0.55, 0.55, 0.62, 1.0),
                DellCardKind::Story => Color::new(0.30, 0.30, 0.36, 1.0),
            };
            // sized to clear the price plate and stats line at the card bottom
            let (dw, dh) = if model.is_tower() {
                (60.0, 90.0)
            } else {
                (108.0, 91.0)
            };
            if is_equipped
                && progression
                    .save_data
                    .equipped_cosmetics
                    .contains(&Cosmetic::VisnuxTree)
            {
                assets.draw_visnux_skin(
                    vec2(rect.center().x - 14.0, rect.y + 64.0),
                    vec2(dw, dh),
                    0.0,
                );
            } else {
                assets.draw_dell_sprite(
                    *model,
                    crate::assets::DellMood::Calm,
                    vec2(rect.center().x - 14.0, rect.y + 64.0),
                    vec2(dw, dh),
                    0.0,
                    tint,
                );
            }
            // cosmetics preview belongs on the equipped dell only, not every card
            if is_equipped {
                assets.draw_cosmetic_overlay(
                    &progression.save_data.equipped_cosmetics,
                    vec2(rect.center().x - 14.0, rect.y + 64.0),
                    vec2(dw, dh),
                );
            }

            // name drawn last so no sprite can ever paint over it
            let name = match kind {
                DellCardKind::Story => "???".to_string(),
                _ => model.name().to_string(),
            };
            let name_color = if is_equipped {
                text_on_color(ui.theme.primary)
            } else {
                ui.theme.text_primary
            };
            let nd = measure_text(&name, ui.font("condensed-bold"), 21, 1.0);
            draw_text_ex(
                &name,
                rect.center().x - nd.width / 2.0,
                rect.y + 28.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 21,
                    color: name_color,
                    ..Default::default()
                },
            );

            if *model == DellModel::Classic && matches!(kind, DellCardKind::Owned) {
                // the supplied photo, kept as the collectible original
                plate(
                    Rect::new(rect.x + 8.0, rect.y + 8.0, 40.0, 40.0),
                    6.0,
                    INK,
                    2.0,
                );
                assets.draw_dell(
                    "main",
                    vec2(rect.x + 28.0, rect.y + 28.0),
                    0.0,
                    36.0 / 128.0,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                );
            }

            match kind {
                DellCardKind::Owned => {
                    let stats = model.stats();
                    let text = format!(
                        "PWR {}  SPD {}  SPN {}",
                        stats.power, stats.speed, stats.spin
                    );
                    let sd = measure_text(&text, ui.font("regular"), 13, 1.0);
                    draw_text_ex(
                        &text,
                        rect.center().x - sd.width / 2.0,
                        rect.y + 122.0,
                        TextParams {
                            font: ui.font("regular"),
                            font_size: 13,
                            color: if is_equipped {
                                text_on_color(ui.theme.primary)
                            } else {
                                ui.theme.text_secondary
                            },
                            ..Default::default()
                        },
                    );
                    if is_equipped {
                        let tag = "EQUIPPED";
                        let td = measure_text(tag, ui.font("condensed-bold"), 14, 1.0);
                        draw_text_ex(
                            tag,
                            rect.right() - 14.0 - td.width,
                            rect.y + 24.0,
                            TextParams {
                                font: ui.font("condensed-bold"),
                                font_size: 14,
                                color: text_on_color(ui.theme.primary),
                                ..Default::default()
                            },
                        );
                    }
                }
                DellCardKind::Shop => {
                    let price = model.price().unwrap_or(0);
                    let afford = progression.currency() >= price;
                    let plate_rect = Rect::new(rect.center().x - 66.0, rect.y + 98.0, 132.0, 26.0);
                    plate(plate_rect, 8.0, INK, 2.0);
                    let label = format!("{} BOLTS", price);
                    let ld = measure_text(&label, ui.font("condensed-bold"), 16, 1.0);
                    draw_text_ex(
                        &label,
                        plate_rect.center().x - ld.width / 2.0,
                        plate_rect.center().y + 5.0,
                        TextParams {
                            font: ui.font("condensed-bold"),
                            font_size: 16,
                            color: if afford {
                                crate::ui::SODIUM
                            } else {
                                ui.theme.error
                            },
                            ..Default::default()
                        },
                    );
                }
                DellCardKind::Story => {
                    draw_text_ex(
                        model.unlock_hint(),
                        rect.x + 14.0,
                        rect.y + 118.0,
                        TextParams {
                            font: ui.font("regular"),
                            font_size: 12,
                            color: ui.theme.text_disabled,
                            ..Default::default()
                        },
                    );
                }
            }
            let _ = SILVER;
        }
    }

    fn equip_slug(equip: Equipment) -> &'static str {
        match equip {
            Equipment::CoolingPad => "cooling_pad",
            Equipment::SSDUpgrade => "ssd_upgrade",
            Equipment::RAMUpgrade => "ram_upgrade",
            Equipment::ExternalGPU => "external_gpu",
            Equipment::MechanicalKeyboard => "mechanical_keyboard",
            Equipment::TrackpadEnhancer => "trackpad_enhancer",
            Equipment::BatteryPack => "battery_pack",
            Equipment::DockingStation => "docking_station",
        }
    }

    fn draw_equipment_tab(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        use crate::ui::{plate, INK, PAPER, SILVER, SODIUM};
        let rows = self.equipment_rows(progression);
        let mut prev_shop: Option<bool> = None;

        for (equip, rect, shop) in &rows {
            if rect.bottom() < 150.0 || rect.y > screen_height() {
                prev_shop = Some(*shop);
                continue;
            }
            if prev_shop != Some(*shop) {
                prev_shop = Some(*shop);
                let header = if *shop { "IN THE SHOP" } else { "YOUR GEAR" };
                draw_text_ex(
                    header,
                    rect.x,
                    rect.y - 12.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 16,
                        color: ui.theme.text_secondary,
                        ..Default::default()
                    },
                );
            }

            let equipped = progression.save_data.equipped_equipment.contains(equip);
            let bg = if equipped {
                ui.theme.primary
            } else {
                ui.theme.surface
            };
            plate(*rect, 12.0, bg, 3.0);

            // icon chip
            let chip = Rect::new(rect.x + 14.0, rect.y + 28.0, 48.0, 48.0);
            plate(chip, 8.0, if equipped { SILVER } else { INK }, 2.0);
            if let Some(tex) = assets.art(&format!("equip_{}", Self::equip_slug(*equip))) {
                let d = vec2(32.0, 32.0);
                draw_texture_ex(
                    tex,
                    chip.center().x - d.x / 2.0,
                    chip.center().y - d.y / 2.0,
                    if equipped { INK } else { ui.theme.primary },
                    DrawTextureParams {
                        dest_size: Some(d),
                        ..Default::default()
                    },
                );
            }

            let name_col = if equipped {
                crate::ui::text_on_color(ui.theme.primary)
            } else {
                ui.theme.text_primary
            };
            draw_text_ex(
                equip.name(),
                rect.x + 78.0,
                rect.y + 38.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 23,
                    color: name_col,
                    ..Default::default()
                },
            );
            draw_text_ex(
                equip.description(),
                rect.x + 78.0,
                rect.y + 62.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 15,
                    color: if equipped {
                        crate::ui::text_on_color(ui.theme.primary)
                    } else {
                        ui.theme.text_secondary
                    },
                    ..Default::default()
                },
            );
            draw_text_ex(
                equip.effect_text(),
                rect.x + 78.0,
                rect.y + 84.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 13,
                    color: if equipped {
                        crate::ui::text_on_color(ui.theme.primary)
                    } else {
                        ui.theme.primary
                    },
                    ..Default::default()
                },
            );

            if equipped {
                let tag = Rect::new(rect.right() - 164.0, rect.y + 14.0, 148.0, 32.0);
                plate(tag, 8.0, SILVER, 2.0);
                let d = measure_text("EQUIPPED", ui.font("condensed-bold"), 16, 1.0);
                draw_text_ex(
                    "EQUIPPED",
                    tag.center().x - d.width / 2.0,
                    tag.center().y + 5.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 16,
                        color: INK,
                        ..Default::default()
                    },
                );
            } else if *shop {
                let afford = progression.currency() >= equip.price();
                let tag = Rect::new(rect.right() - 184.0, rect.y + 14.0, 168.0, 32.0);
                plate(tag, 8.0, INK, 2.0);
                let label = format!("{} BOLTS", equip.price());
                let d = measure_text(&label, ui.font("condensed-bold"), 16, 1.0);
                draw_text_ex(
                    &label,
                    tag.center().x - d.width / 2.0,
                    tag.center().y + 5.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 16,
                        color: if afford { SODIUM } else { ui.theme.error },
                        ..Default::default()
                    },
                );
            } else {
                let label = "CLICK TO EQUIP";
                let d = measure_text(label, ui.font("regular"), 13, 1.0);
                draw_text_ex(
                    label,
                    rect.right() - 16.0 - d.width,
                    rect.y + 38.0,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 13,
                        color: ui.theme.text_disabled,
                        ..Default::default()
                    },
                );
            }
            let _ = PAPER;
        }
    }

    fn draw_cosmetics_tab(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        use crate::ui::{plate, INK, PAPER, SODIUM};
        let cells = self.cosmetic_cells(progression);
        let mut prev_shop: Option<bool> = None;

        for (cosmetic, rect, shop) in &cells {
            if rect.bottom() < 150.0 || rect.y > screen_height() {
                prev_shop = Some(*shop);
                continue;
            }
            if prev_shop != Some(*shop) {
                prev_shop = Some(*shop);
                let header = if *shop { "IN THE SHOP" } else { "YOURS" };
                draw_text_ex(
                    header,
                    rect.x,
                    rect.y - 10.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 16,
                        color: ui.theme.text_secondary,
                        ..Default::default()
                    },
                );
            }

            let equipped = progression.save_data.equipped_cosmetics.contains(cosmetic);
            let bg = if equipped {
                ui.theme.primary
            } else {
                ui.theme.surface
            };
            plate(*rect, 12.0, bg, 3.0);

            let initials: String = cosmetic
                .name()
                .split_whitespace()
                .take(2)
                .filter_map(|w| w.chars().next())
                .collect::<String>()
                .to_uppercase();
            let chip = Rect::new(rect.center().x - 22.0, rect.y + 14.0, 44.0, 44.0);
            plate(
                chip,
                8.0,
                if equipped { INK } else { ui.theme.primary },
                2.0,
            );
            if *cosmetic == Cosmetic::VisnuxTree {
                // the skin cell shows the actual tree, not two letters
                assets.draw_visnux_skin(chip.center(), vec2(56.0, 56.0), 0.0);
            } else {
                let idims = measure_text(&initials, ui.font("condensed-bold"), 18, 1.0);
                draw_text_ex(
                    &initials,
                    chip.center().x - idims.width / 2.0,
                    chip.center().y + 6.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 18,
                        color: PAPER,
                        ..Default::default()
                    },
                );
            }

            let nd = measure_text(cosmetic.name(), ui.font("condensed"), 13, 1.0);
            draw_text_ex(
                cosmetic.name(),
                rect.center().x - nd.width / 2.0,
                rect.y + 78.0,
                TextParams {
                    font: ui.font("condensed"),
                    font_size: 13,
                    color: if equipped {
                        crate::ui::text_on_color(ui.theme.primary)
                    } else {
                        ui.theme.text_secondary
                    },
                    ..Default::default()
                },
            );

            if *shop {
                let afford = progression.currency() >= cosmetic.price();
                let label = format!("{} BOLTS", cosmetic.price());
                let ld = measure_text(&label, ui.font("mono"), 12, 1.0);
                draw_text_ex(
                    &label,
                    rect.center().x - ld.width / 2.0,
                    rect.y + 96.0,
                    TextParams {
                        font: ui.font("mono"),
                        font_size: 12,
                        color: if afford { SODIUM } else { ui.theme.error },
                        ..Default::default()
                    },
                );
            } else if equipped {
                let tag = Rect::new(rect.right() - 34.0, rect.y + 8.0, 26.0, 18.0);
                plate(tag, 5.0, PAPER, 2.0);
                draw_text_ex(
                    "OK",
                    tag.center().x - 7.0,
                    tag.center().y + 4.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 11,
                        color: INK,
                        ..Default::default()
                    },
                );
            }
        }
    }

    fn draw_upgrades_tab(&self, assets: &AssetManager, ui: &UiManager, progression: &Progression) {
        use crate::ui::{plate, INK, SODIUM};
        for (i, upgrade) in Upgrade::all().iter().enumerate() {
            let rect = self.upgrade_row_rect(i);
            if rect.bottom() < 150.0 || rect.y > screen_height() {
                continue;
            }
            let level = progression.get_upgrade_level(upgrade.category);
            let maxed = level >= upgrade.max_level;
            let cost = upgrade.cost_at_level(level);
            let afford = !maxed && progression.currency() >= cost;

            plate(
                rect,
                12.0,
                if maxed {
                    ui.theme.success
                } else {
                    ui.theme.surface
                },
                3.0,
            );

            // icon chip
            let chip = Rect::new(rect.x + 10.0, rect.y + 9.0, 40.0, 40.0);
            plate(chip, 8.0, INK, 2.0);
            if let Some(tex) =
                assets.art(&format!("upgrade_{}", Self::upgrade_slug(upgrade.category)))
            {
                let d = vec2(28.0, 28.0);
                draw_texture_ex(
                    tex,
                    chip.center().x - d.x / 2.0,
                    chip.center().y - d.y / 2.0,
                    if maxed { INK } else { ui.theme.primary },
                    DrawTextureParams {
                        dest_size: Some(d),
                        ..Default::default()
                    },
                );
            }

            draw_text_ex(
                upgrade.name,
                rect.x + 64.0,
                rect.y + 26.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 22,
                    color: ui.theme.text_primary,
                    ..Default::default()
                },
            );
            draw_text_ex(
                upgrade.description,
                rect.x + 64.0,
                rect.y + 48.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 14,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );

            // level pips
            let pip_size = 10.0;
            let pip_gap = 6.0;
            let total_w = upgrade.max_level as f32 * (pip_size + pip_gap);
            let px0 = rect.right() - 20.0 - total_w;
            for lvl in 0..upgrade.max_level {
                let pr = Rect::new(
                    px0 + lvl as f32 * (pip_size + pip_gap),
                    rect.y + 38.0,
                    pip_size,
                    pip_size,
                );
                plate(
                    pr,
                    3.0,
                    if lvl < level { ui.theme.primary } else { INK },
                    1.5,
                );
            }

            let label = if maxed {
                "MAX".to_string()
            } else {
                format!("{} BOLTS", cost)
            };
            let ld = measure_text(&label, ui.font("condensed-bold"), 17, 1.0);
            draw_text_ex(
                &label,
                rect.right() - 20.0 - ld.width,
                rect.y + 26.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 17,
                    color: if maxed {
                        INK
                    } else if afford {
                        SODIUM
                    } else {
                        ui.theme.error
                    },
                    ..Default::default()
                },
            );
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum DellModel {
    Classic,
    Latitude,
    XPS,
    Precision,
    Inspiron,
    HaliadeEdition,
    Micro,
    Rugged,
    Droplet,
    PrecisionTower,
}

impl DellModel {
    pub fn all() -> Vec<DellModel> {
        vec![
            DellModel::Classic,
            DellModel::Latitude,
            DellModel::XPS,
            DellModel::Precision,
            DellModel::Inspiron,
            DellModel::HaliadeEdition,
            DellModel::Micro,
            DellModel::Rugged,
            DellModel::Droplet,
            DellModel::PrecisionTower,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            DellModel::Classic => "Dell Classic",
            DellModel::Latitude => "Latitude 7490",
            DellModel::XPS => "XPS 13",
            DellModel::Precision => "Precision 5570",
            DellModel::Inspiron => "Inspiron 15",
            DellModel::HaliadeEdition => "Haliade Edition",
            DellModel::Micro => "OptiPlex Micro",
            DellModel::Rugged => "Latitude Rugged",
            DellModel::Droplet => "XPS Droplet",
            DellModel::PrecisionTower => "Precision Tower",
        }
    }

    pub fn is_tower(&self) -> bool {
        matches!(
            self,
            DellModel::Classic | DellModel::Micro | DellModel::PrecisionTower
        )
    }

    // shop price in bolts; None means story-locked, never sold
    pub fn price(&self) -> Option<u64> {
        match self {
            DellModel::Classic => None,
            DellModel::Latitude => Some(600),
            DellModel::XPS => Some(1800),
            DellModel::Precision => None,
            DellModel::Inspiron => Some(1200),
            DellModel::HaliadeEdition => None,
            DellModel::Micro => Some(800),
            DellModel::Rugged => Some(1500),
            DellModel::Droplet => Some(2500),
            DellModel::PrecisionTower => Some(4000),
        }
    }

    pub fn asset_name(&self) -> &'static str {
        match self {
            DellModel::Classic => "classic",
            DellModel::Latitude => "latitude",
            DellModel::XPS => "xps",
            DellModel::Precision => "precision",
            DellModel::Inspiron => "inspiron",
            DellModel::HaliadeEdition => "haliade_edition",
            DellModel::Micro => "micro",
            DellModel::Rugged => "rugged",
            DellModel::Droplet => "droplet",
            DellModel::PrecisionTower => "precision_tower",
        }
    }

    pub fn stats(&self) -> DellStats {
        match self {
            DellModel::Classic => DellStats {
                power: 5,
                speed: 5,
                spin: 5,
            },
            DellModel::Latitude => DellStats {
                power: 6,
                speed: 7,
                spin: 5,
            },
            DellModel::XPS => DellStats {
                power: 7,
                speed: 6,
                spin: 6,
            },
            DellModel::Precision => DellStats {
                power: 8,
                speed: 5,
                spin: 7,
            },
            DellModel::Inspiron => DellStats {
                power: 5,
                speed: 6,
                spin: 8,
            },
            DellModel::HaliadeEdition => DellStats {
                power: 10,
                speed: 10,
                spin: 10,
            },
            DellModel::Micro => DellStats {
                power: 3,
                speed: 8,
                spin: 7,
            },
            DellModel::Rugged => DellStats {
                power: 6,
                speed: 6,
                spin: 6,
            },
            DellModel::Droplet => DellStats {
                power: 5,
                speed: 9,
                spin: 5,
            },
            DellModel::PrecisionTower => DellStats {
                power: 9,
                speed: 4,
                spin: 8,
            },
        }
    }

    pub fn unlock_hint(&self) -> &'static str {
        match self {
            DellModel::Classic => "Starter model",
            DellModel::Latitude => "Reach 50m distance",
            DellModel::XPS => "Score 50,000 in one throw",
            DellModel::Precision => "Complete the recovery",
            DellModel::Inspiron => "Complete 100 throws",
            DellModel::HaliadeEdition => "Complete Haliade Installation",
            DellModel::Micro => "Cheap, small, honest",
            DellModel::Rugged => "Built like a brick, priced like one",
            DellModel::Droplet => "Thin. Suspiciously thin",
            DellModel::PrecisionTower => "Overkill, with a handle",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DellStats {
    pub power: u8,
    pub speed: u8,
    pub spin: u8,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum Equipment {
    CoolingPad,
    SSDUpgrade,
    RAMUpgrade,
    ExternalGPU,
    MechanicalKeyboard,
    TrackpadEnhancer,
    BatteryPack,
    DockingStation,
}

impl Equipment {
    pub fn name(&self) -> &'static str {
        match self {
            Equipment::CoolingPad => "Cooling Pad",
            Equipment::SSDUpgrade => "SSD Upgrade",
            Equipment::RAMUpgrade => "RAM Upgrade",
            Equipment::ExternalGPU => "External GPU",
            Equipment::MechanicalKeyboard => "Mechanical Keyboard",
            Equipment::TrackpadEnhancer => "Trackpad Enhancer",
            Equipment::BatteryPack => "Battery Pack",
            Equipment::DockingStation => "Docking Station",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Equipment::CoolingPad => "❄️",
            Equipment::SSDUpgrade => "💾",
            Equipment::RAMUpgrade => "🧠",
            Equipment::ExternalGPU => "🎮",
            Equipment::MechanicalKeyboard => "⌨️",
            Equipment::TrackpadEnhancer => "🖱️",
            Equipment::BatteryPack => "🔋",
            Equipment::DockingStation => "🔌",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Equipment::CoolingPad => "Reduces thermal throttling during long throws",
            Equipment::SSDUpgrade => "Faster boot and load times",
            Equipment::RAMUpgrade => "More memory for multitasking throws",
            Equipment::ExternalGPU => "Massive graphics boost for particle effects",
            Equipment::MechanicalKeyboard => "Tactile feedback for precise charging",
            Equipment::TrackpadEnhancer => "Smoother aim control",
            Equipment::BatteryPack => "Extended throwing sessions",
            Equipment::DockingStation => "Connect more peripherals",
        }
    }

    pub fn all() -> Vec<Equipment> {
        vec![
            Equipment::CoolingPad,
            Equipment::SSDUpgrade,
            Equipment::RAMUpgrade,
            Equipment::ExternalGPU,
            Equipment::MechanicalKeyboard,
            Equipment::TrackpadEnhancer,
            Equipment::BatteryPack,
            Equipment::DockingStation,
        ]
    }

    pub fn price(&self) -> u64 {
        match self {
            Equipment::CoolingPad => 400,
            Equipment::SSDUpgrade => 600,
            Equipment::RAMUpgrade => 500,
            Equipment::ExternalGPU => 1200,
            Equipment::MechanicalKeyboard => 700,
            Equipment::TrackpadEnhancer => 350,
            Equipment::BatteryPack => 900,
            Equipment::DockingStation => 1500,
        }
    }

    pub fn effect_text(&self) -> &'static str {
        match self {
            Equipment::CoolingPad => "Effect: charge fills 15% faster",
            Equipment::SSDUpgrade => "Effect: full charge 15% sooner",
            Equipment::RAMUpgrade => "Effect: +10% throw score",
            Equipment::ExternalGPU => "Effect: +50% particles",
            Equipment::MechanicalKeyboard => "Effect: steadier aim while charging",
            Equipment::TrackpadEnhancer => "Effect: calmer aim gain",
            Equipment::BatteryPack => "Effect: second mid-air trick",
            Equipment::DockingStation => "Effect: +50% Surfers glide battery",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum Cosmetic {
    HaliadeSticker,
    LinuxSticker,
    RustSticker,
    DuctTape,
    ScratchMarks,
    CustomPaint,
    RGBLighting,
    HolographicSkin,
    GoldenLogo,
    GlitchEffect,
    VisnuxTree,
}

impl Cosmetic {
    pub fn name(&self) -> &'static str {
        match self {
            Cosmetic::HaliadeSticker => "Haliade Sticker",
            Cosmetic::LinuxSticker => "Linux Sticker",
            Cosmetic::RustSticker => "Rust Sticker",
            Cosmetic::DuctTape => "Duct Tape",
            Cosmetic::ScratchMarks => "Battle Scars",
            Cosmetic::CustomPaint => "Custom Paint Job",
            Cosmetic::RGBLighting => "RGB Lighting",
            Cosmetic::HolographicSkin => "Holographic Skin",
            Cosmetic::GoldenLogo => "Golden Logo",
            Cosmetic::GlitchEffect => "Glitch Effect",
            Cosmetic::VisnuxTree => "Visnux Tree",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Cosmetic::HaliadeSticker => "🐧",
            Cosmetic::LinuxSticker => "🐧",
            Cosmetic::RustSticker => "🦀",
            Cosmetic::DuctTape => "🩹",
            Cosmetic::ScratchMarks => "⚔️",
            Cosmetic::CustomPaint => "🎨",
            Cosmetic::RGBLighting => "🌈",
            Cosmetic::HolographicSkin => "✨",
            Cosmetic::GoldenLogo => "💰",
            Cosmetic::GlitchEffect => "📺",
            Cosmetic::VisnuxTree => "T",
        }
    }

    pub fn price(&self) -> u64 {
        match self {
            Cosmetic::HaliadeSticker => 300,
            Cosmetic::LinuxSticker => 300,
            Cosmetic::RustSticker => 300,
            Cosmetic::DuctTape => 150,
            Cosmetic::ScratchMarks => 400,
            Cosmetic::CustomPaint => 800,
            Cosmetic::RGBLighting => 1200,
            Cosmetic::HolographicSkin => 1800,
            Cosmetic::GoldenLogo => 2000,
            Cosmetic::GlitchEffect => 1500,
            // reward-only skin from the tree coin. never sold, price is cosmetic.
            Cosmetic::VisnuxTree => 0,
        }
    }

    pub fn all() -> Vec<Cosmetic> {
        vec![
            Cosmetic::HaliadeSticker,
            Cosmetic::LinuxSticker,
            Cosmetic::RustSticker,
            Cosmetic::DuctTape,
            Cosmetic::ScratchMarks,
            Cosmetic::CustomPaint,
            Cosmetic::RGBLighting,
            Cosmetic::HolographicSkin,
            Cosmetic::GoldenLogo,
            Cosmetic::GlitchEffect,
        ]
    }
}
