use macroquad::prelude::*;

use crate::assets::{AssetManager, DellMood};
use crate::audio::AudioManager;
use crate::game::garage::DellModel;
use crate::game::progression::Progression;
use crate::physics::{PhysicsConfig, ProjectileState};
use crate::settings::Settings;
use crate::ui::{plate, Button, UiManager, INK, PAPER};

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolKind {
    Post,
    Memory,
    Storage,
    Temp,
    Inspect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FaultKind {
    RamLoose,
    RamFaulty,
    RamSlotBad,
    DriveFailed,
    FsCorrupt,
    CableLoose,
    BootOrder,
    Bootloader,
    SecureBoot,
    FanFailed,
    VentsBlocked,
    ThermalPaste,
    PowerCable,
    PsuFailed,
    BoardDamage,
}

impl FaultKind {
    fn tool(self) -> ToolKind {
        match self {
            FaultKind::RamLoose | FaultKind::RamFaulty | FaultKind::RamSlotBad => ToolKind::Memory,
            FaultKind::DriveFailed | FaultKind::FsCorrupt | FaultKind::CableLoose => {
                ToolKind::Storage
            }
            FaultKind::BootOrder | FaultKind::Bootloader | FaultKind::SecureBoot => ToolKind::Post,
            FaultKind::FanFailed | FaultKind::VentsBlocked | FaultKind::ThermalPaste => {
                ToolKind::Temp
            }
            FaultKind::PowerCable | FaultKind::PsuFailed => ToolKind::Inspect,
            FaultKind::BoardDamage => ToolKind::Inspect,
        }
    }

    fn category(self) -> &'static str {
        match self {
            FaultKind::RamLoose | FaultKind::RamFaulty | FaultKind::RamSlotBad => "RAM",
            FaultKind::DriveFailed | FaultKind::FsCorrupt | FaultKind::CableLoose => "Storage",
            FaultKind::BootOrder | FaultKind::Bootloader | FaultKind::SecureBoot => "Boot",
            FaultKind::FanFailed | FaultKind::VentsBlocked | FaultKind::ThermalPaste => "Cooling",
            FaultKind::PowerCable | FaultKind::PsuFailed => "Power",
            FaultKind::BoardDamage => "Hardware",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Fault {
    kind: FaultKind,
    slot: usize,
    fixed: bool,
    stage: u8,
    revealed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Component {
    RamSlot(usize),
    Fan,
    Vents,
    Drive,
    Cable,
    Psu,
    PowerBtn,
    Motherboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RepairPhase {
    Working,
    Testing,
    Throwing,
    Celebrate,
}

const CUSTOMERS: [&str; 7] = [
    "Sam",
    "Priya",
    "Customer (urgent)",
    "Uncle Ron",
    "Helpdesk",
    "A. Person",
    "IT (again)",
];

const SLOT_NAMES: [char; 3] = ['A', 'B', 'C'];

pub fn fault_count(level: u32) -> usize {
    1 + (level / 5).min(3) as usize
}

fn pick_model() -> DellModel {
    let roll: u32 = rand::gen_range(0, 100);
    let commons = [
        DellModel::Classic,
        DellModel::Latitude,
        DellModel::Inspiron,
        DellModel::Micro,
    ];
    let uncommons = [DellModel::XPS, DellModel::Rugged, DellModel::Droplet];
    let rares = [
        DellModel::Precision,
        DellModel::PrecisionTower,
        DellModel::HaliadeEdition,
    ];
    if roll < 55 {
        commons[rand::gen_range(0, commons.len())]
    } else if roll < 85 {
        uncommons[rand::gen_range(0, uncommons.len())]
    } else {
        rares[rand::gen_range(0, rares.len())]
    }
}

fn report_for(kind: FaultKind, difficulty: u32) -> &'static str {
    // higher shifts sometimes get the useless report. it worked yesterday.
    if difficulty >= 8 && rand::gen_range(0.0_f32, 1.0) < 0.18 {
        return "It worked yesterday. I changed nothing.";
    }
    match kind.category() {
        "RAM" => "It crashes when it feels like it.",
        "Storage" => "It makes a clicking noise.",
        "Boot" => "It worked yesterday. I changed nothing.",
        "Cooling" => "Sounds like a jet. Smells warm.",
        "Power" => "It stopped after the update.",
        _ => "It is slow. And loud. And slow.",
    }
}

fn generate_faults(difficulty: u32) -> Vec<Fault> {
    let pool = [
        FaultKind::RamLoose,
        FaultKind::RamFaulty,
        FaultKind::RamSlotBad,
        FaultKind::DriveFailed,
        FaultKind::FsCorrupt,
        FaultKind::CableLoose,
        FaultKind::BootOrder,
        FaultKind::Bootloader,
        FaultKind::SecureBoot,
        FaultKind::FanFailed,
        FaultKind::VentsBlocked,
        FaultKind::ThermalPaste,
        FaultKind::PowerCable,
        FaultKind::PsuFailed,
    ];
    let n = fault_count(difficulty);
    let mut faults: Vec<Fault> = Vec::new();
    let mut used_slots: Vec<usize> = Vec::new();
    let mut guard = 0;
    while faults.len() < n && guard < 64 {
        guard += 1;
        let kind = pool[rand::gen_range(0, pool.len())];
        if faults.iter().any(|f| f.kind == kind) {
            continue;
        }
        let mut slot = 0usize;
        if matches!(
            kind,
            FaultKind::RamLoose | FaultKind::RamFaulty | FaultKind::RamSlotBad
        ) {
            slot = rand::gen_range(0, 3);
            if used_slots.contains(&slot) {
                continue;
            }
            used_slots.push(slot);
        }
        faults.push(Fault {
            kind,
            slot,
            fixed: false,
            stage: 0,
            revealed: false,
        });
    }
    let doomed_chance = 0.18 + (difficulty as f32 * 0.002).min(0.10);
    if rand::gen_range(0.0_f32, 1.0) < doomed_chance {
        faults.push(Fault {
            kind: FaultKind::BoardDamage,
            slot: 0,
            fixed: false,
            stage: 0,
            revealed: false,
        });
    }
    faults
}

struct Machine {
    model: DellModel,
    customer: &'static str,
    report: &'static str,
    faults: Vec<Fault>,
    patience: f32,
    patience_max: f32,
}

impl Machine {
    fn all_fixed(&self) -> bool {
        self.faults.iter().all(|f| f.fixed)
    }

    fn has_board_damage(&self) -> bool {
        self.faults.iter().any(|f| f.kind == FaultKind::BoardDamage)
    }

    fn board_revealed(&self) -> bool {
        self.faults
            .iter()
            .any(|f| f.kind == FaultKind::BoardDamage && f.revealed)
    }
}

fn generate_machine(difficulty: u32) -> Machine {
    let faults = generate_faults(difficulty);
    let first_kind = faults
        .first()
        .map(|f| f.kind)
        .unwrap_or(FaultKind::RamLoose);
    let patience_max = (150.0 - difficulty as f32 * 2.0).max(80.0);
    Machine {
        model: pick_model(),
        customer: CUSTOMERS[rand::gen_range(0, CUSTOMERS.len())],
        report: report_for(first_kind, difficulty),
        faults,
        patience: patience_max,
        patience_max,
    }
}

fn diagnosis_line(f: &Fault) -> String {
    match f.kind {
        FaultKind::RamLoose => format!("Memory slot {}: stick loose", SLOT_NAMES[f.slot]),
        FaultKind::RamFaulty => format!("Memory slot {}: module faulty", SLOT_NAMES[f.slot]),
        FaultKind::RamSlotBad => {
            format!("Memory slot {}: slot itself dodgy", SLOT_NAMES[f.slot])
        }
        FaultKind::DriveFailed => "Storage: drive dead".to_string(),
        FaultKind::FsCorrupt => "Storage: filesystem corrupted".to_string(),
        FaultKind::CableLoose => "Storage: data cable loose".to_string(),
        FaultKind::BootOrder => "Boot: wrong boot order".to_string(),
        FaultKind::Bootloader => "Boot: bootloader missing".to_string(),
        FaultKind::SecureBoot => "Boot: secure boot refuses to play".to_string(),
        FaultKind::FanFailed => "Cooling: fan failed".to_string(),
        FaultKind::VentsBlocked => "Cooling: vents full of dust".to_string(),
        FaultKind::ThermalPaste => "Cooling: thermal paste gave up".to_string(),
        FaultKind::PowerCable => "Power: cable loose".to_string(),
        FaultKind::PsuFailed => "Power: PSU failed".to_string(),
        FaultKind::BoardDamage => "Board: liquid damage. Toast.".to_string(),
    }
}

pub struct RepairDells {
    machine: Machine,
    phase: RepairPhase,
    paused: bool,
    return_to_hub: bool,
    boot_open: bool,
    boot_order: Vec<&'static str>,
    secure_boot: bool,
    terminal: Vec<String>,
    message: String,
    message_timer: f32,
    busy: f32,
    test_timer: f32,
    test_stage: u8,
    celebrate_timer: f32,
    machine_elapsed: f32,
    throw_proj: Option<ProjectileState>,
    throw_timer: f32,
    throw_sound_done: bool,
    pile_count: u32,
    repaired_shift: u64,
    discarded_shift: u64,
    earned_shift: u64,
    pause_button: Button,
    resume_button: Button,
    quit_button: Button,
    tool_buttons: Vec<(ToolKind, Button)>,
    buy_button: Button,
    test_button: Button,
    throw_button: Button,
    boot_row_buttons: Vec<Button>,
    secure_button: Button,
    reinstall_button: Button,
    boot_close_button: Button,
}

impl RepairDells {
    pub fn new() -> Self {
        let tool = |label: &str| Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), label);
        Self {
            machine: generate_machine(0),
            phase: RepairPhase::Working,
            paused: false,
            return_to_hub: false,
            boot_open: false,
            boot_order: vec!["Internal Drive", "Windows Boot Manager", "USB"],
            secure_boot: false,
            terminal: Vec::new(),
            message: String::new(),
            message_timer: 0.0,
            busy: 0.0,
            test_timer: 0.0,
            test_stage: 0,
            celebrate_timer: 0.0,
            machine_elapsed: 0.0,
            throw_proj: None,
            throw_timer: 0.0,
            throw_sound_done: false,
            pile_count: 0,
            repaired_shift: 0,
            discarded_shift: 0,
            earned_shift: 0,
            pause_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "").ghost(),
            resume_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Resume"),
            quit_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "Quit to hub"),
            tool_buttons: vec![
                (ToolKind::Post, tool("POST")),
                (ToolKind::Memory, tool("MEMORY")),
                (ToolKind::Storage, tool("STORAGE")),
                (ToolKind::Temp, tool("TEMP")),
                (ToolKind::Inspect, tool("INSPECT")),
            ],
            buy_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "BUY 3 SPARE (75)"),
            test_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "TEST / POWER ON"),
            throw_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "THROW AWAY").danger(),
            boot_row_buttons: vec![
                Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), ""),
                Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), ""),
                Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), ""),
            ],
            secure_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), ""),
            reinstall_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "REINSTALL BOOTLOADER"),
            boot_close_button: Button::new(Rect::new(0.0, 0.0, 10.0, 10.0), "CLOSE"),
        }
    }

    pub fn reset(&mut self, progression: &Progression) {
        *self = Self::new();
        self.pile_count = 0;
        self.repaired_shift = 0;
        self.discarded_shift = 0;
        self.earned_shift = 0;
        let difficulty = progression.statistics.machines_repaired as u32;
        self.machine = generate_machine(difficulty);
        self.arrival_lines();
    }

    pub fn should_return(&self) -> bool {
        self.return_to_hub
    }

    fn arrival_lines(&mut self) {
        self.terminal.clear();
        self.log(format!("New machine: {}", self.machine.model.name()));
        self.log(format!("Customer {} reports:", self.machine.customer));
        self.log(format!("\"{}\"", self.machine.report));
        self.log("Run diagnostics. Then fix things.".to_string());
    }

    fn log(&mut self, line: String) {
        self.terminal.push(line);
        if self.terminal.len() > 9 {
            self.terminal.drain(0..self.terminal.len() - 9);
        }
    }

    fn say(&mut self, msg: &str) {
        self.message = msg.to_string();
        self.message_timer = 3.2;
    }

    fn reveal(&mut self, idx: usize, progression: &mut Progression) {
        if !self.machine.faults[idx].revealed {
            self.machine.faults[idx].revealed = true;
            progression.statistics.faults_diagnosed += 1;
            progression.save_data.statistics.faults_diagnosed += 1;
        }
    }

    fn find_fault(&self, kinds: &[FaultKind]) -> Option<usize> {
        self.machine
            .faults
            .iter()
            .position(|f| kinds.contains(&f.kind) && !f.fixed)
    }

    fn install_part(
        &mut self,
        idx: usize,
        progression: &mut Progression,
        audio: &mut AudioManager,
        what: &str,
    ) {
        if progression.save_data.repair_parts > 0 {
            progression.save_data.repair_parts -= 1;
            progression.statistics.parts_consumed += 1;
            progression.save_data.statistics.parts_consumed += 1;
            self.machine.faults[idx].fixed = true;
            self.machine.faults[idx].stage = 0;
            self.say(&format!("{what} installed. Clicking sounds engaged."));
            audio.play_sound("upgrade");
        } else {
            self.say("No spare left. Buy parts on the left panel.");
            audio.play_sound("error_beep");
        }
    }

    fn click_component(
        &mut self,
        comp: Component,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        // moving a stick out of a dodgy slot beats reseating it forever
        if let Component::RamSlot(clicked) = comp {
            if let Some(bad) = self
                .machine
                .faults
                .iter()
                .position(|f| f.kind == FaultKind::RamSlotBad && f.stage == 1 && !f.fixed)
            {
                if clicked != self.machine.faults[bad].slot {
                    self.machine.faults[bad].fixed = true;
                    self.machine.faults[bad].stage = 0;
                    self.say("Stick moved to a good slot. Memory test will tell.");
                    audio.play_sound("upgrade");
                    return;
                }
            }
        }

        let kinds: &[FaultKind] = match comp {
            Component::RamSlot(_) => &[
                FaultKind::RamLoose,
                FaultKind::RamFaulty,
                FaultKind::RamSlotBad,
            ],
            Component::Fan => &[FaultKind::FanFailed, FaultKind::ThermalPaste],
            Component::Vents => &[FaultKind::VentsBlocked],
            Component::Drive => &[FaultKind::DriveFailed, FaultKind::FsCorrupt],
            Component::Cable => &[FaultKind::CableLoose],
            Component::Psu => &[FaultKind::PowerCable, FaultKind::PsuFailed],
            Component::PowerBtn | Component::Motherboard => &[],
        };
        let Some(idx) = self.find_fault(kinds) else {
            match comp {
                Component::PowerBtn => {
                    self.boot_open = true;
                    self.reveal_boot_faults(progression);
                    audio.play_sound("menu_select");
                }
                Component::Motherboard => {
                    if self.machine.board_revealed() {
                        self.say("Board is toast. Throw it or keep staring at it.");
                    } else {
                        self.say("A big rectangle. Very technical.");
                    }
                }
                _ => self.say("That part holds. Suspicious."),
            }
            return;
        };
        // ram faults only bite on their own slot
        if let Component::RamSlot(clicked) = comp {
            if self.machine.faults[idx].slot != clicked {
                self.say("That stick holds. Memory test says fine.");
                return;
            }
        }
        self.reveal(idx, progression);
        let kind = self.machine.faults[idx].kind;
        let stage = self.machine.faults[idx].stage;
        match kind {
            FaultKind::RamLoose => {
                self.machine.faults[idx].fixed = true;
                self.say("Reseated. It clicks now. Good sign.");
                audio.play_sound("menu_select");
            }
            FaultKind::RamFaulty if stage == 0 => {
                self.machine.faults[idx].stage = 1;
                self.say("Bad stick out. Click the slot again for a spare.");
                audio.play_sound("menu_navigate");
            }
            FaultKind::RamFaulty => {
                let slot = self.machine.faults[idx].slot;
                self.install_part(
                    idx,
                    progression,
                    audio,
                    &format!("Spare stick (slot {})", SLOT_NAMES[slot]),
                );
            }
            FaultKind::RamSlotBad if stage == 0 => {
                self.machine.faults[idx].stage = 1;
                self.say("Reseat did nothing. The slot is dodgy. Click a free slot to move it.");
                audio.play_sound("error_beep");
            }
            FaultKind::DriveFailed if stage == 0 => {
                self.machine.faults[idx].stage = 1;
                self.say("Dead drive out. Click the bay for a spare.");
                audio.play_sound("menu_navigate");
            }
            FaultKind::DriveFailed => self.install_part(idx, progression, audio, "Spare drive"),
            FaultKind::FsCorrupt => {
                self.machine.faults[idx].fixed = true;
                self.say("Filesystem repaired. Emotional support not included.");
                audio.play_sound("upgrade");
            }
            FaultKind::CableLoose => {
                self.machine.faults[idx].fixed = true;
                self.say("Cable reseated. Drive detected. Finally.");
                audio.play_sound("menu_select");
            }
            FaultKind::FanFailed if stage == 0 => {
                self.machine.faults[idx].stage = 1;
                self.say("Dead fan out. Click the mount for a spare fan.");
                audio.play_sound("menu_navigate");
            }
            FaultKind::FanFailed => self.install_part(idx, progression, audio, "Spare fan"),
            FaultKind::VentsBlocked => {
                self.machine.faults[idx].fixed = true;
                self.say("Dust city cleared. It can breathe again.");
                audio.play_sound("fan_spin");
            }
            FaultKind::ThermalPaste => {
                self.machine.faults[idx].fixed = true;
                self.say("Fresh paste applied. Temperatures pending judgment.");
                audio.play_sound("upgrade");
            }
            FaultKind::PowerCable => {
                self.machine.faults[idx].fixed = true;
                self.say("Power cable seated. It lives. Maybe.");
                audio.play_sound("menu_select");
            }
            FaultKind::PsuFailed if stage == 0 => {
                self.machine.faults[idx].stage = 1;
                self.say("Dead PSU out. Click the bay for a spare.");
                audio.play_sound("menu_navigate");
            }
            FaultKind::PsuFailed => self.install_part(idx, progression, audio, "Spare PSU"),
            _ => {}
        }
    }

    fn reveal_boot_faults(&mut self, progression: &mut Progression) {
        for i in 0..self.machine.faults.len() {
            if matches!(
                self.machine.faults[i].kind,
                FaultKind::BootOrder | FaultKind::Bootloader | FaultKind::SecureBoot
            ) {
                // boot facts belong in the boot panel. the order in there
                // already shows what is wrong.
                self.reveal(i, progression);
            }
        }
    }

    fn use_tool(
        &mut self,
        tool: ToolKind,
        progression: &mut Progression,
        audio: &mut AudioManager,
    ) {
        self.busy = 0.7;
        audio.play_sound("menu_navigate");
        let name = match tool {
            ToolKind::Post => "POST",
            ToolKind::Memory => "MEMORY",
            ToolKind::Storage => "STORAGE",
            ToolKind::Temp => "TEMPERATURE",
            ToolKind::Inspect => "INSPECT",
        };
        self.log(format!("> {name} diagnostic running"));
        let mut found = 0;
        // POST is vague first, honest second. the board takes time to confess.
        let post_count = self
            .machine
            .faults
            .iter()
            .filter(|f| f.revealed && f.kind.tool() == ToolKind::Post)
            .count();
        for i in 0..self.machine.faults.len() {
            let f = &self.machine.faults[i];
            let hit = match tool {
                ToolKind::Post => f.kind.tool() == ToolKind::Post,
                ToolKind::Memory => {
                    f.kind == FaultKind::RamLoose
                        || f.kind == FaultKind::RamFaulty
                        || f.kind == FaultKind::RamSlotBad
                }
                ToolKind::Storage => matches!(
                    f.kind,
                    FaultKind::DriveFailed | FaultKind::FsCorrupt | FaultKind::CableLoose
                ),
                ToolKind::Temp => matches!(
                    f.kind,
                    FaultKind::FanFailed | FaultKind::VentsBlocked | FaultKind::ThermalPaste
                ),
                ToolKind::Inspect => matches!(
                    f.kind,
                    FaultKind::PowerCable | FaultKind::PsuFailed | FaultKind::BoardDamage
                ),
            };
            let hit = hit
                && !(tool == ToolKind::Post && f.kind == FaultKind::BoardDamage && post_count == 0);
            if hit && !f.revealed {
                self.reveal(i, progression);
                found += 1;
            }
        }
        // board damage only confesses to a second POST or a proper inspection
        if tool == ToolKind::Post {
            if let Some(bi) = self
                .machine
                .faults
                .iter()
                .position(|f| f.kind == FaultKind::BoardDamage)
            {
                if post_count >= 1 && !self.machine.faults[bi].revealed {
                    self.reveal(bi, progression);
                    found += 1;
                    self.log("POST: board damage suspected. Smells expensive.".to_string());
                }
            }
        }
        if found == 0 {
            self.log("No fault found here. Concerning.".to_string());
        } else {
            self.log(format!("{found} issue(s) confirmed. See diagnosis."));
        }
    }

    fn resolve_test(&mut self, progression: &mut Progression, audio: &mut AudioManager) {
        if self.machine.all_fixed() {
            let fixed_n = self.machine.faults.len() as u64;
            let time_bonus = (self.machine.patience / self.machine.patience_max * 120.0) as u64;
            let payout =
                (self.machine.model.price().unwrap_or(300) / 2 + fixed_n * 40 + time_bonus).max(80);
            progression.add_currency(payout);
            progression.statistics.machines_repaired += 1;
            progression.save_data.statistics.machines_repaired += 1;
            progression.statistics.repair_streak += 1;
            progression.save_data.statistics.repair_streak += 1;
            let streak = progression.statistics.repair_streak;
            if streak > progression.statistics.best_repair_streak {
                progression.statistics.best_repair_streak = streak;
                progression.save_data.statistics.best_repair_streak = streak;
            }
            progression.statistics.total_repair_seconds += self.machine_elapsed as f64;
            progression.save_data.statistics.total_repair_seconds += self.machine_elapsed as f64;
            self.repaired_shift += 1;
            self.earned_shift += payout;
            self.say(&format!("FIXED. Paid {payout} bolts. It boots."));
            audio.play_sound("success_chime");
            self.phase = RepairPhase::Celebrate;
            self.celebrate_timer = 1.4;
        } else {
            // a failed test names one remaining problem. POST failed. again.
            if let Some(i) = self.machine.faults.iter().position(|f| !f.fixed) {
                self.reveal(i, progression);
                let line = diagnosis_line(&self.machine.faults[i]);
                self.log(format!("POST failed. {line}"));
                self.say("POST failed. Again. Check the diagnosis panel.");
            }
            self.machine.patience = (self.machine.patience - 6.0).max(1.0);
            audio.play_sound("error_beep");
            self.phase = RepairPhase::Working;
        }
    }

    fn finish_discard(&mut self, progression: &mut Progression, audio: &mut AudioManager) {
        let salvage: u64 = if self.machine.has_board_damage() {
            40
        } else {
            15
        };
        progression.add_currency(salvage);
        progression.statistics.machines_discarded += 1;
        progression.save_data.statistics.machines_discarded += 1;
        progression.statistics.repair_streak = 0;
        progression.save_data.statistics.repair_streak = 0;
        self.discarded_shift += 1;
        self.pile_count += 1;
        let lines = [
            "Beyond economical repair.",
            "The Dell has been released.",
            "Warranty status: good luck.",
            "It was never going to boot.",
            "Disposed of. The pile grows.",
        ];
        self.say(lines[rand::gen_range(0, lines.len())]);
        self.log(format!("Discarded. Salvage {salvage} bolts."));
        audio.play_sound("throw_heavy");
        self.phase = RepairPhase::Celebrate;
        self.celebrate_timer = 1.2;
        self.throw_proj = None;
    }

    fn next_machine(&mut self, progression: &Progression) {
        let difficulty = progression.statistics.machines_repaired as u32;
        self.machine = generate_machine(difficulty);
        self.boot_order = vec!["Internal Drive", "Windows Boot Manager", "USB"];
        if self
            .machine
            .faults
            .iter()
            .any(|f| f.kind == FaultKind::BootOrder)
        {
            self.boot_order = vec!["USB", "Internal Drive", "Windows Boot Manager"];
        }
        self.secure_boot = self
            .machine
            .faults
            .iter()
            .any(|f| f.kind == FaultKind::SecureBoot);
        self.boot_open = false;
        self.machine_elapsed = 0.0;
        self.phase = RepairPhase::Working;
        self.arrival_lines();
    }

    // ---- layout ----

    fn left_panel(&self) -> Rect {
        Rect::new(16.0, 78.0, 292.0, (screen_height() - 150.0).max(360.0))
    }

    fn bench_panel(&self) -> Rect {
        let x = 324.0;
        let w = (screen_width() - x - 372.0).max(420.0);
        Rect::new(x, 78.0, w, (screen_height() - 150.0).max(360.0))
    }

    fn right_panel(&self) -> Rect {
        let w = 340.0;
        Rect::new(
            screen_width() - w - 16.0,
            78.0,
            w,
            (screen_height() - 150.0).max(360.0),
        )
    }

    fn motherboard(&self) -> Rect {
        let b = self.bench_panel();
        Rect::new(b.x + 24.0, b.y + 292.0, b.w - 48.0, b.h - 322.0)
    }

    fn ram_slot_rect(&self, i: usize) -> Rect {
        let mb = self.motherboard();
        Rect::new(mb.x + 16.0 + i as f32 * 54.0, mb.y + 16.0, 42.0, 108.0)
    }

    fn fan_rect(&self) -> Rect {
        let mb = self.motherboard();
        Rect::new(mb.x + 196.0, mb.y + 16.0, 92.0, 92.0)
    }

    fn vents_rect(&self) -> Rect {
        let mb = self.motherboard();
        Rect::new(mb.x + 196.0, mb.y + 120.0, 200.0, 30.0)
    }

    fn drive_rect(&self) -> Rect {
        let mb = self.motherboard();
        Rect::new(mb.right() - 140.0, mb.y + 16.0, 124.0, 64.0)
    }

    fn cable_rect(&self) -> Rect {
        let mb = self.motherboard();
        Rect::new(mb.right() - 140.0, mb.y + 92.0, 124.0, 28.0)
    }

    fn psu_rect(&self) -> Rect {
        let mb = self.motherboard();
        Rect::new(mb.x + 16.0, mb.bottom() - 52.0, 150.0, 36.0)
    }

    fn power_rect(&self) -> Rect {
        let mb = self.motherboard();
        Rect::new(mb.right() - 60.0, mb.bottom() - 60.0, 44.0, 44.0)
    }

    fn component_rect(&self, comp: Component) -> Rect {
        match comp {
            Component::RamSlot(i) => self.ram_slot_rect(i),
            Component::Fan => self.fan_rect(),
            Component::Vents => self.vents_rect(),
            Component::Drive => self.drive_rect(),
            Component::Cable => self.cable_rect(),
            Component::Psu => self.psu_rect(),
            Component::PowerBtn => self.power_rect(),
            Component::Motherboard => self.motherboard(),
        }
    }

    fn tool_rect(&self, idx: usize) -> Rect {
        let p = self.right_panel();
        let col = idx % 2;
        let row = idx / 2;
        if idx == 4 {
            return Rect::new(p.x + 12.0, p.y + 44.0 + 2.0 * 48.0, p.w - 24.0, 40.0);
        }
        Rect::new(
            p.x + 12.0 + col as f32 * ((p.w - 24.0) / 2.0 + 8.0),
            p.y + 44.0 + row as f32 * 48.0,
            (p.w - 32.0) / 2.0,
            40.0,
        )
    }

    fn boot_panel_rect(&self) -> Rect {
        Rect::new(
            screen_width() / 2.0 - 280.0,
            screen_height() / 2.0 - 200.0,
            560.0,
            400.0,
        )
    }

    fn layout_buttons(&mut self) {
        let s = 1.0_f32;
        self.pause_button.rect = Rect::new(screen_width() - 80.0 * s, 16.0, 56.0, 44.0);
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
        let tool_rects: Vec<Rect> = (0..self.tool_buttons.len())
            .map(|i| self.tool_rect(i))
            .collect();
        for ((_, btn), rect) in self.tool_buttons.iter_mut().zip(tool_rects) {
            btn.rect = rect;
        }
        let left = self.left_panel();
        self.buy_button.rect = Rect::new(left.x + 16.0, left.y + 170.0, left.w - 32.0, 42.0);
        let bar_y = screen_height() - 60.0;
        self.test_button.rect = Rect::new(screen_width() - 340.0, bar_y, 160.0, 44.0);
        self.throw_button.rect = Rect::new(screen_width() - 164.0, bar_y, 150.0, 44.0);
        if self.boot_open {
            let p = self.boot_panel_rect();
            for (i, btn) in self.boot_row_buttons.iter_mut().enumerate() {
                btn.rect = Rect::new(p.x + 24.0, p.y + 84.0 + i as f32 * 52.0, p.w - 48.0, 44.0);
                btn.label = self.boot_order[i].to_string();
            }
            self.secure_button.rect = Rect::new(p.x + 24.0, p.y + 252.0, p.w - 48.0, 44.0);
            self.secure_button.label = format!(
                "SECURE BOOT: {}",
                if self.secure_boot { "ON" } else { "OFF" }
            );
            self.reinstall_button.rect = Rect::new(p.x + 24.0, p.y + 308.0, 260.0, 44.0);
            self.boot_close_button.rect = Rect::new(p.right() - 170.0, p.y + 308.0, 146.0, 44.0);
        }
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
        if self.busy > 0.0 {
            self.busy -= dt;
        }

        if self.paused {
            let mouse = mouse_pos();
            // second ESC leaves the shift, same as the thrower leaving the throw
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

        if self.boot_open && settings.controls.menu_key.pressed() {
            self.boot_open = false;
            return;
        }

        if self.pause_button.update(dt, mouse_pos())
            || settings.controls.pause_key.pressed()
            || settings.controls.menu_key.pressed()
        {
            self.paused = true;
            return;
        }

        match self.phase {
            RepairPhase::Testing => {
                self.test_timer += dt;
                if self.test_stage == 0 && self.test_timer > 0.4 {
                    self.test_stage = 1;
                    self.log("POST...".to_string());
                } else if self.test_stage == 1 && self.test_timer > 0.8 {
                    self.test_stage = 2;
                    self.log("Memory check...".to_string());
                } else if self.test_stage == 2 && self.test_timer > 1.2 {
                    self.test_stage = 3;
                    self.log("Fans spin up...".to_string());
                }
                if self.test_timer >= 1.6 {
                    self.resolve_test(progression, audio);
                }
            }
            RepairPhase::Throwing => {
                self.throw_timer += dt;
                let ground_y = screen_height() - 78.0;
                let config = PhysicsConfig::default();
                if let Some(proj) = &mut self.throw_proj {
                    proj.update(dt, &config, ground_y);
                    if proj.bounced_this_update {
                        if !self.throw_sound_done {
                            audio.play_sound_with_volume("throw_heavy", 0.35);
                            self.throw_sound_done = true;
                        } else {
                            audio.play_sound_with_volume("bounce", 0.6);
                        }
                    }
                    let settled = !proj.is_moving() && !proj.bouncing && self.throw_timer > 1.2;
                    if self.throw_timer > 2.4 || settled {
                        self.finish_discard(progression, audio);
                    }
                }
            }
            RepairPhase::Celebrate => {
                self.celebrate_timer -= dt;
                if self.celebrate_timer <= 0.0 {
                    self.next_machine(progression);
                }
            }
            RepairPhase::Working => {
                self.machine_elapsed += dt;
                self.machine.patience -= dt;
                if self.machine.patience <= 0.0 {
                    progression.statistics.repair_streak = 0;
                    progression.save_data.statistics.repair_streak = 0;
                    self.say("Customer took it elsewhere. Rude.");
                    self.log("Machine left. Unpaid. Classic.".to_string());
                    self.phase = RepairPhase::Celebrate;
                    self.celebrate_timer = 1.2;
                    return;
                }

                if self.boot_open {
                    self.update_boot(progression, audio);
                    return;
                }
                if self.busy > 0.0 {
                    return;
                }

                let mouse = mouse_pos();
                for (i, (kind, btn)) in self.tool_buttons.iter_mut().enumerate() {
                    let k = *kind;
                    if btn.update(dt, mouse) {
                        self.use_tool(k, progression, audio);
                        let _ = i;
                        return;
                    }
                }
                if self.buy_button.update(dt, mouse) {
                    if progression.spend_currency(75) {
                        progression.save_data.repair_parts += 3;
                        self.say("3 spare parts added. Fridge is full.");
                        audio.play_sound("upgrade");
                    } else {
                        self.say("Not enough bolts for parts.");
                        audio.play_sound("error_beep");
                    }
                    return;
                }
                if self.test_button.update(dt, mouse) {
                    self.phase = RepairPhase::Testing;
                    self.test_timer = 0.0;
                    self.test_stage = 0;
                    audio.play_sound("fan_spin");
                    return;
                }
                if self.throw_button.update(dt, mouse) {
                    let b = self.bench_panel();
                    let start = Vec2::new(b.center().x, b.y + 130.0);
                    self.throw_proj =
                        Some(ProjectileState::new(start, -0.75, 1600.0, 2.5, 110.0, 90.0));
                    self.throw_timer = 0.0;
                    self.throw_sound_done = false;
                    self.phase = RepairPhase::Throwing;
                    return;
                }

                if !is_mouse_button_released(MouseButton::Left) {
                    return;
                }
                let comps = [
                    Component::PowerBtn,
                    Component::RamSlot(0),
                    Component::RamSlot(1),
                    Component::RamSlot(2),
                    Component::Fan,
                    Component::Vents,
                    Component::Drive,
                    Component::Cable,
                    Component::Psu,
                    Component::Motherboard,
                ];
                for comp in comps {
                    if self.component_rect(comp).contains(mouse) {
                        self.click_component(comp, progression, audio);
                        return;
                    }
                }
            }
        }
    }

    fn update_boot(&mut self, progression: &mut Progression, audio: &mut AudioManager) {
        let _ = progression;
        let mouse = mouse_pos();
        let dt = get_frame_time();
        for i in 0..self.boot_row_buttons.len() {
            if self.boot_row_buttons[i].update(dt, mouse) {
                let entry = self.boot_order.remove(i);
                self.boot_order.insert(0, entry);
                if let Some(fi) = self
                    .machine
                    .faults
                    .iter()
                    .position(|f| f.kind == FaultKind::BootOrder && !f.fixed)
                {
                    if self.boot_order[0] == "Internal Drive" {
                        self.machine.faults[fi].fixed = true;
                        self.say("Boot order fixed. Internal drive first. Sanity restored.");
                        audio.play_sound("upgrade");
                    } else {
                        self.say("Boot order shuffled. Still wrong.");
                    }
                } else {
                    self.say("Boot order shuffled. It boots anyway. Somehow.");
                }
                return;
            }
        }
        if self.secure_button.update(dt, mouse) {
            self.secure_boot = !self.secure_boot;
            if let Some(fi) = self
                .machine
                .faults
                .iter()
                .position(|f| f.kind == FaultKind::SecureBoot && !f.fixed)
            {
                if !self.secure_boot {
                    self.machine.faults[fi].fixed = true;
                    self.say("Secure boot off. Haliade can enter the chat.");
                    audio.play_sound("upgrade");
                }
            }
            return;
        }
        if self.reinstall_button.update(dt, mouse) {
            if let Some(fi) = self
                .machine
                .faults
                .iter()
                .position(|f| f.kind == FaultKind::Bootloader && !f.fixed)
            {
                self.machine.faults[fi].fixed = true;
                self.say("Bootloader reinstalled. Limine approves, probably.");
                audio.play_sound("upgrade");
            } else {
                self.say("Bootloader already fine. Pretending to work.");
            }
            return;
        }
        if self.boot_close_button.update(dt, mouse) {
            self.boot_open = false;
        }
    }

    pub fn draw(
        &self,
        assets: &AssetManager,
        ui: &UiManager,
        progression: &Progression,
        player_model: DellModel,
    ) {
        use crate::ui::{plate_colored, INK, PANEL, PAPER};

        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );
        let t = self.time_now();
        let _ = t;

        // header
        draw_text_ex(
            "REPAIR DELLS",
            24.0,
            42.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 34,
                color: ui.theme.primary,
                ..Default::default()
            },
        );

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

        // left panel: shift stats, queue, parts, pile
        let left = self.left_panel();
        plate(left, 12.0, PANEL, 3.0);
        let mut ly = left.y + 30.0;
        self.panel_title(ui, "SHIFT", left.x + 16.0, ly);
        ly += 28.0;
        let stats: [(&str, String); 5] = [
            ("Repaired", self.repaired_shift.to_string()),
            ("Discarded", self.discarded_shift.to_string()),
            ("Streak", progression.statistics.repair_streak.to_string()),
            ("Earned", format!("{} bolts", self.earned_shift)),
            (
                "Spare parts",
                progression.save_data.repair_parts.to_string(),
            ),
        ];
        for (label, value) in &stats {
            draw_text_ex(
                label,
                left.x + 16.0,
                ly,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 15,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
            let vd = measure_text(value, ui.font("condensed-bold"), 17, 1.0);
            draw_text_ex(
                value,
                left.right() - 16.0 - vd.width,
                ly,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 17,
                    color: PAPER,
                    ..Default::default()
                },
            );
            ly += 24.0;
        }
        self.buy_button
            .draw(&ui.theme, ui.font("condensed-bold"), 16.0);
        ly += 14.0;
        self.panel_title(ui, "QUEUE", left.x + 16.0, ly);
        ly += 20.0;
        let queue_models = [DellModel::Latitude, DellModel::XPS, DellModel::Micro];
        for (i, m) in queue_models.iter().enumerate() {
            let c = vec2(left.x + 44.0 + i as f32 * 92.0, ly + 34.0);
            assets.draw_dell_sprite(
                *m,
                DellMood::Calm,
                c,
                vec2(64.0, 54.0),
                0.0,
                Color::new(1.0, 1.0, 1.0, 0.85),
            );
        }
        // thrown pile at the panel floor
        let pile_y = left.bottom() - 8.0;
        for i in 0..(self.pile_count.min(8) as usize) {
            let c = vec2(
                left.x + 48.0 + (i % 4) as f32 * 72.0,
                pile_y - 26.0 - (i / 4) as f32 * 34.0,
            );
            assets.draw_dell_sprite(
                DellModel::Classic,
                DellMood::Ko,
                c,
                vec2(58.0, 48.0),
                (i as f32 * 0.7).sin().abs() * 0.8,
                Color::new(0.7, 0.7, 0.75, 0.9),
            );
        }
        draw_text_ex(
            &format!("thrown pile: {}", self.pile_count),
            left.x + 16.0,
            pile_y + 14.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 12,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );

        // bench
        let bench = self.bench_panel();
        plate(bench, 12.0, PANEL, 3.0);
        // customer plate
        let head = Rect::new(bench.x + 16.0, bench.y + 12.0, bench.w - 32.0, 52.0);
        plate(head, 10.0, INK, 2.0);
        draw_text_ex(
            &format!("{} - {}", self.machine.model.name(), self.machine.customer),
            head.x + 14.0,
            head.y + 26.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 22,
                color: PAPER,
                ..Default::default()
            },
        );
        draw_text_ex(
            &format!("\"{}\"", self.machine.report),
            head.x + 14.0,
            head.bottom() - 8.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        // patience bar, top right of bench
        let pw = 170.0;
        let px = bench.right() - 16.0 - pw;
        let py = bench.y + 74.0;
        plate(Rect::new(px, py, pw, 14.0), 6.0, INK, 2.0);
        let frac = (self.machine.patience / self.machine.patience_max).clamp(0.0, 1.0);
        if frac > 0.02 {
            let col = if frac < 0.3 {
                ui.theme.error
            } else if frac < 0.6 {
                ui.theme.warning
            } else {
                ui.theme.success
            };
            plate(
                Rect::new(px + 2.0, py + 2.0, (pw - 4.0) * frac, 10.0),
                5.0,
                col,
                0.0,
            );
        }
        draw_text_ex(
            "PATIENCE",
            px,
            py + 28.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 11,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );

        // customer machine (or the flying one)
        if self.phase == RepairPhase::Throwing {
            if let Some(proj) = &self.throw_proj {
                assets.draw_dell_sprite(
                    self.machine.model,
                    DellMood::Panic,
                    proj.position,
                    vec2(150.0, 127.0),
                    proj.rotation,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                );
            }
        } else {
            let mood = if self.machine.board_revealed() {
                DellMood::Ko
            } else if frac < 0.3 {
                DellMood::Panic
            } else {
                DellMood::Calm
            };
            assets.draw_dell_sprite(
                self.machine.model,
                mood,
                vec2(bench.center().x, bench.y + 168.0),
                vec2(260.0, 220.0),
                0.0,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
            if self.phase == RepairPhase::Celebrate {
                if self.machine.all_fixed() {
                    draw_text_ex(
                        "FIXED!",
                        bench.center().x - 40.0,
                        bench.y + 100.0,
                        TextParams {
                            font: ui.font("condensed-bold"),
                            font_size: 34,
                            color: ui.theme.success,
                            ..Default::default()
                        },
                    );
                }
            }
        }
        // the player's own Dell stands by the bench. it is not the patient.
        let you_c = vec2(bench.right() - 64.0, bench.y + 215.0);
        if progression
            .save_data
            .equipped_cosmetics
            .contains(&crate::game::garage::Cosmetic::VisnuxTree)
        {
            assets.draw_visnux_skin(you_c, vec2(88.0, 74.0), 0.0);
        } else {
            assets.draw_dell_sprite(
                player_model,
                DellMood::Calm,
                you_c,
                vec2(88.0, 74.0),
                0.0,
                Color::new(1.0, 1.0, 1.0, 1.0),
            );
        }
        draw_text_ex(
            &format!("YOU: {}", player_model.name()),
            you_c.x - 52.0,
            you_c.y + 48.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 11,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );

        self.draw_motherboard(assets, ui);

        // right panel: tools, terminal, diagnosis
        let right = self.right_panel();
        plate(right, 12.0, PANEL, 3.0);
        self.panel_title(ui, "DIAGNOSTICS", right.x + 16.0, right.y + 30.0);
        for (_, btn) in &self.tool_buttons {
            btn.draw(&ui.theme, ui.font("condensed-bold"), 16.0);
        }
        let term_y = right.y + 44.0 + 3.0 * 48.0 + 10.0;
        let term_h = 150.0;
        plate(
            Rect::new(right.x + 12.0, term_y, right.w - 24.0, term_h),
            8.0,
            INK,
            2.0,
        );
        let mut ty = term_y + 22.0;
        for line in self.terminal.iter().rev().take(7).rev() {
            let col = if line.starts_with('>') {
                ui.theme.primary
            } else {
                ui.theme.text_secondary
            };
            draw_text_ex(
                line,
                right.x + 22.0,
                ty,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 12,
                    color: col,
                    ..Default::default()
                },
            );
            ty += 19.0;
        }
        let mut dy = term_y + term_h + 30.0;
        self.panel_title(ui, "DIAGNOSIS", right.x + 16.0, dy);
        dy += 26.0;
        let mut any = false;
        for f in &self.machine.faults {
            if f.revealed && !f.fixed {
                any = true;
                draw_text_ex(
                    &format!("- {}", diagnosis_line(f)),
                    right.x + 16.0,
                    dy,
                    TextParams {
                        font: ui.font("regular"),
                        font_size: 14,
                        color: ui.theme.warning,
                        ..Default::default()
                    },
                );
                dy += 22.0;
            }
        }
        if !any {
            draw_text_ex(
                "No faults confirmed yet. Suspicious.",
                right.x + 16.0,
                dy,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 14,
                    color: ui.theme.text_disabled,
                    ..Default::default()
                },
            );
        }

        // shelves across the bench back wall (above motherboard, behind sprite zone)
        self.draw_shelves(ui);

        // bottom bar
        if self.message_timer > 0.0 {
            draw_text_ex(
                &self.message,
                24.0,
                screen_height() - 34.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 18,
                    color: PAPER,
                    ..Default::default()
                },
            );
        }
        self.test_button
            .draw(&ui.theme, ui.font("condensed-bold"), 17.0);
        self.throw_button
            .draw(&ui.theme, ui.font("condensed-bold"), 17.0);

        if self.boot_open {
            self.draw_boot(ui);
        }
        if self.paused {
            self.draw_pause(ui);
        }
        let _ = plate_colored;
    }

    fn time_now(&self) -> f32 {
        get_time() as f32
    }

    fn panel_title(&self, ui: &UiManager, text: &str, x: f32, y: f32) {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 20,
                color: ui.theme.primary,
                ..Default::default()
            },
        );
    }

    fn draw_shelves(&self, ui: &UiManager) {
        // spare parts shelf over the left panel: sticks, drives, cable coils
        let left = self.left_panel();
        let shelf_y = left.y + 400.0;
        plate(
            Rect::new(left.x + 12.0, shelf_y, left.w - 24.0, 10.0),
            4.0,
            INK,
            0.0,
        );
        for i in 0..4 {
            let x = left.x + 28.0 + i as f32 * 62.0;
            plate(
                Rect::new(x, shelf_y - 34.0, 16.0, 34.0),
                3.0,
                ui.theme.success,
                2.0,
            );
            for p in 0..4 {
                draw_rectangle(x + 3.0 + p as f32 * 3.5, shelf_y - 8.0, 2.0, 6.0, PAPER);
            }
        }
        for i in 0..3 {
            let x = left.x + 40.0 + i as f32 * 84.0;
            plate(Rect::new(x, shelf_y + 18.0, 52.0, 26.0), 4.0, INK, 2.0);
            draw_text_ex(
                "SSD",
                x + 16.0,
                shelf_y + 36.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 11,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_motherboard(&self, assets: &AssetManager, ui: &UiManager) {
        let mb = self.motherboard();
        plate(mb, 10.0, crate::ui::rgb(0x14261C), 3.0);
        let _ = assets;
        let pulse = ((self.time_now() * 6.0).sin() + 1.0) / 2.0;

        // scorch marks when the board damage is confirmed
        if self.machine.board_revealed() {
            for (cx, cy, r) in [
                (mb.x + 120.0, mb.y + 70.0, 34.0),
                (mb.x + 300.0, mb.y + 60.0, 26.0),
                (mb.right() - 90.0, mb.bottom() - 80.0, 30.0),
            ] {
                draw_circle(cx, cy, r, Color::new(0.05, 0.03, 0.02, 0.55));
            }
        }

        // RAM slots
        for i in 0..3 {
            let r = self.ram_slot_rect(i);
            let fault = self.machine.faults.iter().find(|f| {
                matches!(
                    f.kind,
                    FaultKind::RamLoose | FaultKind::RamFaulty | FaultKind::RamSlotBad
                ) && f.slot == i
            });
            let removed = fault
                .map(|f| f.kind == FaultKind::RamFaulty && f.stage == 1)
                .unwrap_or(false);
            let bad_revealed = fault.map(|f| f.revealed && !f.fixed).unwrap_or(false);
            let col = if removed {
                crate::ui::rgb(0x3A3A44)
            } else if bad_revealed {
                crate::ui::rgb(0xB04A3A)
            } else if fault.map(|f| f.fixed).unwrap_or(false)
                && fault.map(|f| f.revealed).unwrap_or(false)
            {
                crate::ui::rgb(0x2E7D52)
            } else {
                crate::ui::rgb(0x1F9C6B)
            };
            plate(r, 4.0, col, 2.0);
            if removed {
                draw_line(
                    r.x + 6.0,
                    r.y + 6.0,
                    r.right() - 6.0,
                    r.bottom() - 6.0,
                    3.0,
                    PAPER,
                );
                draw_line(
                    r.right() - 6.0,
                    r.y + 6.0,
                    r.x + 6.0,
                    r.bottom() - 6.0,
                    3.0,
                    PAPER,
                );
            } else {
                for p in 0..6 {
                    draw_rectangle(
                        r.x + 5.0,
                        r.y + 10.0 + p as f32 * 16.0,
                        r.w - 10.0,
                        8.0,
                        PAPER,
                    );
                }
            }
            draw_text_ex(
                &SLOT_NAMES[i].to_string(),
                r.center().x - 5.0,
                r.bottom() + 16.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 12,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
            if bad_revealed {
                self.flash_outline(r, pulse, ui);
            }
        }

        // latch a dodgy slot tells: highlight the free slot too while stage 1
        if let Some(f) = self
            .machine
            .faults
            .iter()
            .find(|f| f.kind == FaultKind::RamSlotBad && f.stage == 1 && !f.fixed)
        {
            for i in 0..3 {
                if i != f.slot {
                    let r = self.ram_slot_rect(i);
                    draw_rectangle_lines(
                        r.x - 3.0,
                        r.y - 3.0,
                        r.w + 6.0,
                        r.h + 6.0,
                        2.0,
                        ui.theme.primary,
                    );
                }
            }
        }

        // fan
        let fan = self.fan_rect();
        let fan_fault = self
            .machine
            .faults
            .iter()
            .find(|f| f.kind == FaultKind::FanFailed);
        let fan_removed = fan_fault.map(|f| f.stage == 1 && !f.fixed).unwrap_or(false);
        let c = fan.center();
        draw_circle(
            c.x,
            c.y,
            42.0,
            if fan_removed {
                crate::ui::rgb(0x3A3A44)
            } else {
                INK
            },
        );
        draw_circle_lines(c.x, c.y, 42.0, 2.0, ui.theme.border);
        if fan_removed {
            draw_line(c.x - 24.0, c.y - 24.0, c.x + 24.0, c.y + 24.0, 3.0, PAPER);
            draw_line(c.x + 24.0, c.y - 24.0, c.x - 24.0, c.y + 24.0, 3.0, PAPER);
        } else {
            let base = self.time_now() * 4.0;
            for k in 0..3 {
                let a = base + k as f32 * 2.094;
                draw_line(
                    c.x,
                    c.y,
                    c.x + a.cos() * 34.0,
                    c.y + a.sin() * 34.0,
                    7.0,
                    ui.theme.primary,
                );
            }
            draw_circle(c.x, c.y, 9.0, PAPER);
        }
        if fan_fault.map(|f| f.revealed && !f.fixed).unwrap_or(false) {
            self.flash_outline(fan, pulse, ui);
        }

        // vents
        let vents = self.vents_rect();
        plate(vents, 6.0, INK, 2.0);
        for i in 0..4 {
            draw_line(
                vents.x + 8.0,
                vents.y + 6.0 + i as f32 * 7.0,
                vents.right() - 8.0,
                vents.y + 6.0 + i as f32 * 7.0,
                2.0,
                ui.theme.text_secondary,
            );
        }
        if self
            .machine
            .faults
            .iter()
            .any(|f| f.kind == FaultKind::VentsBlocked && f.revealed && !f.fixed)
        {
            self.flash_outline(vents, pulse, ui);
            for i in 0..5 {
                draw_circle(
                    vents.x + 20.0 + i as f32 * 36.0,
                    vents.center().y,
                    7.0,
                    Color::new(0.55, 0.45, 0.3, 0.8),
                );
            }
        }

        // drive bay
        let drive = self.drive_rect();
        let drive_fault = self
            .machine
            .faults
            .iter()
            .find(|f| f.kind == FaultKind::DriveFailed);
        let drive_removed = drive_fault
            .map(|f| f.stage == 1 && !f.fixed)
            .unwrap_or(false);
        plate(
            drive,
            6.0,
            if drive_removed {
                crate::ui::rgb(0x3A3A44)
            } else {
                INK
            },
            2.0,
        );
        draw_text_ex(
            if drive_removed { "EMPTY" } else { "SSD" },
            drive.x + 12.0,
            drive.center().y + 5.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 14,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        if drive_fault.map(|f| f.revealed && !f.fixed).unwrap_or(false)
            || self
                .machine
                .faults
                .iter()
                .any(|f| f.kind == FaultKind::FsCorrupt && f.revealed && !f.fixed)
        {
            self.flash_outline(drive, pulse, ui);
        }

        // data cable
        let cable = self.cable_rect();
        plate(cable, 5.0, INK, 2.0);
        draw_line(
            cable.x + 8.0,
            cable.center().y,
            cable.right() - 8.0,
            cable.center().y,
            3.0,
            ui.theme.primary,
        );
        if self
            .machine
            .faults
            .iter()
            .any(|f| f.kind == FaultKind::CableLoose && f.revealed && !f.fixed)
        {
            self.flash_outline(cable, pulse, ui);
        }

        // psu
        let psu = self.psu_rect();
        let psu_fault = self
            .machine
            .faults
            .iter()
            .find(|f| f.kind == FaultKind::PsuFailed);
        let psu_removed = psu_fault.map(|f| f.stage == 1 && !f.fixed).unwrap_or(false);
        plate(
            psu,
            6.0,
            if psu_removed {
                crate::ui::rgb(0x3A3A44)
            } else {
                INK
            },
            2.0,
        );
        draw_text_ex(
            if psu_removed { "PSU OUT" } else { "PSU" },
            psu.x + 12.0,
            psu.center().y + 5.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 13,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        if psu_fault.map(|f| f.revealed && !f.fixed).unwrap_or(false)
            || self
                .machine
                .faults
                .iter()
                .any(|f| f.kind == FaultKind::PowerCable && f.revealed && !f.fixed)
        {
            self.flash_outline(psu, pulse, ui);
        }

        // power button
        let pw = self.power_rect();
        plate(pw, 10.0, ui.theme.primary, 2.0);
        draw_circle(pw.center().x, pw.center().y, 9.0, INK);
        if self.machine.faults.iter().any(|f| {
            matches!(
                f.kind,
                FaultKind::BootOrder | FaultKind::Bootloader | FaultKind::SecureBoot
            ) && f.revealed
                && !f.fixed
        }) {
            self.flash_outline(pw, pulse, ui);
        }
        draw_text_ex(
            "BOOT",
            pw.center().x - 16.0,
            pw.y - 8.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 11,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
    }

    fn flash_outline(&self, r: Rect, pulse: f32, ui: &UiManager) {
        let col = Color::new(
            ui.theme.primary.r,
            ui.theme.primary.g,
            ui.theme.primary.b,
            0.35 + pulse * 0.65,
        );
        draw_rectangle_lines(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 3.0, col);
    }

    fn draw_boot(&self, ui: &UiManager) {
        use crate::ui::{INK, PANEL, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.6),
        );
        let p = self.boot_panel_rect();
        plate(p, 12.0, PANEL, 3.0);
        draw_text_ex(
            "BIOS / BOOT ORDER",
            p.x + 24.0,
            p.y + 34.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 26,
                color: ui.theme.primary,
                ..Default::default()
            },
        );
        draw_text_ex(
            "Click an entry to move it first. Internal Drive should boot the machine.",
            p.x + 24.0,
            p.y + 60.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 14,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        for (i, btn) in self.boot_row_buttons.iter().enumerate() {
            btn.draw(&ui.theme, ui.font("mono"), 17.0);
            if i == 0 {
                draw_text_ex(
                    "boots first",
                    btn.rect.right() - 110.0,
                    btn.rect.center().y + 6.0,
                    TextParams {
                        font: ui.font("mono"),
                        font_size: 12,
                        color: ui.theme.success,
                        ..Default::default()
                    },
                );
            }
        }
        self.secure_button.draw(&ui.theme, ui.font("mono"), 16.0);
        self.reinstall_button
            .draw(&ui.theme, ui.font("condensed-bold"), 16.0);
        self.boot_close_button
            .draw(&ui.theme, ui.font("condensed-bold"), 16.0);
        let _ = PAPER;
    }

    fn draw_pause(&self, ui: &UiManager) {
        use crate::ui::{INK, PANEL, PAPER};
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silent() -> AudioManager {
        AudioManager::silent_for_tests()
    }

    #[test]
    fn fault_count_grows_with_level() {
        assert_eq!(fault_count(0), 1);
        assert_eq!(fault_count(4), 1);
        assert_eq!(fault_count(5), 2);
        assert_eq!(fault_count(50), 4);
    }

    #[test]
    fn generated_machines_are_sane() {
        for _ in 0..200 {
            let m = generate_machine(30);
            assert!(!m.faults.is_empty());
            assert!(
                m.faults
                    .iter()
                    .filter(|f| f.kind == FaultKind::BoardDamage)
                    .count()
                    <= 1
            );
            let mut ram_slots: Vec<usize> = Vec::new();
            for f in m.faults.iter().filter(|f| {
                matches!(
                    f.kind,
                    FaultKind::RamLoose | FaultKind::RamFaulty | FaultKind::RamSlotBad
                )
            }) {
                assert!(!ram_slots.contains(&f.slot), "duplicate ram slot");
                ram_slots.push(f.slot);
            }
            assert!(m.patience_max >= 80.0);
        }
    }

    #[test]
    fn loose_ram_fixes_with_one_click() {
        let mut r = RepairDells::new();
        let mut prog = Progression::new();
        let mut audio = silent();
        r.machine = Machine {
            model: DellModel::Classic,
            customer: CUSTOMERS[0],
            report: "crashes",
            faults: vec![Fault {
                kind: FaultKind::RamLoose,
                slot: 1,
                fixed: false,
                stage: 0,
                revealed: false,
            }],
            patience: 120.0,
            patience_max: 120.0,
        };
        r.click_component(Component::RamSlot(1), &mut prog, &mut audio);
        assert!(r.machine.faults[0].fixed);
        assert!(r.machine.faults[0].revealed);
        assert_eq!(prog.statistics.faults_diagnosed, 1);
    }

    #[test]
    fn faulty_ram_needs_spare_part() {
        let mut r = RepairDells::new();
        let mut prog = Progression::new();
        let mut audio = silent();
        prog.save_data.repair_parts = 2;
        r.machine = Machine {
            model: DellModel::Classic,
            customer: CUSTOMERS[0],
            report: "crashes",
            faults: vec![Fault {
                kind: FaultKind::RamFaulty,
                slot: 0,
                fixed: false,
                stage: 0,
                revealed: true,
            }],
            patience: 120.0,
            patience_max: 120.0,
        };
        r.click_component(Component::RamSlot(0), &mut prog, &mut audio);
        assert!(!r.machine.faults[0].fixed);
        r.click_component(Component::RamSlot(0), &mut prog, &mut audio);
        assert!(r.machine.faults[0].fixed);
        assert_eq!(prog.save_data.repair_parts, 1);
        assert_eq!(prog.statistics.parts_consumed, 1);
    }

    #[test]
    fn board_damage_cannot_be_fixed_by_testing() {
        let mut r = RepairDells::new();
        let mut prog = Progression::new();
        let mut audio = silent();
        r.machine = Machine {
            model: DellModel::Classic,
            customer: CUSTOMERS[0],
            report: "dead",
            faults: vec![Fault {
                kind: FaultKind::BoardDamage,
                slot: 0,
                fixed: false,
                stage: 0,
                revealed: true,
            }],
            patience: 120.0,
            patience_max: 120.0,
        };
        r.resolve_test(&mut prog, &mut audio);
        assert_eq!(prog.statistics.machines_repaired, 0);
        assert_eq!(r.phase, RepairPhase::Working);
    }

    #[test]
    fn successful_repair_pays_and_counts() {
        let mut r = RepairDells::new();
        let mut prog = Progression::new();
        let mut audio = silent();
        r.machine = Machine {
            model: DellModel::Classic,
            customer: CUSTOMERS[0],
            report: "crashes",
            faults: vec![Fault {
                kind: FaultKind::RamLoose,
                slot: 2,
                fixed: true,
                stage: 0,
                revealed: true,
            }],
            patience: 100.0,
            patience_max: 120.0,
        };
        let before = prog.currency();
        r.resolve_test(&mut prog, &mut audio);
        assert_eq!(prog.statistics.machines_repaired, 1);
        assert_eq!(prog.statistics.repair_streak, 1);
        assert!(prog.currency() > before);
        assert_eq!(r.phase, RepairPhase::Celebrate);
    }

    #[test]
    fn discard_counts_and_breaks_streak() {
        let mut r = RepairDells::new();
        let mut prog = Progression::new();
        let mut audio = silent();
        prog.statistics.repair_streak = 5;
        prog.save_data.statistics.repair_streak = 5;
        r.machine = Machine {
            model: DellModel::Classic,
            customer: CUSTOMERS[0],
            report: "dead",
            faults: vec![Fault {
                kind: FaultKind::BoardDamage,
                slot: 0,
                fixed: false,
                stage: 0,
                revealed: true,
            }],
            patience: 120.0,
            patience_max: 120.0,
        };
        r.finish_discard(&mut prog, &mut audio);
        assert_eq!(prog.statistics.machines_discarded, 1);
        assert_eq!(prog.statistics.repair_streak, 0);
        assert_eq!(r.pile_count, 1);
    }
}
