// code sucks so we gotta throw a dell in this code
//⠀⠀⠀⠀⠀⠀  ⢀⣠⣤⣤⣶⣶⣶⣶⣤⣤⣄⡀⠀⠀⠀⠀⠀⠀⠀
// ⠀⠀   ⢀⣤⣾⣿⣿⠿⠟⠛⠛⠛⠛⠻⠿⣿⣿⣷⣤⡀⠀⠀⠀⠀
// ⠀   ⣴⣿⣿⠟⠋⠁⠀⠀⠀⠀⠀⠀⠀⠀⠈⠙⠻⣿⣿⣦⠀⠀⠀
//   ⢀⣾⣿⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢿⣿⣷⡀⠀
//⠀  ⣾⣿⡟⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢻⣿⣷⠀
//  ⢠⣿⣿⠁⢰⣶⣶⣶⣄⢀⣴⡾⣂⣀⢰⣶⠀⠀⣶⣶⠀⠀⠈⣿⣿⡄
//  ⢸⣿⣿⠀⢸⣿⡇⣸⣿⣿⣧⣾⢋⣵⢾⣿⠀⠀⣿⣿⠀⠀⠀⣿⣿⡇
//  ⠘⣿⣿⡀⠸⠿⠿⠟⠋⠈⠛⢿⠟⠁⠸⠿⠿⠿⠻⠿⠿⠇⢀⣿⣿⠃
// ⠀ ⢿⣿⣧⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣼⣿⡿⠀
// ⠀ ⠈⢿⣿⣷⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣾⣿⡿⠁⠀
// ⠀⠀⠀ ⠻⣿⣿⣦⣄⡀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣠⣴⣿⣿⠟⠀⠀⠀
// ⠀⠀⠀⠀⠈⠛⢿⣿⣿⣶⣦⣤⣤⣤⣤⣴⣶⣿⣿⡿⠛⠁⠀⠀⠀⠀
// ⠀⠀⠀⠀    ⠈⠙⠛⠛⠿⠿⠿⠿⠛⠛⠋⠁

use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

fn mouse_pos() -> Vec2 {
    Vec2::new(mouse_position().0, mouse_position().1)
}
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::save::SaveData;
use crate::settings::Settings;
use crate::ui::{
    draw_rectangle_rounded, draw_rectangle_rounded_lines, plate, Button, Slider, UiManager,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallationStep {
    NotStarted,
    DellBoot,
    BiosEntry,
    InstallationMedia,
    DiskSelection,
    Partitioning,
    Installation,
    Configuration,
    FirstBoot,
    PowerOn,
    LimineBoot,
    InitBoot,
    Login,
    TerminalEnv,
    BootReady,
    Desktop,
    DellIncident,
    Recovery,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstallationPhase {
    NotStarted,
    Complete,
}

/// Init systems HaliadeSYS actually supports (verified in gretagen/iniswap:
/// VALID_INITS="openrc runit dinit systemd shepherd", selected by rewriting
/// the init= parameter on the default Limine entry in /boot/limine.conf).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InitSystem {
    Openrc,
    Runit,
    Dinit,
    Systemd,
    Shepherd,
}

impl InitSystem {
    pub fn all() -> [InitSystem; 5] {
        [
            InitSystem::Openrc,
            InitSystem::Runit,
            InitSystem::Dinit,
            InitSystem::Systemd,
            InitSystem::Shepherd,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            InitSystem::Openrc => "openrc",
            InitSystem::Runit => "runit",
            InitSystem::Dinit => "dinit",
            InitSystem::Systemd => "systemd",
            InitSystem::Shepherd => "shepherd",
        }
    }

    pub fn from_name(name: &str) -> InitSystem {
        InitSystem::all()
            .into_iter()
            .find(|i| i.name() == name)
            .unwrap_or(InitSystem::Openrc)
    }

    pub fn index(&self) -> usize {
        InitSystem::all()
            .iter()
            .position(|i| i == self)
            .unwrap_or(0)
    }

    /// PID 1 path written into the Limine cmdline by iniswap.
    pub fn init_path(&self) -> &'static str {
        match self {
            InitSystem::Openrc => "/sbin/openrc-init",
            InitSystem::Runit => "/sbin/runit-init",
            InitSystem::Dinit => "/sbin/dinit",
            InitSystem::Systemd => "/sbin/systemd",
            InitSystem::Shepherd => "/sbin/shepherd",
        }
    }

    /// Short boot lines for this init, generated from the simulation config.
    /// Terminology follows each init's own concepts (runlevels, runsvdir,
    /// units, herd services), not one generic Linux script.
    pub fn boot_lines(&self, hostname: &str) -> Vec<String> {
        let head = || {
            vec![
                format!("HaliadeSYS 1.0 (Savonius) booting on {hostname}"),
                "mounting boot filesystem... done".to_string(),
            ]
        };
        let tail = || {
            vec![
                "chronos: generation 1 verified".to_string(),
                "zeta: construct database clean".to_string(),
            ]
        };
        let mut lines = head();
        match self {
            InitSystem::Openrc => {
                lines.extend([
                    "openrc: runlevel sysinit".to_string(),
                    "openrc: runlevel boot".to_string(),
                    "openrc: starting dbus, networking, login manager".to_string(),
                ]);
            }
            InitSystem::Runit => {
                lines.extend([
                    "runit: runsvdir /etc/runit/runsvdir/current".to_string(),
                    "runit: supervision started for dbus and networking".to_string(),
                    "runit: entered runlevel 2".to_string(),
                ]);
            }
            InitSystem::Dinit => {
                lines.extend([
                    "dinit: detaching from console".to_string(),
                    "dinit: starting boot token services".to_string(),
                    "dinit: dbus and networking up".to_string(),
                ]);
            }
            InitSystem::Systemd => {
                lines.extend([
                    "systemd: reached local-fs.target".to_string(),
                    "systemd: reached network.target".to_string(),
                    "systemd: reached multi-user.target".to_string(),
                ]);
            }
            InitSystem::Shepherd => {
                lines.extend([
                    "shepherd: loading service definitions".to_string(),
                    "shepherd: herd started dbus and networking".to_string(),
                    "shepherd: login services registered".to_string(),
                ]);
            }
        }
        lines.extend(tail());
        lines
    }

    /// Installer steps that configure this init, generated from the choice.
    pub fn install_steps(&self) -> Vec<String> {
        match self {
            InitSystem::Openrc => vec![
                "ZETA: Installing openrc construct...".to_string(),
                "OpenRC: generating runlevels (sysinit, boot, default)...".to_string(),
                "OpenRC: registering dbus and networking services...".to_string(),
            ],
            InitSystem::Runit => vec![
                "ZETA: Installing runit construct...".to_string(),
                "runit: creating runsvdir service tree...".to_string(),
                "runit: linking dbus and networking into runlevel 2...".to_string(),
            ],
            InitSystem::Dinit => vec![
                "ZETA: Installing dinit construct...".to_string(),
                "dinit: writing boot service set...".to_string(),
                "dinit: registering dbus and networking...".to_string(),
            ],
            InitSystem::Systemd => vec![
                "ZETA: Installing systemd construct...".to_string(),
                "systemd: writing multi-user.target.wants drop-ins...".to_string(),
                "systemd: verifying units with systemd-analyze (simulated)...".to_string(),
            ],
            InitSystem::Shepherd => vec![
                "ZETA: Installing GNU Shepherd construct...".to_string(),
                "shepherd: writing service definitions...".to_string(),
                "shepherd: registering dbus and networking services...".to_string(),
            ],
        }
    }
}

pub struct InstallationMission {
    current_step: InstallationStep,
    step_progress: f32,
    step_timer: f32,
    animation_timer: f32,
    messages: Vec<InstallMessage>,
    message_index: usize,
    message_timer: f32,
    typing_effect: f32,
    show_skip: bool,
    skip_button: Button,
    next_button: Button,
    partition_slider: Slider,
    config_options: Vec<ConfigOption>,
    selected_config: usize,
    dell_incident_phase: DellIncidentPhase,
    incident_timer: f32,
    return_to_menu: bool,
    glitch_intensity: f32,
    power_on: bool,
    bios_secure_boot: bool,
    boot_order: Vec<&'static str>,
    disk_confirmed: bool,
    install_taps: u32,
    usb_pulled: bool,
    ending: bool,
    reduced_motion: bool,
    flashing_reduction: bool,
    skip_menu: bool,
    recovery_fault: usize,
    recovery_inspected: bool,
    recovery_cause: Option<usize>,
    recovery_feedback: String,
    fan_clips: u8,
    fan_puffs: u8,
    wipe_hold: f32,
    paste_hold: f32,
    paste_done: bool,
    screws_clicked: [bool; 4],
    ram_hold: f32,
    ram_seated: bool,
    cable_reseated: bool,
    cell_swapped: bool,
    clock_set: bool,
    boot_first: bool,
    panel_on: bool,
    power_cable_plugged: bool,
    idle_timer: f32,
    wrong_guesses: u32,
    // workbench: selected tool, spare parts, per-fault quality (0 none, 1 temporary, 2 permanent)
    hostname_input: String,
    hostname_editing: bool,
    hostname_error: Option<String>,
    managed: bool,
    limine_selected: usize,
    limine_timer: f32,
    limine_notice: Option<String>,
    boot_lines: Vec<String>,
    boot_shown: usize,
    login_user: String,
    login_pass: String,
    login_focus: u8,
    login_error: Option<String>,
    term: TerminalState,
    boot_generations: Vec<SavedGeneration>,
    boot_override: Option<(usize, SavedGeneration)>,
    recovery_tool: RepairTool,
    spare_fan: bool,
    spare_cooler: bool,
    coin_cells: u8,
    fan_air_hold: f32,
    fan_new_installed: bool,
    cooler_new_installed: bool,
    fan_curve_raised: bool,
    generation_restored: bool,
    ram_moved_slot: bool,
    diagnostics_shown: [bool; 4],
    fault_quality: [i32; 4],
}

#[derive(Debug, Clone)]
struct InstallMessage {
    text: String,
    speaker: &'static str,
    color: Color,
    delay: f32,
    auto_advance: bool,
}

#[derive(Debug, Clone)]
// shared bottom contract for the linear install stages:
// interactive content above, console in the middle, one action strip at the bottom
struct StageLayout {
    log: Rect,
    action_y: f32,
    content_bottom: f32,
}

impl StageLayout {
    fn new() -> Self {
        let h = screen_height();
        let action_h = 50.0;
        let bottom_gap = 16.0;
        let action_y = h - bottom_gap - action_h;
        let log_bottom = action_y - 12.0;
        // never let the console eat the whole stage on short windows
        let log_h = 168.0_f32.min((log_bottom - 140.0).max(96.0));
        let log = Rect::new(40.0, log_bottom - log_h, screen_width() - 80.0, log_h);
        Self {
            log,
            action_y,
            content_bottom: log.y - 14.0,
        }
    }

    fn action_rect(&self, width: f32) -> Rect {
        Rect::new(
            screen_width() / 2.0 - width / 2.0,
            self.action_y,
            width,
            50.0,
        )
    }
}

// ---- simulated HaliadeSYS terminal -------------------------------------

const ZETA_INDEX_URL: &str =
    "https://raw.githubusercontent.com/gretagen/zeta-index/refs/heads/main/packages/index.lua";
const ZETA_DOWNLOAD_RATE: f32 = 2_500_000.0; // simulated bytes per second

// authentic ZETA quotes (gretagen/ZETA lib/quotes/default.lua and
// slowdownload.lua). short lines only, picked deterministically by name.
const ZETA_DEFAULT_QUOTES: [&str; 5] = [
    "Zenith Energy Turbine Archiver, standing by.",
    "These things are called CONSTRUCTS, not packages.",
    "Thank you for using ZETA and HaliadeSYS!",
    "It's Haliade not Zerene!",
    "I'm sure we'll be fine.",
];
// slow-download runtime quotes (gretagen/ZETA lib/quotes/slowdownload.lua)
const ZETA_SLOW_QUOTES: [&str; 6] = [
    "I identify myself as a cockroach.",
    "The packet stream is delayed. Please maintain your patience.",
    "Consider getting a better router",
    "Patience, my child",
    "This is not a ZETA issue, this is just your internet being slow.",
    "WHAT IS THIS, DIAL-UP?! PICK UP THE PACE!",
];
const ZETA_SUCCESS_QUOTES: [&str; 4] = [
    "Transaction completed!",
    "Flawless victory.",
    "I survived, your system survived. Win-win.",
    "Thank you for helping us help you help us all.",
];

#[derive(Debug, Clone)]
struct ZetaEntry {
    name: String,
    version: String,
    summary: String,
    file_hash: String,
}

/// Parse the real zeta-index `packages/index.lua` format:
/// one Lua table per line with name/version/summary/file_hash strings.
fn parse_zeta_index(text: &str) -> Vec<ZetaEntry> {
    fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
        let pat = format!("{key} = \"");
        let start = line.find(&pat)? + pat.len();
        let rest = &line[start..];
        let end = rest.find('"')?;
        Some(&rest[..end])
    }
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(name) = field(line, "name") {
            out.push(ZetaEntry {
                name: name.to_string(),
                version: field(line, "version").unwrap_or("").to_string(),
                summary: field(line, "summary").unwrap_or("").to_string(),
                file_hash: field(line, "file_hash").unwrap_or("").to_string(),
            });
        }
    }
    out
}

fn parse_sizes(text: &str) -> std::collections::HashMap<String, u64> {
    let mut map = std::collections::HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        if let (Some(name), Some(bytes)) = (parts.next(), parts.next()) {
            if let Ok(n) = bytes.parse::<u64>() {
                map.insert(name.to_string(), n);
            }
        }
    }
    map
}

/// ZETA picks a quote by command/state: slow downloads (>4s simulated)
/// get slowdownload quotes at runtime, everything else default quotes.
fn download_quote(name: &str, bytes: u64) -> &'static str {
    if download_seconds(bytes) > 4.0 {
        ZETA_SLOW_QUOTES[(name.len() + bytes as usize) % ZETA_SLOW_QUOTES.len()]
    } else {
        ZETA_DEFAULT_QUOTES[(name.len() + bytes as usize) % ZETA_DEFAULT_QUOTES.len()]
    }
}

fn download_seconds(bytes: u64) -> f32 {
    ((bytes as f32) / ZETA_DOWNLOAD_RATE).clamp(1.2, 12.0)
}

fn human_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f32 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f32 / 1_048_576.0)
    }
}

enum ZetaMsg {
    Index(Result<String, String>),
    Size(String, u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TermAction {
    Lines,
    Clear,
    Exit,
}

/// Declarative system configuration, modeled on Nacelle's config.lua
/// (gretagen/Nacelle: hostname/timezone/locale/init/boot are top-level
/// fields, generators apply per area during `nacelle spin system`).
#[derive(Debug, Clone, PartialEq)]
struct NacelleConfig {
    hostname: String,
    timezone: String,
    locale: String,
    keymap: String,
    console_font: String,
    init: InitSystem,
    bootloader: String,
}

impl NacelleConfig {
    fn from_term(term: &TerminalState) -> Self {
        Self {
            hostname: term.hostname.clone(),
            timezone: term.timezone.clone(),
            locale: term.locale.clone(),
            keymap: term.keymap.clone(),
            console_font: term.console_font.clone(),
            init: term.init,
            bootloader: term.bootloader.clone(),
        }
    }

    fn text(&self) -> String {
        format!(
            "-- /etc/nacelle/config.lua (simulated, generated)\nlocal config = {{}}\n\nhostname = \"{}\"\ntimezone = \"{}\"\nlocale = \"{}\"\nkeymap = \"{}\"\nconsole_font = \"{}\"\ninit = \"{}\"\n\nboot = {{\n    timeout = 15,\n    wallpaper = \"boot():/boot/image.png\",\n    serial = true,\n}}\n\nbootloader = \"{}\"\n\nreturn config\n",
            self.hostname,
            self.timezone,
            self.locale,
            self.keymap,
            self.console_font,
            self.init.name(),
            self.bootloader
        )
    }
}

/// Levenshtein edit distance, as in thesh's typo detection (src/spell.rs).
fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur: Vec<usize> = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// thesh-style tokenizer: quotes, backslash escapes, $VAR and ${VAR}
/// expansion. Returns (word, was_quoted_or_escaped) per token so globbing
/// can skip quoted words, like the real shell.
fn tokenize_shell(input: &str, env: &dyn Fn(&str) -> String) -> Vec<(String, bool)> {
    let chars: Vec<char> = input.chars().collect();
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut started = false;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\'' | '"' => {
                let quote = c;
                started = true;
                quoted = true;
                i += 1;
                while i < chars.len() && chars[i] != quote {
                    if quote == '"' && chars[i] == '$' {
                        let mut j = i + 1;
                        let braced = j < chars.len() && chars[j] == '{';
                        if braced {
                            j += 1;
                        }
                        let start = j;
                        while j < chars.len()
                            && (chars[j].is_ascii_alphanumeric() || chars[j] == '_')
                        {
                            j += 1;
                        }
                        if j > start {
                            let name: String = chars[start..j].iter().collect();
                            cur.push_str(&env(&name));
                            if braced && j < chars.len() && chars[j] == '}' {
                                j += 1;
                            }
                            i = j;
                            continue;
                        }
                    }
                    cur.push(chars[i]);
                    i += 1;
                }
                i += 1;
            }
            '\\' => {
                if i + 1 < chars.len() {
                    cur.push(chars[i + 1]);
                    quoted = true;
                    started = true;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            '$' => {
                let mut j = i + 1;
                let braced = j < chars.len() && chars[j] == '{';
                if braced {
                    j += 1;
                }
                let start = j;
                while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
                    j += 1;
                }
                if j > start {
                    let name: String = chars[start..j].iter().collect();
                    cur.push_str(&env(&name));
                    started = true;
                    if braced && j < chars.len() && chars[j] == '}' {
                        j += 1;
                    }
                    i = j;
                } else {
                    cur.push('$');
                    started = true;
                    i += 1;
                }
            }
            ' ' | '\t' => {
                if started {
                    out.push((std::mem::take(&mut cur), quoted));
                    quoted = false;
                    started = false;
                }
                i += 1;
            }
            _ => {
                cur.push(c);
                started = true;
                i += 1;
            }
        }
    }
    if started {
        out.push((cur, quoted));
    }
    out
}

/// Wildcard match for * ? and [...] classes (thesh glob subset).
fn glob_match(pattern: &str, text: &str) -> bool {
    fn inner(p: &[char], t: &[char]) -> bool {
        if p.is_empty() {
            return t.is_empty();
        }
        match p[0] {
            '*' => {
                for skip in 0..=t.len() {
                    if inner(&p[1..], &t[skip..]) {
                        return true;
                    }
                }
                false
            }
            '?' => !t.is_empty() && inner(&p[1..], &t[1..]),
            '[' => {
                if t.is_empty() {
                    return false;
                }
                let mut j = 1;
                let negated = j < p.len() && (p[j] == '!' || p[j] == '^');
                if negated {
                    j += 1;
                }
                let mut matched = false;
                let mut first = true;
                while j < p.len() && (first || p[j] != ']') {
                    first = false;
                    if j + 2 < p.len() && p[j + 1] == '-' && p[j + 2] != ']' {
                        if p[j] <= t[0] && t[0] <= p[j + 2] {
                            matched = true;
                        }
                        j += 3;
                    } else {
                        if p[j] == t[0] {
                            matched = true;
                        }
                        j += 1;
                    }
                }
                if j >= p.len() {
                    return false;
                }
                (matched != negated) && inner(&p[j + 1..], &t[1..])
            }
            c => !t.is_empty() && t[0] == c && inner(&p[1..], &t[1..]),
        }
    }
    inner(
        &pattern.chars().collect::<Vec<_>>(),
        &text.chars().collect::<Vec<_>>(),
    )
}

pub struct TerminalState {
    lines: Vec<String>,
    input: String,
    history: Vec<String>,
    hist_idx: Option<usize>,
    cwd: String,
    user: String,
    hostname: String,
    init: InitSystem,
    model_name: String,
    constructs: Vec<String>,
    files: Vec<(String, String)>,
    entries: Vec<ZetaEntry>,
    sizes: std::collections::HashMap<String, u64>,
    source: String,
    rx: Option<std::sync::mpsc::Receiver<ZetaMsg>>,
    fetching: bool,
    download: Option<(String, u64, f32)>,
    progress_line: bool,
    pending_size_for: Option<String>,
    backspace_timer: f32,
    started_at: f32,
    now: f32,
    timezone: String,
    bootloader: String,
    locale: String,
    keymap: String,
    console_font: String,
    generations: Vec<SavedGeneration>,
    generation_current: usize,
    pending_rollback: Option<usize>,
    aliases: Vec<(String, String)>,
    prompt_template: Option<String>,
    rightwall: String,
    leftwall: String,
    seperator: String,
    cursor_style: String,
    hist_prefix: Option<String>,
    pending_config: Option<NacelleConfig>,
}

fn known_commands() -> [&'static str; 26] {
    [
        "help",
        "clear",
        "whoami",
        "hostname",
        "uname",
        "pwd",
        "ls",
        "cat",
        "cd",
        "echo",
        "date",
        "uptime",
        "history",
        "neofetch",
        "fastfetch",
        "halifetch",
        "zeta",
        "nacelle",
        "chronos",
        "alias",
        "source",
        "sudo",
        "exit",
        "logout",
        "poweroff",
        "halt",
    ]
}

const THESHRC_DEFAULT: &str = "# theshrc - Thesh shell configuration\nalias ll='ls -l'\nalias la='ls -la'\nalias h='history'\nalias cls='clear'\n\nlayout = \"$RIGHTWALL $SPACER $USER $SPACER $SEPERATOR $SPACER $HOSTNAME $SPACER $LEFTWALL $SPACER $PATH $SPACER $CURSOR\"\nrightwallstyle = '['\nleftwallstyle = ']'\nseperatorstyle = '|'\ncursorstyle = '$'\n";

impl TerminalState {
    fn new() -> Self {
        let entries = parse_zeta_index(include_str!("../../assets/zeta_index_fallback.lua"));
        Self {
            lines: Vec::new(),
            input: String::new(),
            history: Vec::new(),
            hist_idx: None,
            cwd: "/home/haliade".to_string(),
            user: "haliade".to_string(),
            hostname: "haliade".to_string(),
            init: InitSystem::Openrc,
            model_name: "Dell".to_string(),
            constructs: Vec::new(),
            files: Vec::new(),
            entries,
            sizes: parse_sizes(include_str!("../../assets/zeta_sizes.txt")),
            source: "bundled offline subset".to_string(),
            rx: None,
            fetching: false,
            download: None,
            progress_line: false,
            pending_size_for: None,
            backspace_timer: 0.0,
            started_at: 0.0,
            now: 0.0,
            timezone: "UTC".to_string(),
            bootloader: "limine".to_string(),
            locale: "en_US.UTF-8".to_string(),
            keymap: "us".to_string(),
            console_font: "latarcyrheb-sun16".to_string(),
            generations: Vec::new(),
            generation_current: 1,
            pending_rollback: None,
            aliases: Vec::new(),
            prompt_template: None,
            rightwall: "[".to_string(),
            leftwall: "]".to_string(),
            seperator: "|".to_string(),
            cursor_style: "$".to_string(),
            hist_prefix: None,
            pending_config: None,
        }
    }

    fn cache_path() -> Option<std::path::PathBuf> {
        Some(
            crate::platform::data_dir()
                .join("zeta-cache")
                .join("index.lua"),
        )
    }

    fn cache_is_fresh(path: &std::path::Path) -> bool {
        let Ok(meta) = std::fs::metadata(path) else {
            return false;
        };
        let Ok(modified) = meta.modified() else {
            return false;
        };
        match modified.elapsed() {
            Ok(age) => age.as_secs() < 24 * 60 * 60,
            Err(_) => false,
        }
    }

    fn load_cache(&mut self) {
        if let Some(path) = Self::cache_path() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let parsed = parse_zeta_index(&text);
                if !parsed.is_empty() {
                    self.entries = parsed;
                    self.source = "cache".to_string();
                }
            }
        }
    }

    fn start_index_fetch(&mut self) {
        if self.fetching {
            return;
        }
        self.load_cache();
        let fresh = Self::cache_path()
            .map(|p| Self::cache_is_fresh(&p))
            .unwrap_or(false);
        if fresh {
            return;
        }
        self.fetching = true;
        let (tx, rx) = std::sync::mpsc::channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let out = crate::net::http_get_text(ZETA_INDEX_URL, 20);
            let msg = match out {
                Ok(text) => {
                    if let Some(path) = TerminalState::cache_path() {
                        if let Some(parent) = path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let _ = std::fs::write(&path, &text);
                    }
                    ZetaMsg::Index(Ok(text))
                }
                _ => ZetaMsg::Index(Err("index fetch failed or timed out".to_string())),
            };
            let _ = tx.send(msg);
        });
    }

    fn start_size_fetch(&mut self, name: &str) {
        let name_owned = name.to_string();
        self.pending_size_for = Some(name_owned.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let pkg_url = format!(
                "https://raw.githubusercontent.com/gretagen/zeta-index/refs/heads/main/packages/{name_owned}/package.lua"
            );
            let mut size = 0u64;
            if let Ok(text) = crate::net::http_get_text(&pkg_url, 15) {
                if let Some(pos) = text.find("url") {
                    if let Some(q1) = text[pos..].find('"') {
                        if let Some(q2) = text[pos + q1 + 1..].find('"') {
                            let url = &text[pos + q1 + 1..pos + q1 + 1 + q2];
                            size = crate::net::http_head_content_length(url, 15).unwrap_or(0);
                        }
                    }
                }
            }
            let _ = tx.send(ZetaMsg::Size(name_owned, size));
        });
    }

    fn poll_messages(&mut self) {
        let Some(rx) = &self.rx else { return };
        match rx.try_recv() {
            Ok(ZetaMsg::Index(Ok(text))) => {
                let parsed = parse_zeta_index(&text);
                if !parsed.is_empty() {
                    self.entries = parsed;
                    self.source = "live index (zeta-index)".to_string();
                    self.lines
                        .push("zeta: index updated from zeta-index".to_string());
                }
                self.fetching = false;
                self.rx = None;
            }
            Ok(ZetaMsg::Index(Err(_))) => {
                self.fetching = false;
                self.rx = None;
                self.lines
                    .push(format!("zeta: index fetch failed, using {}", self.source));
            }
            Ok(ZetaMsg::Size(name, size)) => {
                if self.pending_size_for.as_deref() == Some(name.as_str()) {
                    self.pending_size_for = None;
                    self.begin_download(name, size);
                }
            }
            Err(_) => {}
        }
    }

    fn begin_download(&mut self, name: String, size: u64) {
        let total = if size == 0 { 2_000_000 } else { size };
        let quote = download_quote(&name, total);
        self.lines.push(format!("> {quote}"));
        self.lines
            .push(format!("Downloading {name} ({})...", human_size(total)));
        self.download = Some((name, total, 0.0));
        self.progress_line = true;
    }

    fn tick_download(&mut self, dt: f32) -> Option<String> {
        let (name, total, down) = self.download.as_mut()?;
        *down += ZETA_DOWNLOAD_RATE * dt;
        let pct = ((*down / *total as f32) * 100.0).min(100.0) as u32;
        let filled = (pct as usize * 24) / 100;
        let bar: String = std::iter::repeat('#')
            .take(filled)
            .chain(std::iter::repeat('-').take(24 - filled))
            .collect();
        let line = format!(
            "[{bar}] {pct}% {}/{}",
            human_size((*down as u64).min(*total)),
            human_size(*total)
        );
        if self.progress_line {
            if let Some(last) = self.lines.last_mut() {
                *last = line;
            }
        } else {
            self.lines.push(line);
            self.progress_line = true;
        }
        if *down >= *total as f32 {
            let done = name.clone();
            self.download = None;
            self.progress_line = false;
            if !self.constructs.contains(&done) {
                self.constructs.push(done.clone());
            }
            let q = ZETA_SUCCESS_QUOTES[(done.len()) % ZETA_SUCCESS_QUOTES.len()];
            self.lines.push(format!("Installed {done}. {q}"));
            return Some(done);
        }
        None
    }

    fn prompt_cwd(&self) -> String {
        if self.cwd == "/home/haliade" {
            "~".to_string()
        } else {
            self.cwd.clone()
        }
    }

    fn normalize(&self, arg: &str) -> String {
        let raw = if let Some(rest) = arg.strip_prefix('~') {
            format!("/home/haliade{rest}")
        } else if arg.starts_with('/') {
            arg.to_string()
        } else if arg.is_empty() || arg == "." {
            self.cwd.clone()
        } else {
            format!("{}/{arg}", self.cwd)
        };
        let mut parts: Vec<&str> = Vec::new();
        for seg in raw.split('/') {
            match seg {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                s => parts.push(s),
            }
        }
        format!("/{}", parts.join("/"))
    }

    fn uptime_text(&self) -> String {
        let secs = ((self.now - self.started_at).max(0.0) + 9.0) as u64;
        if secs < 60 {
            format!("up {secs}s")
        } else {
            format!("up {}m {}s", secs / 60, secs % 60)
        }
    }

    fn env_value(&self, key: &str) -> String {
        match key {
            "HOME" => "/home/haliade".to_string(),
            "USER" => self.user.clone(),
            "HOSTNAME" => self.hostname.clone(),
            "SHELL" => "/bin/thesh".to_string(),
            "PATH" => "/usr/bin:/bin".to_string(),
            "PWD" => self.cwd.clone(),
            _ => String::new(),
        }
    }

    fn glob_expand(&self, pattern: &str) -> Vec<String> {
        let mut candidates: Vec<String> = Vec::new();
        for (p, _) in &self.files {
            candidates.push(p.clone());
        }
        for d in [
            "/home/haliade",
            "/etc",
            "/etc/nacelle",
            "/boot",
            "/usr/share/haliade",
        ] {
            candidates.push(d.to_string());
        }
        candidates.sort();
        candidates.dedup();
        let has_slash = pattern.contains('/');
        let full_pat = if pattern.starts_with('/') {
            pattern.to_string()
        } else if has_slash {
            self.normalize(pattern)
        } else {
            format!("{}/{}", self.cwd, pattern)
        };
        let mut out: Vec<String> = candidates
            .iter()
            .filter(|c| glob_match(&full_pat, c))
            .map(|c| {
                if has_slash || pattern.starts_with('/') {
                    c.clone()
                } else {
                    c.rsplit('/').next().unwrap_or(c).to_string()
                }
            })
            .collect();
        out.sort();
        out
    }

    fn ghost_suggestion(&self) -> Option<String> {
        if self.input.is_empty() {
            return None;
        }
        self.history
            .iter()
            .rev()
            .find(|h| h.starts_with(&self.input) && h.len() > self.input.len())
            .map(|h| h[self.input.len()..].to_string())
    }

    fn render_prompt(&self) -> String {
        if let Some(tpl) = &self.prompt_template {
            tpl.replace("$RIGHTWALL", &self.rightwall)
                .replace("$LEFTWALL", &self.leftwall)
                .replace("$SEPERATOR", &self.seperator)
                .replace("$SPACER", " ")
                .replace("$USER", &self.user)
                .replace("$HOSTNAME", &self.hostname)
                .replace("$PATH", &self.prompt_cwd())
                .replace("$PWD", &self.prompt_cwd())
                .replace("$CURSOR", "")
        } else {
            format!("{}@{}:{} $ ", self.user, self.hostname, self.prompt_cwd())
        }
    }

    fn load_theshrc_from(&mut self, content: &str) {
        self.aliases.clear();
        self.prompt_template = None;
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("alias ") {
                if let Some(eq) = rest.find('=') {
                    let name = rest[..eq].trim().to_string();
                    let mut cmd = rest[eq + 1..].trim().to_string();
                    if (cmd.starts_with('\'') && cmd.ends_with('\''))
                        || (cmd.starts_with('"') && cmd.ends_with('"'))
                    {
                        cmd = cmd[1..cmd.len() - 1].to_string();
                    }
                    if !name.is_empty() {
                        self.aliases.push((name, cmd));
                    }
                }
                continue;
            }
            if let Some(eq) = line.find('=') {
                let key = line[..eq].trim();
                let mut val = line[eq + 1..].trim().to_string();
                if (val.starts_with('\'') && val.ends_with('\''))
                    || (val.starts_with('"') && val.ends_with('"'))
                {
                    val = val[1..val.len() - 1].to_string();
                }
                match key {
                    "layout" | "looks" | "PS1" => self.prompt_template = Some(val),
                    "rightwallstyle" => self.rightwall = val,
                    "leftwallstyle" => self.leftwall = val,
                    "seperatorstyle" => self.seperator = val,
                    "cursorstyle" => self.cursor_style = val,
                    _ => {}
                }
            }
        }
    }

    fn tab_complete(&mut self) {
        let input = self.input.clone();
        let token_start = input.rfind(' ').map(|i| i + 1).unwrap_or(0);
        let fragment = &input[token_start..];
        let first_token = token_start == 0;
        let mut matches: Vec<(String, bool)> = Vec::new(); // (display, is_dir)
        if first_token {
            for cmd in known_commands() {
                if cmd.starts_with(&fragment.to_lowercase()) {
                    matches.push((cmd.to_string(), false));
                }
            }
        } else {
            let (dir_part, base) = match fragment.rfind('/') {
                Some(idx) => (&fragment[..=idx], &fragment[idx + 1..]),
                None => ("", fragment),
            };
            let dir = if dir_part.is_empty() {
                self.cwd.clone()
            } else {
                self.normalize(&format!("./{dir_part}"))
            };
            let prefix = if dir == "/" {
                "/".to_string()
            } else {
                format!("{dir}/")
            };
            let mut names: Vec<String> = Vec::new();
            for (p, _) in &self.files {
                if let Some(rest) = p.strip_prefix(&prefix) {
                    if let Some(first) = rest.split('/').next() {
                        if !names.contains(&first.to_string()) {
                            names.push(first.to_string());
                        }
                    }
                }
            }
            for d in [
                "/home/haliade",
                "/etc",
                "/etc/nacelle",
                "/boot",
                "/usr/share/haliade",
            ] {
                if let Some(rest) = d.strip_prefix(&prefix) {
                    if !rest.is_empty() && !rest.contains('/') && !names.contains(&rest.to_string())
                    {
                        names.push(rest.to_string());
                    }
                }
            }
            names.sort();
            for name in names.iter().filter(|n| n.starts_with(base)) {
                let full = format!("{dir_part}{name}");
                let is_dir = self.is_dir(&self.normalize(&format!("./{full}")));
                matches.push((full, is_dir));
            }
        }
        if matches.is_empty() {
            return;
        }
        self.hist_prefix = None;
        if matches.len() == 1 {
            let (text, is_dir) = &matches[0];
            let suffix = if *is_dir { "/" } else { " " };
            self.input = format!("{}{}{suffix}", &input[..token_start], text);
            return;
        }
        // longest common prefix of the completion texts
        let mut common = matches[0].0.clone();
        for (text, _) in &matches[1..] {
            while !text.starts_with(&common) {
                common.pop();
                if common.is_empty() {
                    break;
                }
            }
        }
        if common.len() > fragment.len() {
            self.input = format!("{}{}", &input[..token_start], common);
        } else {
            let echo = format!("{}{}", self.render_prompt(), self.input);
            self.lines.push(echo);
            self.lines.push(
                matches
                    .iter()
                    .map(|(t, _)| t.as_str())
                    .collect::<Vec<_>>()
                    .join("  "),
            );
        }
    }

    fn snapshot(&self) -> SavedGeneration {
        SavedGeneration {
            hostname: self.hostname.clone(),
            init: self.init,
            bootloader: self.bootloader.clone(),
        }
    }

    fn refresh_config_files(&mut self) {
        let cfg = NacelleConfig::from_term(self);
        let limine = self.limine_conf_text();
        let set = |files: &mut Vec<(String, String)>, path: &str, content: String| {
            if let Some(entry) = files.iter_mut().find(|(p, _)| p == path) {
                entry.1 = content;
            } else {
                files.push((path.to_string(), content));
            }
        };
        set(
            &mut self.files,
            "/etc/hostname",
            format!("{}\n", self.hostname),
        );
        set(&mut self.files, "/etc/nacelle/config.lua", cfg.text());
        set(&mut self.files, "/etc/limine.conf", limine.clone());
        set(&mut self.files, "/boot/limine.conf", limine);
    }

    fn limine_conf_text(&self) -> String {
        let mut out = String::from(
            "# Limine configuration for Haliade system, managed by chronos\n# Do not hand-edit generation entries; run: chronos rewrite-limine\n\ntimeout: 15\nserial: yes\n\n/Haliade SYS\n    protocol: linux\n    cmdline: root=UUID=simulated rootflags=subvol=@ rw init=",
        );
        out.push_str(self.init.init_path());
        out.push('\n');
        for (i, gen) in self.generations.iter().enumerate() {
            out.push_str(&format!(
                "\n/Generations//HaliadeSYS (Generation {})\n    protocol: linux\n    cmdline: root=UUID=simulated rootflags=subvol=@snapshots/gen-{} rw init={}\n",
                i + 1,
                i + 1,
                gen.init.init_path()
            ));
        }
        out
    }

    fn exec_nacelle(&mut self, args: &[&str]) -> Vec<String> {
        let verbose = args.iter().any(|a| *a == "--verbose" || *a == "-v");
        let no_generation = args.iter().any(|a| *a == "--no-generation");
        let rest: Vec<&str> = args
            .iter()
            .copied()
            .filter(|a| *a != "--verbose" && *a != "-v" && *a != "--no-generation")
            .collect();
        let mut out: Vec<String> = Vec::new();
        if verbose {
            out.push("nacelle: verbose diagnostics on".to_string());
        }
        let sub = rest.first().copied().unwrap_or("help").to_lowercase();
        match sub.as_str() {
            "help" => {
                out.push("Usage: nacelle <command> [args]".to_string());
                out.push("  show                  print the pending declaration".to_string());
                out.push("  set <key> <value>     stage a declaration change".to_string());
                out.push("  spin system           apply the system declaration".to_string());
                out.push("  spin house            show home (house) files".to_string());
                out.push("  repower system        spin, bypassing satisfied gates".to_string());
                out.push("  --no-generation       spin without a Chronos generation".to_string());
                out.push(
                    "keys: hostname timezone locale keymap console_font init bootloader"
                        .to_string(),
                );
            }
            "show" => {
                let cfg = self
                    .pending_config
                    .clone()
                    .unwrap_or_else(|| NacelleConfig::from_term(self));
                out.extend(cfg.text().lines().map(|l| l.to_string()));
            }
            "set" => {
                let (Some(key), Some(value)) = (rest.get(1), rest.get(2)) else {
                    out.push("usage: nacelle set <key> <value>".to_string());
                    return out;
                };
                if self.pending_config.is_none() {
                    self.pending_config = Some(NacelleConfig::from_term(self));
                }
                let cfg = self.pending_config.as_mut().unwrap();
                match *key {
                    "hostname" => match validate_hostname(value) {
                        Ok(()) => {
                            cfg.hostname = value.to_string();
                            out.push(format!("staged hostname = {value}"));
                        }
                        Err(reason) => out.push(format!("nacelle: invalid hostname: {reason}")),
                    },
                    "timezone" => {
                        if TIMEZONES.contains(value) {
                            cfg.timezone = value.to_string();
                            out.push(format!("staged timezone = {value}"));
                        } else {
                            out.push(format!("nacelle: unknown timezone '{value}'"));
                        }
                    }
                    "init" => {
                        if let Some(init) = InitSystem::all().into_iter().find(|i| i.name() == *value) {
                            cfg.init = init;
                            out.push(format!("staged init = {value}"));
                        } else {
                            out.push(format!(
                                "nacelle: unknown init '{value}' (valid: openrc runit dinit systemd shepherd)"
                            ));
                        }
                    }
                    "bootloader" => {
                        if *value == "limine" || *value == "grub" {
                            cfg.bootloader = value.to_string();
                            out.push(format!("staged bootloader = {value}"));
                        } else {
                            out.push(format!("nacelle: unknown bootloader '{value}' (valid: limine grub)"));
                        }
                    }
                    "locale" => {
                        cfg.locale = value.to_string();
                        out.push(format!("staged locale = {value}"));
                    }
                    "keymap" => {
                        cfg.keymap = value.to_string();
                        out.push(format!("staged keymap = {value}"));
                    }
                    "console_font" => {
                        cfg.console_font = value.to_string();
                        out.push(format!("staged console_font = {value}"));
                    }
                    _ => out.push(format!(
                        "nacelle: unknown key '{key}' (hostname timezone locale keymap console_font init bootloader)"
                    )),
                }
                out.push("run 'nacelle spin system' to apply".to_string());
            }
            "spin" | "repower" => {
                let repower = sub == "repower";
                let target = rest.get(1).copied().unwrap_or("");
                match target {
                    "system" => {
                        let pending = self
                            .pending_config
                            .clone()
                            .unwrap_or_else(|| NacelleConfig::from_term(self));
                        let current = NacelleConfig::from_term(self);
                        out.push("Synchronizing system as haliade".to_string());
                        if pending == current && !repower {
                            out.push(
                                "already satisfied. nothing to do. (repower forces it)".to_string(),
                            );
                            return out;
                        }
                        if pending.hostname != current.hostname {
                            out.push("hostname: writing /etc/hostname".to_string());
                        }
                        if pending.timezone != current.timezone {
                            out.push(format!(
                                "timezone: linking /etc/localtime -> /usr/share/zoneinfo/{}",
                                pending.timezone
                            ));
                        }
                        if pending.locale != current.locale {
                            out.push("locale: writing /etc/locale.conf".to_string());
                        }
                        if pending.keymap != current.keymap {
                            out.push("keymap: writing /etc/vconsole.conf".to_string());
                        }
                        if pending.console_font != current.console_font {
                            out.push("console_font: setting console font".to_string());
                        }
                        if pending.init != current.init {
                            out.push(format!(
                                "init: init={} written to the Limine cmdline",
                                pending.init.init_path()
                            ));
                            out.push(format!("init: {} services registered", pending.init.name()));
                        }
                        if pending.bootloader != current.bootloader {
                            out.push("boot: regenerating /boot/limine.conf".to_string());
                        }
                        if repower {
                            out.push("repower: satisfied gates bypassed".to_string());
                        }
                        self.hostname = pending.hostname.clone();
                        self.timezone = pending.timezone.clone();
                        self.locale = pending.locale.clone();
                        self.keymap = pending.keymap.clone();
                        self.console_font = pending.console_font.clone();
                        self.init = pending.init;
                        self.bootloader = pending.bootloader.clone();
                        self.pending_config = Some(pending);
                        if !no_generation {
                            let gen = self.snapshot();
                            self.generations.push(gen);
                            self.generation_current = self.generations.len();
                            out.push(format!(
                                "chronos: generation {} created",
                                self.generation_current
                            ));
                        }
                        self.refresh_config_files();
                        out.push("sync complete".to_string());
                    }
                    "house" => {
                        out.push("Synchronizing house as haliade".to_string());
                        out.extend(self.ls_files(&["~"]));
                    }
                    "" => out.push(format!("{sub} needs a target: house or system.")),
                    other => out.push(format!("Nacelle doesn't know the '{other}' category.")),
                }
            }
            _ => out.push(format!(
                "nacelle: unknown command '{sub}' (try: nacelle help)"
            )),
        }
        out
    }

    fn exec_chronos(&mut self, args: &[&str]) -> Vec<String> {
        let sub = args.first().copied().unwrap_or("help").to_lowercase();
        match sub.as_str() {
            "help" => vec![
                "chronos | btrfs generation manager for the Haliade system".to_string(),
                "".to_string(),
                "Usage: chronos <command> [args]".to_string(),
                "  create <description>   Snapshot live root as a new read-only generation"
                    .to_string(),
                "  list                   List generations (* = current)".to_string(),
                "  current                Show current generation".to_string(),
                "  rollback <N>           Roll back to generation N (reboot required)".to_string(),
                "  remove <N>|all         Delete one, or every, generation".to_string(),
                "  rewrite-limine         Regenerate /boot/limine.conf".to_string(),
                "  cleanup-next           Delete staged @.next after a completed rollback"
                    .to_string(),
                "Layout: @ live root, @.next staged rollback, @snapshots/gen-N generations"
                    .to_string(),
            ],
            "list" => {
                if self.generations.is_empty() {
                    vec!["no generations yet".to_string()]
                } else {
                    self.generations
                        .iter()
                        .enumerate()
                        .map(|(i, g)| {
                            let mark = if i + 1 == self.generation_current {
                                "*"
                            } else {
                                " "
                            };
                            format!("{mark} gen-{}  {} ({})", i + 1, g.hostname, g.init.name())
                        })
                        .collect()
                }
            }
            "current" => {
                let cur = self.generation_current.max(1);
                vec![
                    format!("generation {cur} of {}", self.generations.len().max(1)),
                    if self.pending_rollback.is_some() {
                        format!("@.next staged (gen-{})", self.pending_rollback.unwrap())
                    } else if cur >= self.generations.len().max(1) {
                        "@ (live)".to_string()
                    } else {
                        format!("@snapshots/gen-{cur}")
                    },
                ]
            }
            "create" => {
                let desc = args[1..].join(" ");
                if desc.is_empty() {
                    return vec![
                        "missing description (usage: chronos create <description>)".to_string()
                    ];
                }
                self.generations.push(self.snapshot());
                self.generation_current = self.generations.len();
                vec![format!(
                    "created generation {}: {desc}",
                    self.generation_current
                )]
            }
            "rollback" => {
                let Some(raw) = args.get(1) else {
                    return vec!["missing generation id (usage: chronos rollback <N>)".to_string()];
                };
                let num = raw.strip_prefix("gen-").unwrap_or(raw);
                let Ok(n) = num.parse::<usize>() else {
                    return vec![format!("invalid generation id '{raw}' (use N or gen-N)")];
                };
                if n == 0 || n > self.generations.len() {
                    return vec![format!("generation 'gen-{n}' not found")];
                }
                self.pending_rollback = Some(n);
                vec![format!(
                    "rollback staged: @.next -> gen-{n} (reboot required)"
                )]
            }
            "remove" => {
                let Some(raw) = args.get(1) else {
                    return vec![
                        "missing generation id (usage: chronos remove <N>|all)".to_string()
                    ];
                };
                if *raw == "all" {
                    if self.generations.is_empty() {
                        return vec!["no generations to remove".to_string()];
                    }
                    let keep = self.generations[self.generation_current - 1].clone();
                    self.generations = vec![keep];
                    self.generation_current = 1;
                    self.pending_rollback = None;
                    return vec!["removed every generation except the current one".to_string()];
                }
                let num = raw.strip_prefix("gen-").unwrap_or(raw);
                let Ok(n) = num.parse::<usize>() else {
                    return vec![format!("invalid generation id '{raw}' (use N or gen-N)")];
                };
                if n == 0 || n > self.generations.len() {
                    return vec![format!("generation 'gen-{n}' not found")];
                }
                if n == self.generation_current {
                    return vec!["cannot remove the current generation".to_string()];
                }
                self.generations.remove(n - 1);
                if n < self.generation_current {
                    self.generation_current -= 1;
                }
                vec![format!("removed generation {n}")]
            }
            "rewrite-limine" => {
                self.refresh_config_files();
                vec![format!(
                    "limine.conf rewritten ({} entries)",
                    self.generations.len() + 1
                )]
            }
            "cleanup-next" => {
                if self.pending_rollback.take().is_some() {
                    vec!["staged @.next deleted".to_string()]
                } else {
                    vec!["no staged rollback (@.next absent)".to_string()]
                }
            }
            _ => vec![format!(
                "chronos: unknown command '{sub}' (try: chronos help)"
            )],
        }
    }

    fn exec(&mut self, raw: &str) -> (TermAction, Vec<String>) {
        let env = |key: &str| self.env_value(key);
        let raw_tokens = tokenize_shell(raw, &env);
        let mut tokens: Vec<String> = Vec::new();
        for (tok, quoted) in raw_tokens {
            if !quoted && (tok.contains('*') || tok.contains('?') || tok.contains('[')) {
                let matches = self.glob_expand(&tok);
                if matches.is_empty() {
                    tokens.push(tok);
                } else {
                    tokens.extend(matches);
                }
            } else {
                tokens.push(tok);
            }
        }
        if tokens.is_empty() {
            return (TermAction::Lines, Vec::new());
        }
        if tokens[0].eq_ignore_ascii_case("sudo") && tokens.len() > 1 {
            let joined = tokens[1..].join(" ");
            let (action, mut lines) = self.exec(&joined);
            let mut out = vec!["[sudo] pretending to be root. responsibly.".to_string()];
            out.append(&mut lines);
            if action == TermAction::Lines {
                return (TermAction::Lines, out);
            }
            return (action, out);
        }
        if let Some(alias) = self
            .aliases
            .iter()
            .find(|(n, _)| n == &tokens[0])
            .map(|(_, c)| c.clone())
        {
            let first = alias.split_whitespace().next().unwrap_or("");
            if first != tokens[0] {
                let rest = tokens[1..].join(" ");
                let expanded = if rest.is_empty() {
                    alias
                } else {
                    format!("{alias} {rest}")
                };
                return self.exec(&expanded);
            }
        }
        let cmd_original = tokens[0].clone();
        let cmd = cmd_original.to_lowercase();
        let arg_refs: Vec<&str> = tokens[1..].iter().map(|s| s.as_str()).collect();
        let args: &[&str] = &arg_refs;
        match cmd.as_str() {
            "help" => (TermAction::Lines, vec![
                "available commands:".to_string(),
                "  help, clear, whoami, hostname, uname, pwd, ls, cat, cd".to_string(),
                "  echo, date, uptime, history, neofetch".to_string(),
                "  zeta -List, zeta -Provide <name>, zeta -Inspect <name>, zeta -Localize <word>".to_string(),
                "  exit, poweroff".to_string(),
            ]),
            "clear" => (TermAction::Clear, Vec::new()),
            "whoami" => (TermAction::Lines, vec![self.user.clone()]),
            "hostname" => (TermAction::Lines, vec![self.hostname.clone()]),
            "uname" => (TermAction::Lines, vec![format!(
                "Linux {} hal-lynucks x86_64 GNU/Linux",
                self.hostname
            )]),
            "pwd" => (TermAction::Lines, vec![self.cwd.clone()]),
            "echo" => (TermAction::Lines, vec![args.join(" ")]),
            "date" => (TermAction::Lines, vec![format_date_now()]),
            "uptime" => (TermAction::Lines, vec![self.uptime_text()]),
            "history" => (TermAction::Lines, self.history.iter().enumerate().map(|(i, h)| format!("  {:>3}  {}", i + 1, h)).collect()),
            "fastfetch" => {
                if self.constructs.iter().any(|c| c == "fastfetch") {
                    (TermAction::Lines, self.neofetch_lines())
                } else {
                    (TermAction::Lines, vec![
                        "fastfetch: command not found".to_string(),
                        "try: zeta -Provide fastfetch".to_string(),
                    ])
                }
            }
            "neofetch" | "halifetch" => (TermAction::Lines, self.neofetch_lines()),
            "ls" => (TermAction::Lines, self.ls_files(args)),
            "cat" => (TermAction::Lines, self.cat_files(args)),
            "cd" => {
                let target = if args.is_empty() { "/home/haliade".to_string() } else { self.normalize(args[0]) };
                if self.is_dir(&target) {
                    self.cwd = target;
                    (TermAction::Lines, Vec::new())
                } else {
                    (TermAction::Lines, vec![format!("cd: no such directory: {}", args.first().copied().unwrap_or("~"))])
                }
            }
            "alias" => {
                if args.is_empty() {
                    let mut listed: Vec<String> = self
                        .aliases
                        .iter()
                        .map(|(n, c)| format!("alias {n}='{c}'"))
                        .collect();
                    if listed.is_empty() {
                        listed.push("no aliases defined".to_string());
                    }
                    (TermAction::Lines, listed)
                } else if let Some(eq) = args[0].find('=') {
                    let name = args[0][..eq].to_string();
                    let mut value = args[0][eq + 1..].to_string();
                    if args.len() > 1 {
                        value = format!("{} {}", value, args[1..].join(" "));
                    }
                    if let Some(slot) = self.aliases.iter_mut().find(|(n, _)| *n == name) {
                        slot.1 = value;
                    } else {
                        self.aliases.push((name, value));
                    }
                    (TermAction::Lines, Vec::new())
                } else {
                    (TermAction::Lines, vec![format!("usage: alias name='command'")])
                }
            }
            "source" => {
                let Some(file) = args.first() else {
                    return (TermAction::Lines, vec!["source: missing file operand".to_string()]);
                };
                let path = self.normalize(file);
                match self.files.iter().find(|(p, _)| *p == path).map(|(_, c)| c.clone()) {
                    Some(content) => {
                        self.load_theshrc_from(&content);
                        (TermAction::Lines, vec![format!("sourced {path}")])
                    }
                    None => (TermAction::Lines, vec![format!("source: {file}: No such file or directory")]),
                }
            }
            "nacelle" => (TermAction::Lines, self.exec_nacelle(args)),
            "chronos" => (TermAction::Lines, self.exec_chronos(args)),
            "zeta" => (TermAction::Lines, self.exec_zeta(args)),
            "exit" | "logout" | "poweroff" | "shutdown" | "halt" => (TermAction::Exit, Vec::new()),
            _ => {
                let mut lines = vec![format!("{cmd_original}: command not found")];
                let mut best: Option<(&str, usize)> = None;
                for known in known_commands() {
                    let d = levenshtein(&cmd, known);
                    if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                        best = Some((known, d));
                    }
                }
                if let Some((suggestion, dist)) = best {
                    let threshold = if cmd.len() > 6 { 3 } else { 2 };
                    if dist <= threshold && dist > 0 {
                        lines.push(format!("Did you mean '{suggestion}'?"));
                    }
                }
                lines.push("type 'help' for available commands".to_string());
                (TermAction::Lines, lines)
            }
        }
    }

    fn ls_files(&self, args: &[&str]) -> Vec<String> {
        let path_arg = args.iter().find(|a| !a.starts_with('-'));
        let target = match path_arg {
            Some(a) => self.normalize(a),
            None => self.cwd.clone(),
        };
        if self.files.iter().any(|(p, _)| p == &target) {
            return vec![target.rsplit('/').next().unwrap_or(&target).to_string()];
        }
        if !self.is_dir(&target) {
            return vec![format!(
                "ls: cannot access '{}': No such file or directory",
                path_arg.copied().unwrap_or("")
            )];
        }
        let prefix = if target == "/" {
            "/".to_string()
        } else {
            format!("{target}/")
        };
        let mut names: Vec<String> = Vec::new();
        let mut dirs: Vec<String> = Vec::new();
        for (p, _) in &self.files {
            if let Some(rest) = p.strip_prefix(&prefix) {
                if let Some(first) = rest.split('/').next() {
                    if rest.contains('/') {
                        if !dirs.contains(&first.to_string()) {
                            dirs.push(first.to_string());
                        }
                    } else if !names.contains(&first.to_string()) {
                        names.push(first.to_string());
                    }
                }
            }
        }
        for d in ["/home/haliade", "/etc", "/boot", "/usr/share/haliade"] {
            if let Some(rest) = d.strip_prefix(&prefix) {
                if !rest.is_empty() && !rest.contains('/') && !dirs.contains(&rest.to_string()) {
                    dirs.push(rest.to_string());
                }
            }
        }
        let mut out: Vec<String> = dirs.iter().map(|d| format!("{d}/")).collect();
        out.extend(names);
        out.sort();
        if out.is_empty() {
            vec!["(empty)".to_string()]
        } else {
            vec![out.join("  ")]
        }
    }

    fn is_dir(&self, path: &str) -> bool {
        if path == "/" {
            return true;
        }
        self.files
            .iter()
            .any(|(p, _)| p.starts_with(&format!("{path}/")))
            || [
                "/home",
                "/home/haliade",
                "/etc",
                "/boot",
                "/usr",
                "/usr/share",
                "/usr/share/haliade",
            ]
            .contains(&path)
    }

    fn cat_files(&self, args: &[&str]) -> Vec<String> {
        if args.is_empty() {
            return vec!["cat: missing file operand".to_string()];
        }
        let path = self.normalize(args[0]);
        match self.files.iter().find(|(p, _)| *p == path) {
            Some((_, content)) => content.lines().map(|l| l.to_string()).collect(),
            None => vec![format!("cat: {}: No such file or directory", args[0])],
        }
    }

    fn neofetch_lines(&self) -> Vec<String> {
        // ASCII art is the Haliade logo from gretagen/fastfetch-
        // (src/logo/ascii/h/haliade.txt on the dev branch), reused verbatim.
        const ASCII: [&str; 18] = [
            "           MMM",
            "           MMMM",
            "           MMMMM",
            "           MMMMMM",
            "           MMMMMMa",
            "           MMMMMMMa",
            "           MMMMMMM",
            "            MMMMMM",
            "             MMMM",
            "                M",
            "               oxdo aMa",
            "           aMd     aMMMMMMMMM",
            "         aMMMMM     MMMMMMMMMMMMMMa",
            "       MMMMMMMa       MMMMMMMMMMMMMMMa",
            "     MMMMMMMMa",
            "   MMMMMMMMa",
            " MMMMMMM",
            "MMMM",
        ];
        let info: Vec<String> = vec![
            format!("haliade@{}", self.hostname),
            "--------------------------".to_string(),
            "OS: HaliadeSYS 1.0 (Savonius) x86_64".to_string(),
            format!("Host: {}", self.model_name),
            format!("Kernel: hal-lynucks ({})", self.init.name()),
            format!("Uptime: {}", self.uptime_text()),
            "Shell: thesh".to_string(),
            "Terminal: dell-thrower tty".to_string(),
            format!("Constructs: {}", self.constructs.len()),
        ];
        let n = ASCII.len().max(info.len());
        (0..n)
            .map(|i| {
                let a = ASCII.get(i).copied().unwrap_or("");
                let b = info.get(i).map(|s| s.as_str()).unwrap_or("");
                format!("{a:<24} {b}").trim_end().to_string()
            })
            .collect()
    }

    fn exec_zeta(&mut self, args: &[&str]) -> Vec<String> {
        if args.is_empty() {
            return vec!["run 'zeta -Help' for usage.".to_string()];
        }
        let sub_raw = args[0];
        let sub = sub_raw.trim_start_matches('-').to_lowercase();
        match sub.as_str() {
            "help" => vec![
                "No worries it's very simple".to_string(),
                "zeta -Provide <construct>   download and install a construct".to_string(),
                "zeta -List                  list provided constructs".to_string(),
                "zeta -Inspect <construct>   show index entry details".to_string(),
                "zeta -Localize <word>       search the index".to_string(),
                "zeta -Delete <construct>    remove a construct".to_string(),
                "zeta -Solve <construct>     check dependencies (simulated)".to_string(),
                "index source: zeta-index (github.com/gretagen/zeta-index)".to_string(),
                format!(
                    "index status: {} ({} entries)",
                    self.source,
                    self.entries.len()
                ),
            ],
            "list" => {
                if self.constructs.is_empty() {
                    vec!["no constructs provided yet. the disk is quiet.".to_string()]
                } else {
                    let mut out = vec![format!("provided constructs ({}):", self.constructs.len())];
                    for c in &self.constructs {
                        out.push(format!("  {c}"));
                    }
                    out
                }
            }
            "inspect" => {
                let Some(name) = args.get(1) else {
                    return vec!["zeta -Inspect expects a construct name".to_string()];
                };
                match self.entries.iter().find(|e| &e.name == *name) {
                    Some(e) => vec![
                        format!("name:    {}", e.name),
                        format!("version: {}", e.version),
                        format!("summary: {}", e.summary),
                        format!(
                            "hash:    {}...",
                            e.file_hash.chars().take(12).collect::<String>()
                        ),
                        format!(
                            "size:    {}",
                            self.sizes
                                .get(&e.name)
                                .map(|s| human_size(*s))
                                .unwrap_or_else(|| "unknown".to_string())
                        ),
                    ],
                    None => vec![format!("construct '{name}' not found in the index")],
                }
            }
            "localize" => {
                let Some(word) = args.get(1) else {
                    return vec!["zeta -Localize expects a search word".to_string()];
                };
                let w = word.to_lowercase();
                let hits: Vec<&ZetaEntry> = self
                    .entries
                    .iter()
                    .filter(|e| {
                        e.name.to_lowercase().contains(&w) || e.summary.to_lowercase().contains(&w)
                    })
                    .take(10)
                    .collect();
                if hits.is_empty() {
                    vec![format!("localize: no constructs match '{word}'")]
                } else {
                    let mut out = vec![format!("index matches for '{word}':")];
                    for e in hits {
                        out.push(format!("  {} {} - {}", e.name, e.version, e.summary));
                    }
                    out
                }
            }
            "provide" | "reprovide" => {
                let Some(name) = args.get(1) else {
                    return vec!["zeta -Provide expects a construct name".to_string()];
                };
                let name = (*name).to_string();
                if self.constructs.contains(&name) {
                    return vec![format!("'{name}' is already provided.")];
                }
                if !self.entries.iter().any(|e| e.name == name) {
                    return vec![format!(
                        "construct '{name}' not found in the index (source: {})",
                        self.source
                    )];
                }
                if self.download.is_some() {
                    return vec!["zeta: a download is already running".to_string()];
                }
                match self.sizes.get(&name).copied() {
                    Some(size) => {
                        self.begin_download(name.clone(), size);
                        vec![format!("fetching size from index... {name}")]
                    }
                    None => {
                        self.start_size_fetch(&name);
                        vec![format!("resolving size for {name}...")]
                    }
                }
            }
            "delete" => {
                let Some(name) = args.get(1) else {
                    return vec!["zeta -Delete expects a construct name".to_string()];
                };
                if let Some(pos) = self.constructs.iter().position(|c| c == name) {
                    self.constructs.remove(pos);
                    vec![format!("deleted {name}. the void says thanks.")]
                } else {
                    vec![format!("'{name}' is not provided")]
                }
            }
            "solve" => {
                let name = args.get(1).copied().unwrap_or("?");
                vec![format!(
                    "solve: dependencies for {name} satisfied (simulated)."
                )]
            }
            "test" => {
                let name = args.get(1).copied().unwrap_or("?");
                if self.constructs.iter().any(|c| c == name) {
                    vec![format!("test: {name} present and probably fine.")]
                } else {
                    vec![format!("test: {name} not provided.")]
                }
            }
            "localprovide" | "transcend" | "forget" => vec![
                format!("zeta -{sub_raw} is not simulated in this terminal."),
                "try -Provide, -List, -Inspect, -Localize or -Delete.".to_string(),
            ],
            _ => vec![format!(
                "the command \"{sub_raw}\" is a part of your delusion"
            )],
        }
    }
}

/// Format the current unix time as a plain date string without chrono.
fn format_date_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    // civil-from-days (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let weekday_names = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    let wd = weekday_names[(days.rem_euclid(7)) as usize];
    let month_names = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {} {:2} {:02}:{:02}:{:02} UTC {}",
        wd,
        month_names[(m - 1) as usize],
        d,
        tod / 3600,
        (tod / 60) % 60,
        tod % 60,
        year
    )
}

struct ConfigOption {
    label: String,
    value: String,
    options: Vec<String>,
    selected: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RepairTool {
    Inspect,
    Driver,
    Meter,
    Air,
    Probe,
    Cable,
    Paste,
    Spare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DellIncidentPhase {
    FansSpin,
    DisplayFlicker,
    FirmwareErrors,
    Overheat,
    HardwareWarnings,
    ScreenDistortion,
    PartsShaking,
    BootLoop,
    Complete,
}

/// Linux hostname rules used by the installer: 1-63 chars, letters, digits
/// and hyphens, must start and end with a letter or digit.
pub(crate) fn validate_hostname(name: &str) -> Result<(), &'static str> {
    if name.is_empty() {
        return Err("hostname is empty");
    }
    if name.len() > 63 {
        return Err("hostname is longer than 63 characters");
    }
    let chars: Vec<char> = name.chars().collect();
    if !chars[0].is_ascii_alphanumeric() || !chars[chars.len() - 1].is_ascii_alphanumeric() {
        return Err("hostname must start and end with a letter or digit");
    }
    if !chars.iter().all(|c| c.is_ascii_alphanumeric() || *c == '-') {
        return Err("only letters, digits and hyphens are allowed");
    }
    Ok(())
}

pub(crate) fn check_login(user: &str, pass: &str) -> bool {
    // simulated HaliadeSYS account created by this installer. in-game only.
    user.trim() == "haliade" && pass == "root"
}

/// Simulated filesystem contents, generated from the installation config.
fn sim_files(
    hostname: &str,
    init: InitSystem,
    timezone: &str,
    bootloader: &str,
) -> Vec<(String, String)> {
    let os_release = "NAME=HaliadeSYS\nPRETTY_NAME=\"HaliadeSYS 1.0 (Savonius)\"\nID=haliade\nVERSION_ID=1.0\nVERSION_CODENAME=savonius\nHOME_URL=https://github.com/gretagen/HaliadeSYS\n".to_string();
    let limine_conf = format!(
        "// /boot/limine.conf (simulated excerpt, generated by the installer)\ntimeout: 3\n\n/HaliadeSYS\n    cmdline: quiet init={}\n",
        init.init_path()
    );
    vec![
        ("/etc/hostname".to_string(), format!("{hostname}\n")),
        ("/etc/os-release".to_string(), os_release),
        ("/etc/limine.conf".to_string(), limine_conf.clone()),
        ("/boot/limine.conf".to_string(), limine_conf),
        (
            "/home/haliade/README.txt".to_string(),
            format!(
                "Welcome to HaliadeSYS on {hostname}.\nType 'help' or 'zeta -Help' in the terminal.\nGeneration 1 is managed by Chronos. ZETA provides constructs.\n"
            ),
        ),
        (
            "/usr/share/haliade/motd".to_string(),
            "Zenith Energy Turbine Archiver, standing by.\n".to_string(),
        ),
        (
            "/etc/nacelle/config.lua".to_string(),
            NacelleConfig {
                hostname: hostname.to_string(),
                timezone: timezone.to_string(),
                locale: "en_US.UTF-8".to_string(),
                keymap: "us".to_string(),
                console_font: "latarcyrheb-sun16".to_string(),
                init,
                bootloader: bootloader.to_string(),
            }
            .text(),
        ),
        ("/home/haliade/.theshrc".to_string(), THESHRC_DEFAULT.to_string()),
        (
            "/usr/share/haliade/about.txt".to_string(),
            "HaliadeSYS by Gretagen and contributors.\nDell Thrower 2 is an unofficial fan-made tribute.\n".to_string(),
        ),
    ]
}

/// One Chronos generation snapshot of the installed system configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedGeneration {
    pub hostname: String,
    pub init: InitSystem,
    pub bootloader: String,
}

/// Timezones offered by the installer and accepted by Nacelle validation.
pub(crate) const TIMEZONES: [&str; 15] = [
    "UTC",
    "Europe/London",
    "Europe/Berlin",
    "Europe/Paris",
    "America/New_York",
    "America/Chicago",
    "America/Los_Angeles",
    "America/Sao_Paulo",
    "Africa/Cairo",
    "Asia/Dubai",
    "Asia/Kolkata",
    "Asia/Shanghai",
    "Asia/Tokyo",
    "Australia/Sydney",
    "Pacific/Auckland",
];

impl InstallationMission {
    pub fn new() -> Self {
        let skip_button =
            Button::new(Rect::new(screen_width() - 140.0, 20.0, 120.0, 40.0), "SKIP").ghost();
        let next_button = Button::new(
            Rect::new(
                screen_width() / 2.0 - 100.0,
                screen_height() - 100.0,
                200.0,
                50.0,
            ),
            "CONTINUE",
        );
        let partition_slider = Slider::new(
            Rect::new(
                screen_width() / 2.0 - 200.0,
                screen_height() / 2.0,
                400.0,
                20.0,
            ),
            "Root Partition Size",
            0.3,
            0.9,
            0.6,
        );

        let config_options = vec![
            ConfigOption {
                label: "Hostname".to_string(),
                value: "haliade".to_string(),
                options: vec![
                    "haliade".to_string(),
                    "dell-thrower".to_string(),
                    "localhost".to_string(),
                ],
                selected: 0,
            },
            ConfigOption {
                label: "Timezone".to_string(),
                value: "UTC".to_string(),
                options: TIMEZONES.iter().map(|s| s.to_string()).collect(),
                selected: 0,
            },
            ConfigOption {
                label: "Init System".to_string(),
                value: "openrc".to_string(),
                options: vec![
                    "openrc".to_string(),
                    "runit".to_string(),
                    "dinit".to_string(),
                    "systemd".to_string(),
                    "shepherd".to_string(),
                ],
                selected: 0,
            },
            ConfigOption {
                label: "Bootloader".to_string(),
                value: "limine".to_string(),
                options: vec!["limine".to_string(), "grub".to_string()],
                selected: 0,
            },
            ConfigOption {
                label: "Packages".to_string(),
                value: "minimal".to_string(),
                options: vec![
                    "minimal".to_string(),
                    "desktop".to_string(),
                    "server".to_string(),
                    "developer".to_string(),
                ],
                selected: 1,
            },
        ];

        Self {
            current_step: InstallationStep::NotStarted,
            step_progress: 0.0,
            step_timer: 0.0,
            animation_timer: 0.0,
            messages: Vec::new(),
            message_index: 0,
            message_timer: 0.0,
            typing_effect: 0.0,
            show_skip: true,
            skip_button,
            next_button,
            partition_slider,
            config_options,
            selected_config: 0,
            dell_incident_phase: DellIncidentPhase::FansSpin,
            incident_timer: 0.0,
            return_to_menu: false,
            glitch_intensity: 0.0,
            power_on: false,
            power_cable_plugged: false,
            bios_secure_boot: true,
            boot_order: vec!["NVMe", "USB", "Network"],
            disk_confirmed: false,
            install_taps: 0,
            usb_pulled: false,
            ending: false,
            reduced_motion: false,
            flashing_reduction: false,
            skip_menu: false,
            recovery_fault: 0,
            recovery_inspected: false,
            recovery_cause: None,
            recovery_feedback: String::new(),
            fan_clips: 0,
            fan_puffs: 0,
            wipe_hold: 0.0,
            paste_hold: 0.0,
            paste_done: false,
            screws_clicked: [false; 4],
            ram_hold: 0.0,
            ram_seated: false,
            cable_reseated: false,
            cell_swapped: false,
            clock_set: false,
            boot_first: false,
            panel_on: false,
            idle_timer: 0.0,
            wrong_guesses: 0,
            hostname_input: "haliade".to_string(),
            hostname_editing: false,
            hostname_error: None,
            managed: false,
            limine_selected: 0,
            limine_timer: 0.0,
            limine_notice: None,
            boot_lines: Vec::new(),
            boot_shown: 0,
            login_user: String::new(),
            login_pass: String::new(),
            login_focus: 0,
            login_error: None,
            term: TerminalState::new(),
            boot_generations: Vec::new(),
            boot_override: None,
            recovery_tool: RepairTool::Inspect,
            spare_fan: true,
            spare_cooler: true,
            coin_cells: 2,
            fan_air_hold: 0.0,
            fan_new_installed: false,
            cooler_new_installed: false,
            fan_curve_raised: false,
            generation_restored: false,
            ram_moved_slot: false,
            diagnostics_shown: [false; 4],
            fault_quality: [0; 4],
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        save_data: &mut SaveData,
        settings: &Settings,
    ) {
        self.animation_timer += dt;
        self.reduced_motion = settings.reduced_motion();
        self.flashing_reduction = settings.flashing_reduction();

        // the final "HaliadeSYS is now running" screen auto-returns: no skip button there
        if self.show_skip && !self.skip_menu && self.current_step != InstallationStep::Complete {
            self.skip_button.rect = Rect::new(screen_width() - 140.0, 20.0, 120.0, 40.0);
            if self.skip_button.update(dt, mouse_pos()) {
                self.skip_menu = true;
                return;
            }
        }

        if self.skip_menu {
            self.update_skip_menu(audio, save_data, settings);
            self.update_messages(dt);
            return;
        }

        match self.current_step {
            InstallationStep::NotStarted => {
                self.start_installation(audio);
            }
            InstallationStep::DellBoot => self.update_dell_boot(dt, audio),
            InstallationStep::BiosEntry => self.update_bios_entry(dt, audio, settings),
            InstallationStep::InstallationMedia => {
                self.update_installation_media(dt, audio, settings)
            }
            InstallationStep::DiskSelection => self.update_disk_selection(dt, audio, settings),
            InstallationStep::Partitioning => self.update_partitioning(dt, audio, settings),
            InstallationStep::Installation => {
                self.update_installation(dt, audio, settings, save_data)
            }
            InstallationStep::Configuration => self.update_configuration(dt, audio, settings),
            InstallationStep::FirstBoot => self.update_first_boot(dt, audio, settings),
            InstallationStep::PowerOn => self.update_power_on(dt, audio, settings, save_data),
            InstallationStep::LimineBoot => self.update_limine(dt, audio, settings),
            InstallationStep::InitBoot => self.update_init_boot(dt, audio, settings),
            InstallationStep::Login => {
                if self.update_login(dt, audio, settings) {
                    self.current_step = InstallationStep::TerminalEnv;
                    self.init_terminal(save_data);
                }
            }
            InstallationStep::TerminalEnv => self.update_terminal(dt, audio, settings, save_data),
            InstallationStep::BootReady => self.update_boot_ready(dt, audio, settings),
            InstallationStep::DellIncident => {
                self.update_dell_incident(dt, audio, save_data, settings)
            }
            InstallationStep::Desktop => self.update_desktop(dt, audio, save_data),
            InstallationStep::Recovery => self.update_recovery(dt, audio, save_data, settings),
            InstallationStep::Complete => {
                self.step_timer += dt;
                if self.step_timer > 2.5 {
                    self.return_to_menu = true;
                }
            }
        }

        self.update_messages(dt);
    }

    fn start_installation(&mut self, audio: &mut AudioManager) {
        self.current_step = InstallationStep::DellBoot;
        self.step_progress = 0.0;
        self.step_timer = 0.0;
        self.setup_dell_boot_messages();
        audio.play_sound("menu_select");
    }

    fn setup_dell_boot_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Dell BIOS v1.2.3".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Memory test... OK".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.5, 0.8, 0.5, 1.0),
                delay: 0.3,
                auto_advance: true,
            },
            InstallMessage {
                text: "CPU: Intel Core i7-8650U".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.3,
                auto_advance: true,
            },
            InstallMessage {
                text: "Storage: 256GB NVMe".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.3,
                auto_advance: true,
            },
            InstallMessage {
                text: "Press F2 for Setup, F12 for Boot Menu".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 2.0,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_dell_boot(&mut self, dt: f32, audio: &mut AudioManager) {
        if !self.power_on {
            if is_mouse_button_pressed(MouseButton::Left)
                && Self::power_rect().contains(mouse_pos())
            {
                self.power_on = true;
                self.step_timer = 0.0;
                audio.play_sound("fan_spin");
            }
            return;
        }
        self.step_timer += dt;

        if self.step_timer > 3.0 && self.message_index < self.messages.len() - 1 {
            self.advance_message(audio);
        }

        if self.step_timer > 5.0 {
            self.current_step = InstallationStep::BiosEntry;
            self.step_timer = 0.0;
            self.setup_bios_messages();
        }
    }

    fn setup_bios_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Entering BIOS Setup Utility...".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.5, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Secure Boot is ON. The USB boots second.".to_string(),
                speaker: "BIOS",
                color: Color::new(1.0, 0.6, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn bios_ready(&self) -> bool {
        !self.bios_secure_boot && self.boot_order.first() == Some(&"USB")
    }

    fn update_bios_entry(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        }
        let mouse = mouse_pos();
        // clicks land even mid-log; ignoring them until the log finishes just felt broken
        let secure_rect = Rect::new(
            screen_width() / 2.0 - 260.0,
            screen_height() / 2.0 - 120.0,
            520.0,
            44.0,
        );
        if is_mouse_button_pressed(MouseButton::Left) && secure_rect.contains(mouse) {
            self.bios_secure_boot = !self.bios_secure_boot;
            audio.play_sound("menu_select");
        }
        // click USB to move it to the top; the list reorders live
        for i in 0..self.boot_order.len() {
            let rect = Rect::new(
                screen_width() / 2.0 - 260.0,
                screen_height() / 2.0 - 60.0 + i as f32 * 48.0,
                520.0,
                40.0,
            );
            if is_mouse_button_pressed(MouseButton::Left) && rect.contains(mouse) {
                if self.boot_order[i] == "USB" && i != 0 {
                    self.boot_order.remove(i);
                    self.boot_order.insert(0, "USB");
                    audio.play_sound("menu_navigate");
                }
            }
        }
        // confirm stays dead until both are right. no partial boots.
        let ready = self.bios_ready();
        self.next_button.rect = StageLayout::new().action_rect(260.0);
        self.next_button.label = "Save & boot from USB".to_string();
        self.next_button.enabled = ready;
        if ready && self.next_button.update(dt, mouse) {
            self.current_step = InstallationStep::InstallationMedia;
            self.step_timer = 0.0;
            self.setup_media_messages();
        }
    }

    fn setup_media_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "HaliadeSYS Live Environment".to_string(),
                speaker: "LIMINE",
                color: Color::new(0.0, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Welcome to HaliadeSYS 1.0 (Savonius)".to_string(),
                speaker: "LIMINE",
                color: Color::new(0.5, 0.9, 0.5, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Select installation media: HaliadeSYS USB".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 1.5,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_installation_media(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        settings: &Settings,
    ) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse = mouse_pos();
            if Self::media_entry_rect(0).contains(mouse) {
                self.current_step = InstallationStep::DiskSelection;
                self.step_timer = 0.0;
                self.setup_disk_messages();
            } else if Self::media_entry_rect(1).contains(mouse) {
                self.push_log(
                    "NOTEBOOK",
                    "Generations unlock after the install.",
                    Color::new(0.85, 0.8, 0.5, 1.0),
                );
                audio.play_sound("error_beep");
            }
        }
    }

    fn setup_disk_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Detected disks:".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "/dev/nvme0n1 - 256GB Dell NVMe".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Select target disk: /dev/nvme0n1".to_string(),
                speaker: "INSTALLER",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 1.5,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_disk_selection(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        }
        if !self.disk_confirmed {
            if is_mouse_button_pressed(MouseButton::Left)
                && Self::disk_entry_rect().contains(mouse_pos())
            {
                self.disk_confirmed = true;
                audio.play_sound("menu_select");
            }
            return;
        }
        self.next_button.rect = StageLayout::new().action_rect(300.0);
        self.next_button.label = "Erase this pretend disk".to_string();
        if self.next_button.update(dt, mouse_pos()) {
            self.current_step = InstallationStep::Partitioning;
            self.step_timer = 0.0;
            self.setup_partition_messages();
        }
    }

    fn setup_partition_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Partitioning /dev/nvme0n1".to_string(),
                speaker: "CFDISK",
                color: Color::new(0.5, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Creating EFI System Partition (1.5GB)...".to_string(),
                speaker: "CFDISK",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Creating Root Partition (remaining)...".to_string(),
                speaker: "CFDISK",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Adjust root partition size if needed".to_string(),
                speaker: "CFDISK",
                color: Color::new(0.8, 0.8, 0.5, 1.0),
                delay: 2.0,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_partitioning(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() - 1 {
            self.update_message_timing(dt, audio, settings);
        } else {
            self.partition_slider.rect = Rect::new(
                screen_width() / 2.0 - 200.0,
                screen_height() / 2.0 + 50.0,
                400.0,
                20.0,
            );
            self.partition_slider.update(dt, mouse_pos());

            // only the confirm plate writes partitions. slider release advancing was the bug.
            self.next_button.rect = StageLayout::new().action_rect(220.0);
            self.next_button.label = "Write partitions".to_string();
            if self.next_button.update(dt, mouse_pos()) {
                self.current_step = InstallationStep::Installation;
                self.step_timer = 0.0;
                self.setup_installation_messages();
            }
        }
    }

    fn init_install_messages(&self) -> Vec<InstallMessage> {
        let init = self.selected_init();
        let color = Color::new(0.6, 0.9, 0.6, 1.0);
        init.install_steps()
            .into_iter()
            .map(|text| InstallMessage {
                text,
                speaker: "INIT",
                color,
                delay: 1.2,
                auto_advance: true,
            })
            .collect()
    }

    fn setup_installation_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Running zstrappa --uefi /dev/nvme0n1p2 /dev/nvme0n1p1".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.0, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Converting root to BTRFS...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Converting boot to FAT32...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Bootstrapping HaliadeSYS...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.5, 0.7, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Copying system files...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Installing bootloader (Limine)...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Adding firmware boot entry...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Installation complete! Rebooting...".to_string(),
                speaker: "ZSTRAPPA",
                color: Color::new(0.0, 1.0, 0.5, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
        ];
        self.messages.extend(self.init_install_messages());
        self.message_index = 0;
        self.message_timer = 0.0;
        self.step_progress = 0.0;
    }

    fn update_installation(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        settings: &Settings,
        save_data: &mut SaveData,
    ) {
        self.step_progress += dt / 15.0;

        // tapping the chute is optional charity for the bolt count
        let chute = Rect::new(
            screen_width() - 230.0,
            screen_height() / 2.0 - 90.0,
            170.0,
            170.0,
        );
        if is_mouse_button_pressed(MouseButton::Left) && chute.contains(mouse_pos()) {
            self.install_taps += 1;
            if self.install_taps % 5 == 0 {
                save_data.add_currency(10);
                audio.play_sound("coin");
            } else {
                audio.play_sound("menu_navigate");
            }
        }

        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        } else if self.step_progress >= 1.0 {
            self.current_step = InstallationStep::Configuration;
            self.step_timer = 0.0;
            self.setup_config_messages();
        }
    }

    fn selected_init(&self) -> InitSystem {
        InitSystem::from_name(&self.config_options[2].value)
    }

    fn is_grub_bootloader(&self) -> bool {
        self.config_options[3].value == "grub"
    }

    fn boot_entry_count(&self) -> usize {
        if self.is_grub_bootloader() {
            4
        } else {
            3
        }
    }

    fn selected_hostname(&self) -> String {
        self.config_options[0].value.clone()
    }

    /// Jump straight into the power-on screen of an already installed system.
    pub fn new_manage(
        hostname: String,
        init: InitSystem,
        constructs: Vec<String>,
        bootloader: String,
    ) -> Self {
        let mut m = Self::new();
        m.managed = true;
        m.show_skip = false;
        m.hostname_input = hostname.clone();
        m.config_options[0].value = hostname;
        m.config_options[0].selected = 0;
        m.config_options[2].value = init.name().to_string();
        m.config_options[2].selected = init.index();
        m.config_options[3].options = vec!["limine".to_string(), "grub".to_string()];
        m.config_options[3].selected = if bootloader == "grub" { 1 } else { 0 };
        m.config_options[3].value = bootloader;
        m.term.hostname = m.config_options[0].value.clone();
        m.term.init = init;
        m.term.constructs = constructs;
        m.current_step = InstallationStep::PowerOn;
        m.power_on = false;
        m
    }

    fn setup_config_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "HaliadeSYS Configuration (Nacelle)".to_string(),
                speaker: "NACELLE",
                color: Color::new(0.5, 0.3, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "System Nacelle: Configuring hostname, timezone, init...".to_string(),
                speaker: "NACELLE",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "House Nacelle: Deploying dotfiles and scripts...".to_string(),
                speaker: "NACELLE",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "ZETA: Installing base packages...".to_string(),
                speaker: "ZETA",
                color: Color::new(0.8, 0.6, 1.0, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Chronos: Creating initial generation...".to_string(),
                speaker: "CHRONOS",
                color: Color::new(1.0, 0.8, 0.3, 1.0),
                delay: 1.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Configuration complete. Generating system generation 1.".to_string(),
                speaker: "NACELLE",
                color: Color::new(0.0, 1.0, 0.5, 1.0),
                delay: 2.0,
                auto_advance: true,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn commit_hostname(&mut self, audio: &mut AudioManager) -> bool {
        match validate_hostname(&self.hostname_input) {
            Ok(()) => {
                self.config_options[0].value = self.hostname_input.clone();
                self.hostname_error = None;
                self.hostname_editing = false;
                audio.play_sound("menu_select");
                true
            }
            Err(reason) => {
                self.hostname_error = Some(format!("Invalid hostname: {reason}"));
                audio.play_sound("error_beep");
                false
            }
        }
    }

    fn update_configuration(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        }

        if self.hostname_editing {
            while let Some(c) = get_char_pressed() {
                if (c.is_ascii_alphanumeric() || c == '-') && self.hostname_input.len() < 63 {
                    self.hostname_input.push(c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) && !self.hostname_input.is_empty() {
                self.hostname_input.pop();
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                self.commit_hostname(audio);
            }
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse = mouse_pos();
            for i in 0..self.config_options.len() {
                if Self::config_row_rect(i).contains(mouse) {
                    if i == 0 {
                        // hostname row edits text instead of cycling presets
                        if self.hostname_editing {
                            if !self.commit_hostname(audio) {
                                return;
                            }
                        } else {
                            self.hostname_editing = true;
                            self.hostname_error = None;
                            self.selected_config = 0;
                            audio.play_sound("menu_navigate");
                        }
                        break;
                    }
                    if self.hostname_editing && !self.commit_hostname(audio) {
                        return;
                    }
                    self.selected_config = i;
                    let opt = &mut self.config_options[i];
                    if !opt.options.is_empty() {
                        opt.selected = (opt.selected + 1) % opt.options.len();
                        opt.value = opt.options[opt.selected].clone();
                    }
                    audio.play_sound("menu_navigate");
                    break;
                }
            }
        }
        self.next_button.rect = StageLayout::new().action_rect(220.0);
        self.next_button.label = "Apply".to_string();
        if self.message_index >= self.messages.len() && self.next_button.update(dt, mouse_pos()) {
            if self.hostname_editing && !self.commit_hostname(audio) {
                return;
            }
            self.current_step = InstallationStep::FirstBoot;
            self.step_timer = 0.0;
            self.setup_first_boot_messages();
        }
    }

    fn setup_first_boot_messages(&mut self) {
        self.messages = vec![
            InstallMessage {
                text: "Limine Bootloader v7.x".to_string(),
                speaker: "LIMINE",
                color: Color::new(0.6, 0.6, 0.7, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Booting HaliadeSYS 1.0 (Savonius)...".to_string(),
                speaker: "LIMINE",
                color: Color::new(0.0, 0.8, 1.0, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: format!("{} starting...", self.selected_init().name()),
                speaker: "INIT",
                color: Color::new(0.6, 0.9, 0.6, 1.0),
                delay: 1.0,
                auto_advance: true,
            },
            InstallMessage {
                text: "Mounting filesystems... OK".to_string(),
                speaker: "INIT",
                color: Color::new(0.5, 0.8, 0.5, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "Starting services... OK".to_string(),
                speaker: "INIT",
                color: Color::new(0.5, 0.8, 0.5, 1.0),
                delay: 0.5,
                auto_advance: true,
            },
            InstallMessage {
                text: "HaliadeSYS login:".to_string(),
                speaker: "SYSTEM",
                color: Color::new(0.0, 1.0, 0.5, 1.0),
                delay: 2.0,
                auto_advance: false,
            },
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_first_boot(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
            return;
        }
        self.next_button.rect = StageLayout::new().action_rect(220.0);
        if !self.usb_pulled {
            self.next_button.label = "Pull the USB".to_string();
            if self.next_button.update(dt, mouse_pos()) {
                self.usb_pulled = true;
                self.push_log(
                    "SYSTEM",
                    "USB removed. The disk is in charge now.",
                    Color::new(0.5, 0.9, 0.5, 1.0),
                );
                audio.play_sound("menu_select");
            }
        } else {
            self.next_button.label = "Reboot".to_string();
            if self.next_button.update(dt, mouse_pos()) {
                self.ending = false;
                audio.play_sound("fan_spin");
                self.start_incident();
            }
        }
    }

    fn setup_dell_incident_messages(&mut self) {
        let m = |text: &str, speaker: &'static str, color: Color, delay: f32| InstallMessage {
            text: text.to_string(),
            speaker,
            color,
            delay,
            auto_advance: true,
        };
        self.messages = vec![
            m(
                "HaliadeSYS installed successfully.",
                "SYSTEM",
                Color::new(0.0, 1.0, 0.5, 1.0),
                1.0,
            ),
            m(
                "fan0: 9999 RPM (advertised max: 2200)",
                "SYSTEM",
                Color::new(1.0, 0.7, 0.3, 1.0),
                1.5,
            ),
            m(
                "display: cable reports \"vibes\"",
                "SYSTEM",
                Color::new(1.0, 0.7, 0.3, 1.0),
                2.0,
            ),
            m(
                "ERROR 0x0D311: Dell detected.",
                "FIRMWARE",
                Color::new(1.0, 0.4, 0.4, 1.0),
                2.0,
            ),
            m(
                "Unfortunately, Dell detected Dell.",
                "FIRMWARE",
                Color::new(1.0, 0.35, 0.35, 1.0),
                1.5,
            ),
            m(
                "CPU 97 C. Have you tried not?",
                "SYSTEM",
                Color::new(1.0, 0.6, 0.3, 1.0),
                2.0,
            ),
            m(
                "Time is a suggestion.",
                "CLOCK",
                Color::new(0.85, 0.8, 0.5, 1.0),
                2.0,
            ),
            m(
                "Entering emergency mode.",
                "SYSTEM",
                Color::new(1.0, 0.5, 0.0, 1.0),
                2.0,
            ),
            m(
                "Haliade installed successfully. The Dell did not.",
                "NOTEBOOK",
                Color::new(0.43, 0.9, 0.63, 1.0),
                2.5,
            ),
        ];
        self.message_index = 0;
        self.message_timer = 0.0;
    }

    fn update_dell_incident(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        _save_data: &mut SaveData,
        settings: &Settings,
    ) {
        self.incident_timer += dt;
        self.glitch_intensity = (self.incident_timer / 15.0).min(1.0);

        if self.message_index < self.messages.len() {
            self.update_message_timing(dt, audio, settings);
        }

        match self.dell_incident_phase {
            DellIncidentPhase::FansSpin => {
                if self.incident_timer > 2.0 {
                    self.dell_incident_phase = DellIncidentPhase::DisplayFlicker;
                    audio.play_sound("error_beep");
                }
            }
            DellIncidentPhase::DisplayFlicker => {
                if self.incident_timer > 4.0 {
                    self.dell_incident_phase = DellIncidentPhase::FirmwareErrors;
                }
            }
            DellIncidentPhase::FirmwareErrors => {
                if self.incident_timer > 6.0 {
                    self.dell_incident_phase = DellIncidentPhase::Overheat;
                    audio.play_sound("fan_spin");
                }
            }
            DellIncidentPhase::Overheat => {
                if self.incident_timer > 8.0 {
                    self.dell_incident_phase = DellIncidentPhase::HardwareWarnings;
                }
            }
            DellIncidentPhase::HardwareWarnings => {
                if self.incident_timer > 10.0 {
                    self.dell_incident_phase = DellIncidentPhase::ScreenDistortion;
                }
            }
            DellIncidentPhase::ScreenDistortion => {
                if self.incident_timer > 12.0 {
                    self.dell_incident_phase = DellIncidentPhase::PartsShaking;
                }
            }
            DellIncidentPhase::PartsShaking => {
                if self.incident_timer > 14.0 {
                    self.dell_incident_phase = DellIncidentPhase::BootLoop;
                }
            }
            DellIncidentPhase::BootLoop => {
                if self.incident_timer > 16.0 {
                    self.dell_incident_phase = DellIncidentPhase::Complete;
                    self.go_recovery();
                }
            }
            DellIncidentPhase::Complete => {}
        }
    }

    fn update_message_timing(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if self.message_index >= self.messages.len() {
            return;
        }

        let msg = &self.messages[self.message_index];
        self.message_timer += dt;

        if self.message_timer > msg.delay && msg.auto_advance {
            self.advance_message(audio);
        } else if !msg.auto_advance
            && self.message_timer > 0.3
            && (settings.controls.throw_key.released()
                || is_mouse_button_released(MouseButton::Left))
        {
            // manual messages wait here. the 0.3s gate stops the opening click skipping them too.
            self.advance_message(audio);
        }
    }

    fn advance_message(&mut self, audio: &mut AudioManager) {
        self.message_index += 1;
        self.message_timer = 0.0;
        self.typing_effect = 0.0;
        if self.message_index < self.messages.len() {
            audio.play_sound("menu_navigate");
        }
    }

    fn update_messages(&mut self, dt: f32) {
        if self.message_index < self.messages.len() {
            let _msg = &self.messages[self.message_index];
            self.typing_effect += dt * 30.0;
        }
    }

    fn power_rect() -> Rect {
        Rect::new(
            screen_width() / 2.0 + 64.0,
            screen_height() / 2.0 - 178.0,
            36.0,
            36.0,
        )
    }

    fn media_entry_rect(i: usize) -> Rect {
        Rect::new(
            screen_width() / 2.0 - 150.0,
            screen_height() / 2.0 - 28.0 + i as f32 * 40.0,
            320.0,
            36.0,
        )
    }

    fn disk_entry_rect() -> Rect {
        Rect::new(
            screen_width() / 2.0 - 220.0,
            screen_height() / 2.0 - 24.0,
            440.0,
            48.0,
        )
    }

    fn config_row_rect(i: usize) -> Rect {
        // five 45px rows packed into the content region above the console
        let layout = StageLayout::new();
        let total = 5.0 * 45.0;
        let top = (layout.content_bottom - total).max(76.0);
        Rect::new(
            screen_width() / 2.0 - 200.0,
            top + i as f32 * 45.0,
            400.0,
            40.0,
        )
    }

    fn push_log(&mut self, speaker: &'static str, text: &str, color: Color) {
        // one log entry per line (draw_text has no newline handling)
        for line in text.lines() {
            self.messages.push(InstallMessage {
                text: line.to_string(),
                speaker,
                color,
                delay: 0.0,
                auto_advance: true,
            });
        }
        self.message_index = self.messages.len();
        self.typing_effect = 999.0;
    }

    fn case_rect() -> Rect {
        Rect::new(40.0, 70.0, 680.0, 400.0)
    }

    fn notebook_rect() -> Rect {
        let case_r = Self::case_rect();
        Rect::new(
            case_r.right() + 24.0,
            70.0,
            screen_width() - case_r.right() - 48.0,
            (screen_height() - 100.0).clamp(470.0, 600.0),
        )
    }

    fn hs(fx: f32, fy: f32, fw: f32, fh: f32) -> Rect {
        let c = Self::case_rect();
        Rect::new(c.x + c.w * fx, c.y + c.h * fy, c.w * fw, c.h * fh)
    }

    fn fan_rect() -> Rect {
        Self::hs(0.28, 0.22, 0.26, 0.38)
    }

    fn clip_rect() -> Rect {
        Self::hs(0.88, 0.52, 0.09, 0.16)
    }

    fn ram_rect() -> Rect {
        Self::hs(0.64, 0.16, 0.32, 0.44)
    }

    fn stick_rect() -> Rect {
        Self::hs(0.82, 0.20, 0.12, 0.38)
    }

    fn display_cable_rect() -> Rect {
        Self::hs(0.78, 0.44, 0.16, 0.18)
    }

    fn cell_rect() -> Rect {
        Self::hs(0.12, 0.56, 0.20, 0.28)
    }

    fn screw_rects() -> [Rect; 4] {
        let f = Self::fan_rect();
        let s = 30.0;
        [
            Rect::new(f.x + 4.0, f.y + 4.0, s, s),
            Rect::new(f.right() - s - 4.0, f.y + 4.0, s, s),
            Rect::new(f.x + 4.0, f.bottom() - s - 4.0, s, s),
            Rect::new(f.right() - s - 4.0, f.bottom() - s - 4.0, s, s),
        ]
    }

    fn inspect_rect(&self) -> Rect {
        match self.recovery_fault {
            0 | 1 => Self::fan_rect(),
            2 => Self::ram_rect(),
            _ => Self::cell_rect(),
        }
    }

    fn fault_title(idx: usize) -> &'static str {
        match idx {
            0 => "Screaming fan",
            1 => "Overheating",
            2 => "Flicker and beeps",
            _ => "1970 and wrong boot order",
        }
    }

    fn fault_evidence(idx: usize) -> &'static str {
        match idx {
            0 => "Cable slapping the fan blades.\nA dust bunny with a name tag.",
            1 => "The cooler rocks when nudged.\nPaste dated 2014.",
            2 => "Three beeps. One RAM stick sits at 8 degrees.\nDisplay cable half out.",
            _ => "Coin cell reads 0.4 V.\nThe clock thinks it is 1 Jan 1970.",
        }
    }

    fn fault_causes(idx: usize) -> [&'static str; 3] {
        match idx {
            0 => ["Reinstall Haliade", "Cable slapping the fan", "Hit it"],
            1 => [
                "Dry 2014 paste, loose cooler",
                "Haliade overheating bug",
                "Hit it",
            ],
            2 => [
                "Hit it",
                "Unseated RAM, loose display cable",
                "Haliade display driver",
            ],
            _ => [
                "Dead coin cell, wrong boot order",
                "Throw it",
                "Reinstall Haliade",
            ],
        }
    }

    fn fault_correct(idx: usize) -> usize {
        match idx {
            0 => 1,
            1 => 0,
            2 => 1,
            _ => 0,
        }
    }

    fn wrong_reason(idx: usize, choice: usize) -> &'static str {
        let t = Self::fault_causes(idx)[choice];
        if t == "Reinstall Haliade"
            || t == "Haliade overheating bug"
            || t == "Haliade display driver"
        {
            "Haliade has done nothing wrong."
        } else if t == "Hit it" {
            "It works for two seconds. Then it is worse."
        } else if t == "Throw it" {
            "The Thrower picks it up, looks at you, puts it down."
        } else {
            "The evidence disagrees."
        }
    }

    fn fix_hint(idx: usize) -> &'static str {
        match idx {
            0 => "Clip the orange cable (3 clicks), then blow the fan (3 puffs).",
            1 => "Hold Wipe, hold Paste to a pea, click the 4 screws.",
            2 => "Hold the tilted stick until it clicks. Reseat the cable.",
            _ => "Swap the cell, set the clock, put HaliadeSYS first.",
        }
    }

    fn fault_quality(&self) -> i32 {
        match self.recovery_fault {
            0 => {
                if self.fan_new_installed || (self.fan_clips >= 3 && self.fan_puffs >= 3) {
                    2
                } else if self.fan_air_hold >= 1.5 {
                    1
                } else {
                    0
                }
            }
            1 => {
                if self.cooler_new_installed
                    || (self.paste_done && self.screws_clicked.iter().all(|s| *s))
                {
                    2
                } else if self.fan_curve_raised {
                    1
                } else {
                    0
                }
            }
            2 => {
                if (self.ram_seated && self.cable_reseated) || self.ram_moved_slot {
                    2
                } else if self.cable_reseated {
                    1
                } else {
                    0
                }
            }
            3 => {
                if self.cell_swapped && self.clock_set && self.boot_first {
                    2
                } else if self.generation_restored {
                    1
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    fn fix_complete(&self) -> bool {
        self.fault_quality() > 0
    }

    fn fault_readings(idx: usize) -> [(&'static str, &'static str, &'static str); 3] {
        match idx {
            0 => [
                ("fan voltage", "12.4 V", "12 V"),
                ("fan speed", "9999 rpm", "max 2200"),
                ("cable contact", "intermittent", "solid"),
            ],
            1 => [
                ("cpu temp", "97 C", "<= 70 C"),
                ("paste age", "2014", "fresh"),
                ("cooler torque", "loose", "tight"),
            ],
            2 => [
                ("slot A voltage", "1.08 V", "1.20 V"),
                ("stick angle", "8 deg", "0 deg"),
                ("display link", "half seated", "locked"),
            ],
            _ => [
                ("coin cell", "0.4 V", "3.0 V"),
                ("clock", "1 Jan 1970", "today"),
                ("boot order", "NVMe first", "USB first"),
            ],
        }
    }

    fn tool_rects() -> [Rect; 8] {
        let case_r = Self::case_rect();
        let mut rects = [Rect::new(0.0, 0.0, 80.0, 44.0); 8];
        for (i, r) in rects.iter_mut().enumerate() {
            *r = Rect::new(
                case_r.x + i as f32 * 86.0,
                case_r.bottom() + 8.0,
                80.0,
                44.0,
            );
        }
        rects
    }

    fn tool_from_index(i: usize) -> RepairTool {
        match i {
            1 => RepairTool::Driver,
            2 => RepairTool::Meter,
            3 => RepairTool::Air,
            4 => RepairTool::Probe,
            5 => RepairTool::Cable,
            6 => RepairTool::Paste,
            7 => RepairTool::Spare,
            _ => RepairTool::Inspect,
        }
    }

    fn missing_hint(&self) -> &'static str {
        match self.recovery_fault {
            0 => "Clip the cable, then clear the fan.",
            1 => "Wipe, paste pea dot, four screws.",
            2 => "Seat the stick, reseat the cable.",
            _ => "Cell, clock, boot order.",
        }
    }

    fn setup_fault(&mut self, idx: usize) {
        self.recovery_fault = idx;
        self.recovery_inspected = false;
        self.recovery_cause = None;
        self.recovery_feedback = String::new();
        self.fan_clips = 0;
        self.fan_puffs = 0;
        self.wipe_hold = 0.0;
        self.paste_hold = 0.0;
        self.paste_done = false;
        self.screws_clicked = [false; 4];
        self.ram_hold = 0.0;
        self.ram_seated = false;
        self.cable_reseated = false;
        self.cell_swapped = false;
        self.clock_set = false;
        self.boot_first = false;
        self.idle_timer = 0.0;
        self.push_log(
            "NOTEBOOK",
            &format!("Fault {}: {}", idx + 1, Self::fault_title(idx)),
            Color::new(0.43, 0.9, 0.63, 1.0),
        );
    }

    fn go_recovery(&mut self) {
        self.current_step = InstallationStep::Recovery;
        self.glitch_intensity = 0.0;
        self.setup_fault(0);
        self.push_log(
            "NOTEBOOK",
            "Haliade installed successfully. The Dell did not.",
            Color::new(0.43, 0.9, 0.63, 1.0),
        );
    }

    // where the text block above the buttons ends; mirrors draw_recovery line-by-line
    fn text_bottom(&self) -> f32 {
        let nb = Self::notebook_rect();
        if self.recovery_fault >= 4 {
            let objective = if self.panel_on && !self.power_cable_plugged {
                "Panel on. Plug in the power cable,\nthen press Power."
            } else if self.panel_on {
                "Cable in. Press Power.\nOne screw is left over."
            } else {
                "Click the side panel edge\nto put the cover back."
            };
            return nb.y + 78.0 + 40.0 + objective.lines().count() as f32 * 24.0;
        }
        let mut ty = nb.y + 78.0 + 42.0;
        let objective = if !self.recovery_inspected {
            "Click the part that makes\nthe noise."
        } else if self.recovery_cause.is_none() {
            "What is the cause?\nPick one. Wrong costs nothing."
        } else {
            "Fix it, then press Test."
        };
        ty += objective.lines().count() as f32 * 24.0 + 8.0;
        if self.recovery_inspected {
            ty += Self::fault_evidence(self.recovery_fault).lines().count() as f32 * 22.0 + 6.0;
        }
        if self.diagnostics_shown[self.recovery_fault] {
            ty += 3.0 * 20.0;
        }
        ty
    }

    // buttons always start below the text, capped so the stack still clears the test plate
    fn actions_top(&self) -> f32 {
        (self.text_bottom() + 12.0).min(Self::test_rect().y - 200.0)
    }

    fn cause_rects_at(top: f32) -> [Rect; 3] {
        let nb = Self::notebook_rect();
        [
            Rect::new(nb.x + 24.0, top, nb.w - 48.0, 48.0),
            Rect::new(nb.x + 24.0, top + 58.0, nb.w - 48.0, 48.0),
            Rect::new(nb.x + 24.0, top + 116.0, nb.w - 48.0, 48.0),
        ]
    }

    fn cause_rects(&self) -> [Rect; 3] {
        Self::cause_rects_at(self.actions_top())
    }

    fn fault1_rects(&self) -> (Rect, Rect, Rect) {
        let nb = Self::notebook_rect();
        let top = self.actions_top();
        (
            Rect::new(nb.x + 24.0, top, 150.0, 48.0),
            Rect::new(nb.x + 190.0, top, 150.0, 48.0),
            Rect::new(nb.x + 24.0, top + 58.0, 280.0, 48.0),
        )
    }

    fn fault3_rects(&self) -> (Rect, Rect, Rect) {
        let nb = Self::notebook_rect();
        let top = self.actions_top();
        (
            Rect::new(nb.x + 24.0, top, 200.0, 48.0),
            Rect::new(nb.x + 24.0, top + 58.0, 280.0, 48.0),
            Rect::new(nb.x + 24.0, top + 116.0, 280.0, 44.0),
        )
    }

    fn fault2_rect(&self) -> Rect {
        let nb = Self::notebook_rect();
        Rect::new(nb.x + 24.0, self.actions_top(), 280.0, 48.0)
    }

    fn cable_rect() -> Rect {
        let nb = Self::notebook_rect();
        Rect::new(nb.x + 24.0, Self::test_rect().y - 64.0, 190.0, 52.0)
    }

    fn can_power_on(&self) -> bool {
        self.panel_on && self.power_cable_plugged
    }

    fn test_rect() -> Rect {
        let nb = Self::notebook_rect();
        Rect::new(nb.x + 24.0, nb.bottom() - 68.0, nb.w - 48.0, 52.0)
    }

    fn update_recovery(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        save_data: &mut SaveData,
        settings: &Settings,
    ) {
        let mouse = mouse_pos();
        let mouse_down = is_mouse_button_down(MouseButton::Left);
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        self.idle_timer += dt;

        // reassemble stage
        if self.recovery_fault >= 4 {
            let case_r = Self::case_rect();
            let panel = Rect::new(case_r.right() - 26.0, case_r.y, 26.0, case_r.h);
            if !self.panel_on && pressed && panel.contains(mouse) {
                self.panel_on = true;
                self.idle_timer = 0.0;
                self.push_log(
                    "NOTEBOOK",
                    "One screw left over. Pocket it.",
                    Color::new(0.43, 0.9, 0.63, 1.0),
                );
                audio.play_sound("menu_select");
            }
            if self.panel_on
                && !self.power_cable_plugged
                && pressed
                && Self::cable_rect().contains(mouse)
            {
                self.power_cable_plugged = true;
                self.idle_timer = 0.0;
                self.push_log(
                    "NOTEBOOK",
                    "Power cable in. One less mystery.",
                    Color::new(0.43, 0.9, 0.63, 1.0),
                );
                audio.play_sound("menu_select");
            }
            let power = Self::test_rect();
            if self.panel_on && pressed && power.contains(mouse) {
                if !self.can_power_on() {
                    self.push_log(
                        "NOTEBOOK",
                        "No power. Plug the cable in first.",
                        Color::new(0.85, 0.8, 0.5, 1.0),
                    );
                    audio.play_sound("error_beep");
                    return;
                }
                self.ending = true;
                self.current_step = InstallationStep::Desktop;
                self.step_timer = 0.0;
                audio.play_sound("success_chime");
            }
            let _ = save_data;
            return;
        }

        // tool row actually selects; the meter also pops this fault's readings
        if pressed {
            for (i, rect) in Self::tool_rects().iter().enumerate() {
                if rect.contains(mouse) {
                    self.recovery_tool = Self::tool_from_index(i);
                    if self.recovery_tool == RepairTool::Meter {
                        self.diagnostics_shown[self.recovery_fault] = true;
                    }
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_navigate");
                }
            }
        }

        if !self.recovery_inspected {
            if pressed && self.inspect_rect().contains(mouse) {
                self.recovery_inspected = true;
                self.idle_timer = 0.0;
                self.push_log(
                    "NOTEBOOK",
                    Self::fault_evidence(self.recovery_fault),
                    Color::new(0.85, 0.8, 0.5, 1.0),
                );
                audio.play_sound("menu_navigate");
            }
            return;
        }

        if self.recovery_cause.is_none() {
            for (i, rect) in self.cause_rects().iter().enumerate() {
                if pressed && rect.contains(mouse) {
                    self.idle_timer = 0.0;
                    if i == Self::fault_correct(self.recovery_fault) {
                        self.recovery_cause = Some(i);
                        self.recovery_feedback = Self::fix_hint(self.recovery_fault).to_string();
                        self.push_log(
                            "NOTEBOOK",
                            "Cause found. Now fix it, then Test.",
                            Color::new(0.43, 0.9, 0.63, 1.0),
                        );
                        audio.play_sound("success_chime");
                    } else {
                        self.wrong_guesses += 1;
                        let reason = Self::wrong_reason(self.recovery_fault, i);
                        self.recovery_feedback = reason.to_string();
                        self.push_log("NOTEBOOK", reason, Color::new(1.0, 0.5, 0.4, 1.0));
                        audio.play_sound("error_beep");
                    }
                }
            }
            return;
        }

        match self.recovery_fault {
            0 => {
                if pressed && Self::clip_rect().contains(mouse) && self.fan_clips < 3 {
                    self.fan_clips += 1;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_navigate");
                }
                if pressed
                    && Self::fan_rect().contains(mouse)
                    && self.fan_clips >= 3
                    && self.fan_puffs < 3
                {
                    self.fan_puffs += 1;
                    self.idle_timer = 0.0;
                    audio.play_sound("bounce");
                }
                if self.recovery_tool == RepairTool::Air
                    && Self::fan_rect().contains(mouse)
                    && mouse_down
                {
                    self.fan_air_hold += dt;
                    self.idle_timer = 0.0;
                }
            }
            1 => {
                let (wipe, paste, curve) = self.fault1_rects();
                if pressed && curve.contains(mouse) {
                    self.fan_curve_raised = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
                if wipe.contains(mouse) && mouse_down {
                    self.wipe_hold += dt;
                    self.idle_timer = 0.0;
                }
                if paste.contains(mouse) && mouse_down {
                    self.paste_hold += dt;
                    self.idle_timer = 0.0;
                } else if self.paste_hold > 0.0 && is_mouse_button_released(MouseButton::Left) {
                    if self.paste_hold >= 0.5 && self.paste_hold <= 1.2 && self.wipe_hold >= 1.0 {
                        self.paste_done = true;
                        self.recovery_feedback = "Pea-sized dot. Perfect.".to_string();
                        audio.play_sound("success_chime");
                    } else if self.paste_hold > 1.2 {
                        self.recovery_feedback =
                            "A comic mountain of paste. Wipe and retry.".to_string();
                        self.wipe_hold = 0.0;
                        audio.play_sound("error_beep");
                    } else {
                        self.recovery_feedback = "That dot is homeopathic.".to_string();
                    }
                    self.paste_hold = 0.0;
                }
                if self.paste_done {
                    for (i, rect) in Self::screw_rects().iter().enumerate() {
                        if pressed && rect.contains(mouse) && !self.screws_clicked[i] {
                            self.screws_clicked[i] = true;
                            self.idle_timer = 0.0;
                            audio.play_sound("menu_navigate");
                        }
                    }
                }
            }
            2 => {
                if Self::stick_rect().contains(mouse) && mouse_down {
                    self.ram_hold += dt;
                    self.idle_timer = 0.0;
                    if self.ram_hold >= 0.8 && !self.ram_seated {
                        self.ram_seated = true;
                        audio.play_sound("success_chime");
                    }
                }
                if pressed && Self::display_cable_rect().contains(mouse) {
                    self.cable_reseated = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
                if pressed && self.fault2_rect().contains(mouse) {
                    self.ram_moved_slot = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
            }
            _ => {
                if pressed && Self::cell_rect().contains(mouse) && self.coin_cells > 0 {
                    self.coin_cells -= 1;
                    self.cell_swapped = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("upgrade");
                }
                let (clock, boot, restore) = self.fault3_rects();
                if pressed && restore.contains(mouse) {
                    self.generation_restored = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
                if pressed && clock.contains(mouse) {
                    self.clock_set = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
                if pressed && boot.contains(mouse) {
                    self.boot_first = true;
                    self.idle_timer = 0.0;
                    audio.play_sound("menu_select");
                }
            }
        }

        let test = Self::test_rect();
        if pressed && test.contains(mouse) {
            self.idle_timer = 0.0;
            if self.fix_complete() {
                let pass_line = match self.recovery_fault {
                    0 => "Pitch drops to a hum.",
                    1 => "Temperature needle falls to 41 C.",
                    2 => "Steady picture. One beep.",
                    _ => "POST passes clean.",
                };
                self.push_log("TEST", pass_line, Color::new(0.43, 0.9, 0.63, 1.0));
                audio.play_sound("success_chime");
                if self.recovery_fault >= 3 {
                    self.recovery_fault = 4;
                    self.push_log(
                        "NOTEBOOK",
                        "All faults fixed. Reassemble the case.",
                        Color::new(0.43, 0.9, 0.63, 1.0),
                    );
                } else {
                    let next = self.recovery_fault + 1;
                    self.setup_fault(next);
                }
            } else {
                self.recovery_feedback = self.missing_hint().to_string();
                audio.play_sound("error_beep");
            }
        }
        let _ = settings;
    }

    fn draw_recovery(&self, assets: &AssetManager, ui: &UiManager) {
        use crate::ui::{plate, INK, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );

        let case_r = Self::case_rect();
        plate(case_r, 16.0, crate::ui::PANEL, 3.0);
        if let Some(tex) = assets.art("mission_open_case") {
            draw_texture_ex(
                tex,
                case_r.x + 8.0,
                case_r.y + 8.0,
                Color::new(1.0, 1.0, 1.0, 1.0),
                DrawTextureParams {
                    dest_size: Some(vec2(case_r.w - 16.0, case_r.h - 16.0)),
                    ..Default::default()
                },
            );
        }
        if self.recovery_fault >= 4 && self.panel_on {
            plate(
                Rect::new(case_r.right() - 26.0, case_r.y, 26.0, case_r.h),
                4.0,
                crate::ui::CHASSIS_HI,
                2.0,
            );
        }
        if self.recovery_fault >= 4 && self.panel_on {
            let cable = Self::cable_rect();
            let plugged = self.power_cable_plugged;
            plate(
                cable,
                10.0,
                if plugged { ui.theme.success } else { INK },
                3.0,
            );
            let label = if plugged { "PLUGGED IN" } else { "POWER CABLE" };
            let d = measure_text(label, ui.font("condensed-bold"), 18, 1.0);
            draw_text_ex(
                label,
                cable.center().x - d.width / 2.0,
                cable.center().y + 7.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 18,
                    color: if plugged { INK } else { PAPER },
                    ..Default::default()
                },
            );
        }

        let pulse_alpha = 0.55 + 0.45 * (self.animation_timer * 4.0).sin();
        let hint_active = self.idle_timer > 20.0;
        let outline = |r: Rect, col: Color| {
            crate::ui::plate_colored(r, 8.0, Color::new(0.0, 0.0, 0.0, 0.0), 3.0, col);
        };
        if self.recovery_fault < 4 {
            if !self.recovery_inspected && hint_active {
                let c = Color::new(PAPER.r, PAPER.g, PAPER.b, pulse_alpha);
                outline(self.inspect_rect(), c);
            }
            if self.recovery_cause.is_some() {
                match self.recovery_fault {
                    0 => {
                        outline(Self::clip_rect(), PAPER);
                        outline(Self::fan_rect(), ui.theme.primary);
                        for i in 0..self.fan_clips {
                            draw_circle(
                                Self::clip_rect().x + 8.0 + i as f32 * 10.0,
                                Self::clip_rect().y - 8.0,
                                4.0,
                                ui.theme.warning,
                            );
                        }
                    }
                    1 => {
                        outline(Self::fan_rect(), ui.theme.primary);
                        for (i, rect) in Self::screw_rects().iter().enumerate() {
                            if self.screws_clicked[i] {
                                draw_circle(
                                    rect.center().x,
                                    rect.center().y,
                                    7.0,
                                    ui.theme.success,
                                );
                            } else {
                                draw_circle_lines(
                                    rect.center().x,
                                    rect.center().y,
                                    7.0,
                                    2.0,
                                    PAPER,
                                );
                            }
                        }
                    }
                    2 => {
                        outline(Self::stick_rect(), ui.theme.primary);
                        outline(Self::display_cable_rect(), ui.theme.primary);
                        if self.ram_seated {
                            draw_text_ex(
                                "CLICK",
                                Self::stick_rect().x,
                                Self::stick_rect().y - 8.0,
                                TextParams {
                                    font: ui.font("mono"),
                                    font_size: 14,
                                    color: ui.theme.success,
                                    ..Default::default()
                                },
                            );
                        }
                    }
                    _ => {
                        outline(Self::cell_rect(), ui.theme.primary);
                    }
                }
            }
        }

        // tool row under the case
        {
            let tool_names = [
                "Inspect", "Driver", "Meter", "Air", "Probe", "Cable", "Paste", "Spare",
            ];
            for (i, rect) in Self::tool_rects().iter().enumerate() {
                let selected = Self::tool_from_index(i) == self.recovery_tool;
                plate(*rect, 8.0, if selected { PAPER } else { INK }, 3.0);
                let d = measure_text(tool_names[i], ui.font("condensed-bold"), 16, 1.0);
                draw_text_ex(
                    tool_names[i],
                    rect.center().x - d.width / 2.0,
                    rect.center().y + 5.0,
                    TextParams {
                        font: ui.font("condensed-bold"),
                        font_size: 16,
                        color: if selected { INK } else { PAPER },
                        ..Default::default()
                    },
                );
            }
            let inv = format!(
                "spares: fan x{} · cooler x{} · cells x{}",
                self.spare_fan as u8, self.spare_cooler as u8, self.coin_cells
            );
            draw_text_ex(
                &inv,
                case_r.x,
                case_r.bottom() + 66.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 13,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }

        let nb = Self::notebook_rect();
        plate(nb, 16.0, crate::ui::PANEL, 3.0);
        let title = "NOTEBOOK";
        draw_text_ex(
            title,
            nb.x + 24.0,
            nb.y + 40.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 28,
                color: PAPER,
                ..Default::default()
            },
        );

        let mut ty = nb.y + 78.0;
        let draw_wrapped =
            |ui: &UiManager, text: &str, x: f32, y: &mut f32, size: u16, color: Color| {
                for line in text.lines() {
                    draw_text_ex(
                        line,
                        x,
                        *y,
                        TextParams {
                            font: ui.font("regular"),
                            font_size: size,
                            color,
                            ..Default::default()
                        },
                    );
                    *y += size as f32 + 6.0;
                }
            };

        if self.recovery_fault >= 4 {
            draw_text_ex(
                "REASSEMBLE",
                nb.x + 24.0,
                ty,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 26,
                    color: PAPER,
                    ..Default::default()
                },
            );
            ty += 40.0;
            let objective = if self.panel_on {
                "Panel on. Press Power.\nOne screw is left over."
            } else {
                "Click the side panel edge\nto put the cover back."
            };
            draw_wrapped(
                ui,
                objective,
                nb.x + 24.0,
                &mut ty,
                18,
                ui.theme.text_secondary,
            );
        } else {
            draw_text_ex(
                Self::fault_title(self.recovery_fault),
                nb.x + 24.0,
                ty,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 30,
                    color: PAPER,
                    ..Default::default()
                },
            );
            ty += 42.0;
            let objective = if !self.recovery_inspected {
                "Click the part that makes\nthe noise."
            } else if self.recovery_cause.is_none() {
                "What is the cause?\nPick one. Wrong costs nothing."
            } else {
                "Fix it, then press Test."
            };
            draw_wrapped(
                ui,
                objective,
                nb.x + 24.0,
                &mut ty,
                18,
                ui.theme.text_secondary,
            );
            ty += 8.0;
            if self.recovery_inspected {
                draw_wrapped(
                    ui,
                    Self::fault_evidence(self.recovery_fault),
                    nb.x + 24.0,
                    &mut ty,
                    16,
                    ui.theme.text_primary,
                );
                ty += 6.0;
            }

            if self.diagnostics_shown[self.recovery_fault] {
                for (label, value, normal) in Self::fault_readings(self.recovery_fault) {
                    draw_text_ex(
                        &format!("{label}: {value}  (normal {normal})"),
                        nb.x + 24.0,
                        ty,
                        TextParams {
                            font: ui.font("mono"),
                            font_size: 14,
                            color: ui.theme.warning,
                            ..Default::default()
                        },
                    );
                    ty += 20.0;
                }
            }

            if self.recovery_inspected && self.recovery_cause.is_none() {
                for (i, rect) in self.cause_rects().iter().enumerate() {
                    let hovered = rect.contains(mouse_pos());
                    plate(*rect, 10.0, if hovered { PAPER } else { INK }, 3.0);
                    draw_text_ex(
                        Self::fault_causes(self.recovery_fault)[i],
                        rect.x + 14.0,
                        rect.center().y + 6.0,
                        TextParams {
                            font: ui.font("condensed"),
                            font_size: 20,
                            color: if hovered { INK } else { PAPER },
                            ..Default::default()
                        },
                    );
                }
                ty = self.cause_rects()[2].bottom() + 28.0;
            } else if self.recovery_cause.is_some() {
                match self.recovery_fault {
                    1 => {
                        let (wipe, paste, curve) = self.fault1_rects();
                        for (r, label, done) in [
                            (wipe, "Hold: Wipe", self.wipe_hold >= 1.0),
                            (paste, "Hold: Paste dot", self.paste_done),
                        ] {
                            plate(r, 10.0, if done { ui.theme.success } else { INK }, 3.0);
                            let d = measure_text(label, ui.font("condensed-bold"), 18, 1.0);
                            draw_text_ex(
                                label,
                                r.center().x - d.width / 2.0,
                                r.center().y + 6.0,
                                TextParams {
                                    font: ui.font("condensed-bold"),
                                    font_size: 18,
                                    color: PAPER,
                                    ..Default::default()
                                },
                            );
                        }
                        plate(
                            curve,
                            10.0,
                            if self.fan_curve_raised {
                                ui.theme.success
                            } else {
                                INK
                            },
                            3.0,
                        );
                        draw_text_ex(
                            "Raise fan curve (temporary)",
                            curve.x + 14.0,
                            curve.center().y + 6.0,
                            TextParams {
                                font: ui.font("condensed"),
                                font_size: 19,
                                color: PAPER,
                                ..Default::default()
                            },
                        );
                        draw_text_ex(
                            &format!(
                                "Wipe {:.1}s    Screws: {}/4",
                                self.wipe_hold.min(1.0),
                                self.screws_clicked.iter().filter(|s| **s).count()
                            ),
                            nb.x + 24.0,
                            curve.bottom() + 26.0,
                            TextParams {
                                font: ui.font("mono"),
                                font_size: 15,
                                color: ui.theme.text_secondary,
                                ..Default::default()
                            },
                        );
                        ty = curve.bottom() + 48.0;
                    }
                    3 => {
                        let (clock, boot, restore) = self.fault3_rects();
                        for (r, label, done) in [
                            (clock, "Set clock", self.clock_set),
                            (boot, "HaliadeSYS first", self.boot_first),
                        ] {
                            plate(r, 10.0, if done { ui.theme.success } else { INK }, 3.0);
                            draw_text_ex(
                                label,
                                r.x + 14.0,
                                r.center().y + 6.0,
                                TextParams {
                                    font: ui.font("condensed-bold"),
                                    font_size: 19,
                                    color: PAPER,
                                    ..Default::default()
                                },
                            );
                        }
                        plate(
                            restore,
                            10.0,
                            if self.generation_restored {
                                ui.theme.success
                            } else {
                                INK
                            },
                            3.0,
                        );
                        draw_text_ex(
                            "Restore generation 1 (temporary)",
                            restore.x + 14.0,
                            restore.center().y + 6.0,
                            TextParams {
                                font: ui.font("condensed"),
                                font_size: 18,
                                color: PAPER,
                                ..Default::default()
                            },
                        );
                        if self.cell_swapped {
                            draw_text_ex(
                                "Cell swapped.",
                                nb.x + 24.0,
                                restore.bottom() + 24.0,
                                TextParams {
                                    font: ui.font("regular"),
                                    font_size: 16,
                                    color: ui.theme.success,
                                    ..Default::default()
                                },
                            );
                        }
                        ty = restore.bottom() + 48.0;
                    }
                    2 => {
                        let slot = self.fault2_rect();
                        plate(
                            slot,
                            10.0,
                            if self.ram_moved_slot {
                                ui.theme.success
                            } else {
                                INK
                            },
                            3.0,
                        );
                        draw_text_ex(
                            "Move module to slot 2",
                            slot.x + 14.0,
                            slot.center().y + 6.0,
                            TextParams {
                                font: ui.font("condensed"),
                                font_size: 19,
                                color: PAPER,
                                ..Default::default()
                            },
                        );
                        ty = slot.bottom() + 28.0;
                        draw_wrapped(
                            ui,
                            Self::fix_hint(self.recovery_fault),
                            nb.x + 24.0,
                            &mut ty,
                            17,
                            ui.theme.text_primary,
                        );
                    }
                    _ => {
                        draw_wrapped(
                            ui,
                            Self::fix_hint(self.recovery_fault),
                            nb.x + 24.0,
                            &mut ty,
                            17,
                            ui.theme.text_primary,
                        );
                    }
                }
            }

            if !self.recovery_feedback.is_empty() {
                let mut fy = ty.min(Self::test_rect().y - 12.0);
                draw_wrapped(
                    ui,
                    &self.recovery_feedback.clone(),
                    nb.x + 24.0,
                    &mut fy,
                    16,
                    ui.theme.warning,
                );
            }
        }

        let test = Self::test_rect();
        let (label, active) = if self.recovery_fault >= 4 {
            ("Power on", self.panel_on)
        } else {
            ("Test", self.recovery_cause.is_some())
        };
        let hovered = test.contains(mouse_pos());
        plate(test, 12.0, if active && hovered { PAPER } else { INK }, 3.0);
        let d = measure_text(label, ui.font("condensed-bold"), 24, 1.0);
        draw_text_ex(
            label,
            test.center().x - d.width / 2.0,
            test.center().y + 8.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 24,
                color: if active && hovered { INK } else { PAPER },
                ..Default::default()
            },
        );

        // Haliade health tag on the disk (never changes)
        let tag = Rect::new(
            case_r.x + case_r.w - 220.0,
            case_r.bottom() - 52.0,
            196.0,
            36.0,
        );
        plate(tag, 8.0, ui.theme.success, 2.0);
        let td = measure_text("Haliade: healthy", ui.font("condensed-bold"), 17, 1.0);
        draw_text_ex(
            "Haliade: healthy",
            tag.center().x - td.width / 2.0,
            tag.center().y + 6.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 17,
                color: INK,
                ..Default::default()
            },
        );

        self.draw_message_log_h(
            ui,
            0.0,
            Rect::new(40.0, screen_height() - 170.0, screen_width() - 80.0, 150.0),
        );
    }

    fn update_desktop(&mut self, dt: f32, audio: &mut AudioManager, save_data: &mut SaveData) {
        self.step_timer += dt;
        if self.ending {
            if self.step_timer > 5.0 {
                self.complete_installation(save_data);
                self.current_step = InstallationStep::BootReady;
                self.step_timer = 0.0;
            }
        } else if self.step_timer > 3.0 {
            self.current_step = InstallationStep::DellIncident;
            self.step_timer = 0.0;
            self.incident_timer = 0.0;
            self.dell_incident_phase = DellIncidentPhase::FansSpin;
            self.glitch_intensity = 0.0;
            self.setup_dell_incident_messages();
            audio.play_sound("fan_spin");
        }
    }

    fn draw_desktop(&self, assets: &AssetManager, ui: &UiManager) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );
        let monitor = Rect::new(80.0, 110.0, 660.0, 420.0);
        plate(monitor, 16.0, crate::ui::PANEL, 3.0);

        let hostname = self
            .config_options
            .first()
            .map(|c| c.value.clone())
            .unwrap_or_else(|| "haliade".to_string());
        let mut lines: Vec<String> = Vec::new();
        if self.ending {
            if self.step_timer > 0.8 {
                lines.push("POST... OK".to_string());
            }
            if self.step_timer > 1.8 {
                lines.push("Limine -> OpenRC".to_string());
            }
            if self.step_timer > 2.8 {
                lines.push(format!("{hostname} login:"));
            }
            if self.step_timer > 3.4 {
                let total: i32 = self.fault_quality.iter().sum();
                let rating = if total >= 7 {
                    "Hardware rating: factory fresh (allegedly)."
                } else if total >= 5 {
                    "Hardware rating: running. Mostly."
                } else {
                    "Hardware rating: held together by optimism."
                };
                lines.push(rating.to_string());
                if self.fault_quality.iter().any(|q| *q == 1) {
                    lines.push("Workaround status: active. Do not jank the chassis.".to_string());
                }
            }
            if self.step_timer > 3.8 {
                let full = "system: fine. hardware: we don't talk about it.";
                let n = (((self.step_timer - 3.8) * 30.0) as usize).min(full.chars().count());
                lines.push(full.chars().take(n).collect());
            }
            if lines.is_empty() {
                lines.push("Power on...".to_string());
            }
        } else {
            lines.push("Installation complete.".to_string());
            lines.push("The desktop is calm. For now.".to_string());
        }
        for (i, line) in lines.iter().enumerate() {
            draw_text_ex(
                line,
                monitor.x + 28.0,
                monitor.y + 56.0 + i as f32 * 34.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 19,
                    color: if i + 1 == lines.len() && self.ending {
                        ui.theme.success
                    } else {
                        ui.theme.text_primary
                    },
                    ..Default::default()
                },
            );
        }

        // the tower, smiling calmly at the right
        assets.draw_dell_sprite(
            crate::game::garage::DellModel::Classic,
            crate::assets::DellMood::Calm,
            vec2(screen_width() - 240.0, screen_height() / 2.0),
            vec2(190.0, 283.0),
            0.0,
            Color::new(1.0, 1.0, 1.0, 1.0),
        );
        if self.ending {
            let t = "HaliadeSYS is running. The Dell has opinions.";
            let d = measure_text(t, ui.font("regular"), 18, 1.0);
            draw_text_ex(
                t,
                screen_width() / 2.0 - d.width / 2.0,
                screen_height() - 60.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }
    }

    fn skip_rects() -> [Rect; 3] {
        let cx = screen_width() / 2.0;
        let cy = screen_height() / 2.0;
        [
            Rect::new(cx - 210.0, cy - 84.0, 420.0, 56.0),
            Rect::new(cx - 210.0, cy - 16.0, 420.0, 56.0),
            Rect::new(cx - 210.0, cy + 52.0, 420.0, 56.0),
        ]
    }

    fn update_skip_menu(
        &mut self,
        audio: &mut AudioManager,
        save_data: &mut SaveData,
        settings: &Settings,
    ) {
        if settings.controls.menu_key.pressed() {
            self.skip_menu = false;
            return;
        }
        let mouse = mouse_pos();
        let rects = Self::skip_rects();
        if !is_mouse_button_released(MouseButton::Left) {
            return;
        }
        let Some(idx) = rects.iter().position(|r| r.contains(mouse)) else {
            return;
        };
        self.skip_menu = false;
        audio.play_sound("menu_select");
        match idx {
            0 => {
                // skip this moment
                match self.current_step {
                    InstallationStep::DellIncident => self.incident_timer = 16.5,
                    InstallationStep::Installation => self.step_progress = 1.0,
                    _ => self.advance_message(audio),
                }
            }
            1 => {
                // skip this act
                match self.current_step {
                    InstallationStep::DellIncident => self.go_recovery(),
                    InstallationStep::Recovery => {
                        self.panel_on = true;
                        self.ending = true;
                        self.current_step = InstallationStep::Desktop;
                        self.step_timer = 0.0;
                    }
                    _ => {
                        self.current_step = InstallationStep::DellIncident;
                        self.step_timer = 0.0;
                        self.incident_timer = 0.0;
                        self.dell_incident_phase = DellIncidentPhase::FansSpin;
                        self.glitch_intensity = 0.0;
                        self.setup_dell_incident_messages();
                    }
                }
            }
            _ => {
                // skip the whole story: menu opens, no story rewards
                save_data.set_installation_skipped();
                self.current_step = InstallationStep::Complete;
                self.step_timer = 0.0;
            }
        }
    }

    fn draw_skip_menu(&self, ui: &UiManager) {
        use crate::ui::{plate, INK, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(INK.r, INK.g, INK.b, 0.7),
        );
        let labels = ["Skip this moment", "Skip this act", "Skip the whole story"];
        for (i, rect) in Self::skip_rects().iter().enumerate() {
            let hovered = rect.contains(mouse_pos());
            plate(*rect, 12.0, if hovered { PAPER } else { INK }, 3.0);
            let d = measure_text(labels[i], ui.font("condensed-bold"), 22, 1.0);
            draw_text_ex(
                labels[i],
                rect.center().x - d.width / 2.0,
                rect.center().y + 7.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 22,
                    color: if hovered { INK } else { PAPER },
                    ..Default::default()
                },
            );
        }
        let hint = "Skipping the story unlocks the menu without story rewards.";
        let d = measure_text(hint, ui.font("regular"), 15, 1.0);
        draw_text_ex(
            hint,
            screen_width() / 2.0 - d.width / 2.0,
            screen_height() / 2.0 + 140.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 15,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
    }

    fn update_power_on(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        settings: &Settings,
        save_data: &SaveData,
    ) {
        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
            return;
        }
        if !self.power_on {
            if is_mouse_button_pressed(MouseButton::Left)
                && Self::power_rect().contains(mouse_pos())
            {
                self.power_on = true;
                self.step_timer = 0.0;
                audio.play_sound("fan_spin");
            }
            return;
        }
        self.step_timer += dt;
        if self.step_timer > 0.9 {
            self.boot_override = None;
            self.boot_generations = if save_data.haliade_generations.is_empty() {
                vec![SavedGeneration {
                    hostname: save_data.installed_hostname.clone(),
                    init: save_data
                        .installed_init
                        .unwrap_or_else(|| self.selected_init()),
                    bootloader: save_data.installed_bootloader.clone(),
                }]
            } else {
                save_data.haliade_generations.clone()
            };
            self.current_step = InstallationStep::LimineBoot;
            self.limine_timer = 0.0;
            self.limine_selected = 0;
            self.step_timer = 0.0;
        }
    }

    fn start_boot_sequence(&mut self, audio: &mut AudioManager) {
        let (host, init) = if let Some((_, gen)) = &self.boot_override {
            (gen.hostname.clone(), gen.init)
        } else {
            (self.selected_hostname(), self.selected_init())
        };
        self.boot_lines = init.boot_lines(&host);
        self.boot_shown = 0;
        self.step_timer = 0.0;
        self.current_step = InstallationStep::InitBoot;
        audio.play_sound("menu_select");
    }

    fn limine_confirm(&mut self, audio: &mut AudioManager) {
        let grub = self.is_grub_bootloader();
        match self.limine_selected {
            0 | 1 if grub => {
                self.boot_lines = self.selected_init().boot_lines(&self.selected_hostname());
                self.boot_shown = 0;
                self.step_timer = 0.0;
                self.current_step = InstallationStep::InitBoot;
                audio.play_sound("menu_select");
            }
            0 => {
                self.boot_lines = self.selected_init().boot_lines(&self.selected_hostname());
                self.boot_shown = 0;
                self.step_timer = 0.0;
                self.current_step = InstallationStep::InitBoot;
                audio.play_sound("menu_select");
            }
            1 => {
                if let Some(gen) = self.boot_generations.last().cloned() {
                    let n = self.boot_generations.len();
                    self.boot_override = Some((n, gen));
                    self.start_boot_sequence(audio);
                } else {
                    self.limine_notice =
                        Some("chronos: generation 1 is the only generation (so far)".to_string());
                    self.limine_timer = 0.0;
                    audio.play_sound("menu_navigate");
                }
            }
            2 if grub => {
                self.limine_notice = Some("Advanced options are outside this story.".to_string());
                self.limine_timer = 0.0;
                audio.play_sound("menu_navigate");
            }
            _ => {
                self.limine_notice = Some(if grub {
                    "UEFI setup is outside this story.".to_string()
                } else {
                    "UEFI shell is outside this story.".to_string()
                });
                self.limine_timer = 0.0;
                audio.play_sound("menu_navigate");
            }
        }
    }

    fn update_limine(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
            return;
        }
        self.limine_timer += dt;
        if self.limine_notice.is_some() {
            if self.limine_timer > 2.2 {
                self.limine_notice = None;
                self.limine_timer = 0.0;
            }
            return;
        }
        if is_key_pressed(KeyCode::Up) {
            let n = self.boot_entry_count();
            self.limine_selected = (self.limine_selected + n - 1) % n;
            audio.play_sound("menu_navigate");
        }
        if is_key_pressed(KeyCode::Down) {
            self.limine_selected = (self.limine_selected + 1) % self.boot_entry_count();
            audio.play_sound("menu_navigate");
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            self.limine_confirm(audio);
            return;
        }
        if self.limine_timer > 6.0 {
            self.limine_selected = 0;
            self.limine_confirm(audio);
        }
    }

    fn finish_init_boot(&mut self) {
        self.current_step = InstallationStep::Login;
        self.login_user.clear();
        self.login_pass.clear();
        self.login_focus = 0;
        self.login_error = None;
        self.step_timer = 0.0;
    }

    fn update_init_boot(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        self.step_timer += dt;
        let total = self.boot_lines.len();
        self.boot_shown = ((self.step_timer / 0.55) as usize).min(total);
        if settings.controls.menu_key.pressed() && self.step_timer > 0.5 {
            self.finish_init_boot();
            return;
        }
        if self.boot_shown >= total && self.step_timer > total as f32 * 0.55 + 0.8 {
            audio.play_sound("menu_select");
            self.finish_init_boot();
        }
    }

    fn login_field_rects() -> (Rect, Rect) {
        let cx = screen_width() / 2.0;
        let cy = screen_height() / 2.0;
        (
            Rect::new(cx - 220.0, cy - 30.0, 440.0, 46.0),
            Rect::new(cx - 220.0, cy + 44.0, 440.0, 46.0),
        )
    }

    fn update_login(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) -> bool {
        let _ = dt;
        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
            return false;
        }
        let (user_rect, pass_rect) = Self::login_field_rects();
        if is_mouse_button_pressed(MouseButton::Left) {
            let m = mouse_pos();
            if user_rect.contains(m) {
                self.login_focus = 0;
            } else if pass_rect.contains(m) {
                self.login_focus = 1;
            }
        }
        if is_key_pressed(KeyCode::Tab) {
            self.login_focus = 1 - self.login_focus;
        }
        while let Some(c) = get_char_pressed() {
            if !(c.is_ascii_graphic() || c == ' ') {
                continue;
            }
            if self.login_focus == 0 && self.login_user.len() < 32 {
                self.login_user.push(c);
            } else if self.login_focus == 1 && self.login_pass.len() < 64 {
                self.login_pass.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            if self.login_focus == 0 {
                self.login_user.pop();
            } else {
                self.login_pass.pop();
            }
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            if check_login(&self.login_user, &self.login_pass) {
                self.login_error = None;
                audio.play_sound("success_chime");
                return true;
            }
            self.login_error = Some("Login incorrect".to_string());
            self.login_pass.clear();
            audio.play_sound("error_beep");
        }
        false
    }

    fn init_terminal(&mut self, save_data: &mut SaveData) {
        self.term.hostname = save_data.installed_hostname.clone();
        self.term.init = save_data
            .installed_init
            .unwrap_or_else(|| self.selected_init());
        self.term.timezone = save_data.installed_timezone.clone();
        self.term.bootloader = save_data.installed_bootloader.clone();
        self.term.constructs = save_data.installed_constructs.clone();
        self.term.model_name = save_data.equipped_dell.name().to_string();
        if save_data.haliade_generations.is_empty() {
            save_data.haliade_generations.push(self.term.snapshot());
            save_data.generation_current = 1;
        }
        self.term.generations = save_data.haliade_generations.clone();
        self.term.generation_current = save_data
            .generation_current
            .clamp(1, self.term.generations.len().max(1));
        let mut boot_note: Option<String> = None;
        if let Some((n, gen)) = self.boot_override.take() {
            self.term.hostname = gen.hostname.clone();
            self.term.init = gen.init;
            self.term.bootloader = gen.bootloader.clone();
            boot_note = Some(format!("booted generation {n} configuration"));
        }
        self.term.files = sim_files(
            &self.term.hostname.clone(),
            self.term.init,
            &self.term.timezone.clone(),
            &self.term.bootloader.clone(),
        );
        self.term.refresh_config_files();
        if let Some((_, rc)) = self
            .term
            .files
            .iter()
            .find(|(p, _)| p == "/home/haliade/.theshrc")
            .cloned()
        {
            self.term.load_theshrc_from(&rc);
        }
        self.term.pending_config = Some(NacelleConfig::from_term(&self.term));
        self.term.started_at = self.animation_timer;
        self.term.now = self.animation_timer;
        self.term.lines = vec![
            format!("HaliadeSYS 1.0 (Savonius) on {}", self.term.hostname),
            "Type 'help' for commands. Type 'zeta -Help' for ZETA.".to_string(),
            "Zenith Energy Turbine Archiver, standing by.".to_string(),
        ];
        if let Some(note) = boot_note {
            self.term.lines.push(note);
        }
        self.term.start_index_fetch();
    }

    fn start_incident(&mut self) {
        self.current_step = InstallationStep::DellIncident;
        self.step_timer = 0.0;
        self.incident_timer = 0.0;
        self.dell_incident_phase = DellIncidentPhase::FansSpin;
        self.glitch_intensity = 0.0;
        self.setup_dell_incident_messages();
    }

    fn exit_terminal(&mut self, audio: &mut AudioManager, save_data: &mut SaveData) {
        save_data.installed_constructs = self.term.constructs.clone();
        let _ = audio;
        if self.managed {
            self.return_to_menu = true;
            return;
        }
        // first install is already completed and booted by now
        self.current_step = InstallationStep::Complete;
        self.step_timer = 0.0;
    }

    fn update_terminal(
        &mut self,
        dt: f32,
        audio: &mut AudioManager,
        settings: &Settings,
        save_data: &mut SaveData,
    ) {
        self.term.now = self.animation_timer;
        self.term.poll_messages();
        if self.term.tick_download(dt).is_some() {
            self.flush_terminal_to_save(save_data);
            audio.play_sound("upgrade");
        }

        if settings.controls.menu_key.pressed() {
            self.exit_terminal(audio, save_data);
            return;
        }

        // held backspace erases at a civilized repeat rate
        if is_key_down(KeyCode::Backspace) {
            self.term.backspace_timer += dt;
            if is_key_pressed(KeyCode::Backspace) || self.term.backspace_timer > 0.45 {
                self.term.input.pop();
                self.term.hist_prefix = None;
                self.term.backspace_timer = 0.0;
            }
        } else {
            self.term.backspace_timer = 0.0;
        }

        if is_key_pressed(KeyCode::Tab) {
            self.term.tab_complete();
        }

        while let Some(c) = get_char_pressed() {
            if (c.is_ascii_graphic() || c == ' ') && self.term.input.len() < 160 {
                self.term.input.push(c);
                self.term.hist_prefix = None;
            }
        }

        if is_key_pressed(KeyCode::Up) && !self.term.history.is_empty() {
            let prefix = self
                .term
                .hist_prefix
                .clone()
                .unwrap_or_else(|| self.term.input.clone());
            let cur = self.term.hist_idx.unwrap_or(self.term.history.len());
            if let Some(idx) = (0..cur)
                .rev()
                .find(|&i| self.term.history[i].starts_with(&prefix))
            {
                self.term.hist_idx = Some(idx);
                self.term.input = self.term.history[idx].clone();
                self.term.hist_prefix = Some(prefix);
            }
        }
        if is_key_pressed(KeyCode::Down) {
            if let Some(idx) = self.term.hist_idx {
                let prefix = self.term.hist_prefix.clone().unwrap_or_default();
                let next = (idx + 1..self.term.history.len())
                    .find(|&i| self.term.history[i].starts_with(&prefix));
                match next {
                    Some(nidx) => {
                        self.term.hist_idx = Some(nidx);
                        self.term.input = self.term.history[nidx].clone();
                    }
                    None => {
                        self.term.hist_idx = None;
                        self.term.hist_prefix = None;
                        self.term.input.clear();
                    }
                }
            }
        }

        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            let line = self.term.input.trim().to_string();
            self.term.input.clear();
            self.term.hist_idx = None;
            if line.is_empty() {
                return;
            }
            self.term.history.push(line.clone());
            self.term
                .lines
                .push(format!("{}{}", self.term.render_prompt(), line));
            let (action, out) = self.term.exec(&line);
            match action {
                TermAction::Clear => self.term.lines.clear(),
                TermAction::Lines => self.term.lines.extend(out),
                TermAction::Exit => {
                    self.exit_terminal(audio, save_data);
                    return;
                }
            }
            self.flush_terminal_to_save(save_data);
        }
    }

    fn flush_terminal_to_save(&self, save_data: &mut SaveData) {
        save_data.installed_hostname = self.term.hostname.clone();
        save_data.installed_init = Some(self.term.init);
        save_data.installed_bootloader = self.term.bootloader.clone();
        save_data.installed_timezone = self.term.timezone.clone();
        save_data.installed_constructs = self.term.constructs.clone();
        save_data.haliade_generations = self.term.generations.clone();
        save_data.generation_current = self.term.generation_current;
    }

    fn draw_power_on(&self, assets: &AssetManager, ui: &UiManager) {
        use crate::ui::{plate, INK, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );
        let center = vec2(screen_width() / 2.0, screen_height() / 2.0 - 20.0);
        // desk
        plate(
            Rect::new(center.x - 330.0, center.y + 150.0, 660.0, 26.0),
            8.0,
            INK,
            2.0,
        );
        // the dell, asleep. tinted down like a screen nobody turned on.
        assets.draw_dell_sprite(
            crate::game::garage::DellModel::Classic,
            crate::assets::DellMood::Ko,
            center,
            vec2(340.0, 287.0),
            0.0,
            Color::new(0.35, 0.35, 0.42, 1.0),
        );
        // screen darkness: heavy when off, lifting as POST starts
        let dim = if self.power_on {
            (0.88 - self.step_timer * 1.4).clamp(0.0, 0.88)
        } else {
            0.82
        };
        draw_rectangle(
            center.x - 150.0,
            center.y - 240.0,
            300.0,
            190.0,
            Color::new(0.0, 0.0, 0.0, dim),
        );
        // power button hole from the BIOS screen, same place on this machine
        let pr = Self::power_rect();
        plate(pr, 8.0, ui.theme.primary, 2.0);
        if !self.power_on {
            let pulse = ((self.animation_timer * 3.0).sin() + 1.0) / 2.0;
            let alpha = 0.35 + pulse * 0.6;
            let ring = Rect::new(pr.x - 7.0, pr.y - 7.0, pr.w + 14.0, pr.h + 14.0);
            draw_rectangle_lines(
                ring.x,
                ring.y,
                ring.w,
                ring.h,
                3.0,
                Color::new(
                    ui.theme.primary.r,
                    ui.theme.primary.g,
                    ui.theme.primary.b,
                    alpha,
                ),
            );
            let hint = "click the power button";
            let hd = measure_text(hint, ui.font("mono"), 15, 1.0);
            draw_text_ex(
                hint,
                center.x - hd.width / 2.0,
                center.y + 215.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 15,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        } else {
            let t = "POST...";
            let td = measure_text(t, ui.font("mono"), 16, 1.0);
            draw_text_ex(
                t,
                center.x - td.width / 2.0,
                center.y + 215.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 16,
                    color: ui.theme.success,
                    ..Default::default()
                },
            );
        }
        let _ = PAPER;
    }

    fn draw_limine_menu(&self, assets: &AssetManager, ui: &UiManager) {
        if self.is_grub_bootloader() {
            self.draw_grub_menu(ui);
            return;
        }
        use crate::ui::{plate, INK, PAPER};
        // real Haliade wallpaper from gretagen/wallpapers-haliade (resized)
        if let Some(tex) = assets.art("haliade_wallpaper") {
            let scale = (screen_width() / tex.width()).max(screen_height() / tex.height());
            let dest = vec2(tex.width() * scale, tex.height() * scale);
            draw_texture_ex(
                tex,
                (screen_width() - dest.x) / 2.0,
                (screen_height() - dest.y) / 2.0,
                Color::new(0.55, 0.55, 0.62, 1.0),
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
            Color::new(INK.r, INK.g, INK.b, 0.58),
        );
        let panel = Rect::new(
            screen_width() / 2.0 - 300.0,
            screen_height() / 2.0 - 170.0,
            600.0,
            330.0,
        );
        plate(panel, 10.0, Color::new(INK.r, INK.g, INK.b, 0.92), 2.0);
        draw_text_ex(
            "LIMINE",
            panel.x + 24.0,
            panel.y + 38.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 18,
                color: ui.theme.primary,
                ..Default::default()
            },
        );
        let gen_label = format!(
            "/Generations//HaliadeSYS (Generation {})",
            self.boot_generations.len().max(1)
        );
        let entries = ["/Haliade SYS", gen_label.as_str(), "UEFI Shell"];
        for (i, entry) in entries.iter().enumerate() {
            let y = panel.y + 80.0 + i as f32 * 46.0;
            let selected = i == self.limine_selected;
            if selected {
                plate(
                    Rect::new(panel.x + 16.0, y - 26.0, panel.w - 32.0, 38.0),
                    6.0,
                    ui.theme.primary,
                    0.0,
                );
            }
            draw_text_ex(
                &format!("{} {}", if selected { ">" } else { " " }, entry),
                panel.x + 28.0,
                y,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 20,
                    color: if selected { INK } else { PAPER },
                    ..Default::default()
                },
            );
        }
        if let Some(notice) = &self.limine_notice {
            draw_text_ex(
                notice,
                panel.x + 24.0,
                panel.bottom() - 24.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: ui.theme.warning,
                    ..Default::default()
                },
            );
        }
        let hint = "Enter: boot    Up/Down: choose";
        let hd = measure_text(hint, ui.font("mono"), 13, 1.0);
        draw_text_ex(
            hint,
            panel.center().x - hd.width / 2.0,
            panel.bottom() + 30.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 13,
                color: PAPER,
                ..Default::default()
            },
        );
    }

    fn draw_grub_menu(&self, ui: &UiManager) {
        use crate::ui::{plate, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            crate::ui::rgb(0x0E1E3C),
        );
        draw_text_ex(
            "GNU GRUB  version 2.12",
            42.0,
            52.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 17,
                color: PAPER,
                ..Default::default()
            },
        );
        let bx = screen_width() / 2.0 - 330.0;
        let by = screen_height() / 2.0 - 150.0;
        let bw = 660.0;
        plate(
            Rect::new(bx, by, bw, 250.0),
            4.0,
            crate::ui::rgb(0x2C5F9E),
            2.0,
        );
        let entries = [
            "HaliadeSYS 1.0 (Savonius)",
            "HaliadeSYS, with Linux hal-lynucks",
            "Advanced options for HaliadeSYS",
            "UEFI Firmware Settings",
        ];
        for (i, entry) in entries.iter().enumerate() {
            let y = by + 52.0 + i as f32 * 48.0;
            let selected = i == self.limine_selected;
            if selected {
                plate(
                    Rect::new(bx + 14.0, y - 27.0, bw - 28.0, 38.0),
                    3.0,
                    PAPER,
                    0.0,
                );
            }
            draw_text_ex(
                entry,
                bx + 32.0,
                y,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 19,
                    color: if selected {
                        crate::ui::rgb(0x1B3A66)
                    } else {
                        PAPER
                    },
                    ..Default::default()
                },
            );
        }
        if let Some(notice) = &self.limine_notice {
            draw_text_ex(
                notice,
                bx + 24.0,
                by + 228.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: crate::ui::rgb(0xFFC15E),
                    ..Default::default()
                },
            );
        }
        let hint_lines = [
            "Use the ^ and v keys to select which entry is highlighted.",
            "Press enter to boot the selected OS, 'e' to edit the commands before booting.",
        ];
        let mut hy = by + 285.0;
        for line in hint_lines {
            draw_text_ex(
                line,
                bx,
                hy,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 13,
                    color: PAPER,
                    ..Default::default()
                },
            );
            hy += 20.0;
        }
    }

    fn draw_init_boot(&self, ui: &UiManager) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.02, 0.02, 0.04, 1.0),
        );
        let mut y = 90.0;
        for (i, line) in self.boot_lines.iter().enumerate().take(self.boot_shown) {
            let col = if i == 0 {
                ui.theme.primary
            } else {
                ui.theme.text_primary
            };
            draw_text_ex(
                line,
                70.0,
                y,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 17,
                    color: col,
                    ..Default::default()
                },
            );
            y += 30.0;
        }
        if (self.animation_timer * 2.0).sin() > 0.0 {
            draw_text_ex(
                "_",
                70.0,
                y,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 17,
                    color: ui.theme.primary,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_login(&self, ui: &UiManager) {
        use crate::ui::{plate, INK, PANEL, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.02, 0.02, 0.04, 1.0),
        );
        let panel = Rect::new(
            screen_width() / 2.0 - 280.0,
            screen_height() / 2.0 - 150.0,
            560.0,
            300.0,
        );
        plate(panel, 12.0, PANEL, 3.0);
        let host = self.selected_hostname();
        let td = measure_text(&host, ui.font("condensed-bold"), 34, 1.0);
        draw_text_ex(
            &host,
            panel.center().x - td.width / 2.0,
            panel.y + 48.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 34,
                color: ui.theme.primary,
                ..Default::default()
            },
        );
        let sub = "HaliadeSYS 1.0 (Savonius) login";
        let sd = measure_text(sub, ui.font("mono"), 13, 1.0);
        draw_text_ex(
            sub,
            panel.center().x - sd.width / 2.0,
            panel.y + 74.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 13,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        let (user_rect, pass_rect) = Self::login_field_rects();
        for (rect, label, value, focus) in [
            (
                user_rect,
                "login:",
                self.login_user.clone(),
                self.login_focus == 0,
            ),
            (
                pass_rect,
                "Password:",
                "\u{2022}".repeat(self.login_pass.chars().count()),
                self.login_focus == 1,
            ),
        ] {
            draw_text_ex(
                label,
                rect.x,
                rect.y - 8.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 13,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
            plate(rect, 8.0, INK, 2.0);
            if focus {
                draw_rectangle_lines(
                    rect.x - 3.0,
                    rect.y - 3.0,
                    rect.w + 6.0,
                    rect.h + 6.0,
                    2.0,
                    ui.theme.primary,
                );
            }
            draw_text_ex(
                &value,
                rect.x + 14.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 17,
                    color: PAPER,
                    ..Default::default()
                },
            );
        }
        if let Some(err) = &self.login_error {
            draw_text_ex(
                err,
                pass_rect.x,
                pass_rect.bottom() + 26.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: ui.theme.error,
                    ..Default::default()
                },
            );
        }
        let hint = "default login: haliade / root";
        let hd = measure_text(hint, ui.font("mono"), 12, 1.0);
        draw_text_ex(
            hint,
            panel.center().x - hd.width / 2.0,
            panel.bottom() - 16.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 12,
                color: ui.theme.text_disabled,
                ..Default::default()
            },
        );
    }

    fn draw_terminal_env(&self, ui: &UiManager) {
        use crate::ui::{plate, INK, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );
        let win = Rect::new(32.0, 32.0, screen_width() - 64.0, screen_height() - 96.0);
        plate(win, 10.0, INK, 3.0);
        let header = format!(
            "{}@{}:{}",
            self.term.user,
            self.term.hostname,
            self.term.prompt_cwd()
        );
        draw_text_ex(
            &header,
            win.x + 18.0,
            win.y + 28.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 13,
                color: ui.theme.primary,
                ..Default::default()
            },
        );
        draw_line(
            win.x + 14.0,
            win.y + 40.0,
            win.right() - 14.0,
            win.y + 40.0,
            1.0,
            ui.theme.border,
        );
        let line_h = 20.0;
        let visible = (((win.h - 76.0 - 30.0) / line_h) as usize).max(1);
        let start = self.term.lines.len().saturating_sub(visible);
        let mut y = win.y + 66.0;
        for line in &self.term.lines[start..] {
            draw_text_ex(
                line,
                win.x + 18.0,
                y,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: PAPER,
                    ..Default::default()
                },
            );
            y += line_h;
        }
        let base = self.term.render_prompt();
        let prompt = format!("{}{}", base, self.term.input);
        draw_text_ex(
            &prompt,
            win.x + 18.0,
            win.bottom() - 22.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 14,
                color: PAPER,
                ..Default::default()
            },
        );
        let pd = measure_text(&prompt, ui.font("mono"), 14, 1.0);
        let mut cursor_x = win.x + 18.0 + pd.width;
        if (self.animation_timer * 2.0).sin() > 0.0 {
            let cd = measure_text("_", ui.font("mono"), 14, 1.0);
            draw_text_ex(
                "_",
                cursor_x,
                win.bottom() - 22.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: ui.theme.primary,
                    ..Default::default()
                },
            );
            cursor_x += cd.width;
        }
        if let Some(ghost) = self.term.ghost_suggestion() {
            draw_text_ex(
                &ghost,
                cursor_x,
                win.bottom() - 22.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: ui.theme.text_disabled,
                    ..Default::default()
                },
            );
        }
    }
    fn update_boot_ready(&mut self, dt: f32, audio: &mut AudioManager, settings: &Settings) {
        if settings.controls.menu_key.pressed() {
            self.return_to_menu = true;
            return;
        }
        self.next_button.rect = StageLayout::new().action_rect(260.0);
        self.next_button.label = "BOOT THE DELL".to_string();
        if self.next_button.update(dt, mouse_pos()) {
            self.power_on = false;
            self.limine_selected = 0;
            self.limine_timer = 0.0;
            self.limine_notice = None;
            self.current_step = InstallationStep::PowerOn;
            self.step_timer = 0.0;
            audio.play_sound("menu_select");
        }
    }

    fn draw_boot_ready(&self, ui: &UiManager) {
        use crate::ui::{plate, INK, PANEL, PAPER};
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            ui.theme.background,
        );
        let panel = Rect::new(
            screen_width() / 2.0 - 300.0,
            screen_height() / 2.0 - 170.0,
            600.0,
            300.0,
        );
        plate(panel, 14.0, PANEL, 3.0);
        let title = "Dell repaired.";
        let td = measure_text(title, ui.font("condensed-bold"), 40, 1.0);
        draw_text_ex(
            title,
            panel.center().x - td.width / 2.0,
            panel.y + 70.0,
            TextParams {
                font: ui.font("condensed-bold"),
                font_size: 40,
                color: ui.theme.success,
                ..Default::default()
            },
        );
        let lines = [
            "All faults fixed. HaliadeSYS is installed.",
            "You can now boot the Dell.",
        ];
        let mut y = panel.y + 125.0;
        for line in lines {
            let d = measure_text(line, ui.font("regular"), 19, 1.0);
            draw_text_ex(
                line,
                panel.center().x - d.width / 2.0,
                y,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 19,
                    color: PAPER,
                    ..Default::default()
                },
            );
            y += 30.0;
        }
        let _ = INK;
        self.next_button
            .draw(&ui.theme, ui.font("condensed-bold"), 19.0);
    }

    fn complete_installation(&mut self, save_data: &mut SaveData) {
        save_data.installed_hostname = self.selected_hostname();
        save_data.installed_init = Some(self.selected_init());
        save_data.installed_bootloader = self.config_options[3].value.clone();
        save_data.installed_timezone = self.config_options[1].value.clone();
        if save_data.haliade_generations.is_empty() {
            save_data.haliade_generations.push(SavedGeneration {
                hostname: save_data.installed_hostname.clone(),
                init: self.selected_init(),
                bootloader: save_data.installed_bootloader.clone(),
            });
            save_data.generation_current = 1;
        }
        save_data.set_installation_complete();
        self.current_step = InstallationStep::Complete;
        self.step_timer = 0.0;
    }

    pub fn should_return(&self) -> bool {
        self.return_to_menu
    }

    pub fn draw(&self, assets: &AssetManager, ui: &UiManager) {
        let glitch = self.glitch_intensity;

        match self.current_step {
            InstallationStep::DellBoot => self.draw_dell_boot(assets, ui, glitch),
            InstallationStep::BiosEntry => self.draw_bios_entry(assets, ui, glitch),
            InstallationStep::InstallationMedia => self.draw_installation_media(assets, ui, glitch),
            InstallationStep::DiskSelection => self.draw_disk_selection(assets, ui, glitch),
            InstallationStep::Partitioning => self.draw_partitioning(assets, ui, glitch),
            InstallationStep::Installation => self.draw_installation(assets, ui, glitch),
            InstallationStep::Configuration => self.draw_configuration(assets, ui, glitch),
            InstallationStep::FirstBoot => self.draw_first_boot(assets, ui, glitch),
            InstallationStep::PowerOn => self.draw_power_on(assets, ui),
            InstallationStep::LimineBoot => self.draw_limine_menu(assets, ui),
            InstallationStep::InitBoot => self.draw_init_boot(ui),
            InstallationStep::Login => self.draw_login(ui),
            InstallationStep::TerminalEnv => self.draw_terminal_env(ui),
            InstallationStep::BootReady => self.draw_boot_ready(ui),
            InstallationStep::DellIncident => self.draw_dell_incident(assets, ui, glitch),
            InstallationStep::Recovery => self.draw_recovery(assets, ui),
            InstallationStep::Desktop => self.draw_desktop(assets, ui),
            InstallationStep::Complete => self.draw_complete(assets, ui),
            _ => self.draw_dell_boot(assets, ui, glitch),
        }

        if self.show_skip && self.current_step != InstallationStep::Complete {
            self.skip_button.draw(&ui.theme, ui.font("bold"), 14.0);
        }

        // verb prompt for the manual media message
        if self.current_step == InstallationStep::InstallationMedia
            && self.message_index < self.messages.len()
            && !self.messages[self.message_index].auto_advance
        {
            let rect = Rect::new(
                screen_width() / 2.0 - 140.0,
                screen_height() - 270.0,
                280.0,
                48.0,
            );
            crate::ui::plate(rect, 12.0, ui.theme.primary, 3.0);
            let t = "Boot from USB";
            let d = measure_text(t, ui.font("condensed-bold"), 22, 1.0);
            draw_text_ex(
                t,
                rect.center().x - d.width / 2.0,
                rect.center().y + 7.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 22,
                    color: crate::ui::text_on_color(ui.theme.primary),
                    ..Default::default()
                },
            );
        }

        if self.skip_menu {
            self.draw_skip_menu(ui);
        }
    }

    fn draw_dell_boot(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_dell_logo(assets, ui, glitch);
        if !self.power_on {
            let p = Self::power_rect();
            crate::ui::plate(p, 8.0, ui.theme.primary, 3.0);
            let rect = Rect::new(p.x - 42.0, p.y + 44.0, 120.0, 40.0);
            crate::ui::plate(rect, 10.0, crate::ui::INK, 3.0);
            let t = "Press power";
            let d = measure_text(t, ui.font("condensed-bold"), 19, 1.0);
            draw_text_ex(
                t,
                rect.center().x - d.width / 2.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 19,
                    color: crate::ui::PAPER,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_bios_entry(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_bios_ui(assets, ui, glitch);
    }

    fn draw_installation_media(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        assets.draw_haliade(
            "logo",
            Vec2::new(screen_width() / 2.0, screen_height() / 2.0 - 50.0),
            2.0,
            ui.theme.primary,
        );
    }

    fn draw_disk_selection(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_disk_ui(assets, ui, glitch);
    }

    fn draw_partitioning(&self, _assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.partition_slider
            .draw(&ui.theme, ui.font("regular"), 16.0);
        if self.message_index >= self.messages.len() - 1 {
            self.next_button.draw(&ui.theme, ui.font("bold"), 18.0);
        }
    }

    fn draw_installation(&self, _assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);

        let bar_w = 500.0;
        let bar_h = 30.0;
        let x = screen_width() / 2.0 - bar_w / 2.0;
        // sit in the content region just above the console
        let y = StageLayout::new().content_bottom - bar_h - 8.0;

        draw_rectangle_rounded(Rect::new(x, y, bar_w, bar_h), 0.5, 8, ui.theme.surface);
        draw_rectangle_rounded_lines(Rect::new(x, y, bar_w, bar_h), 0.5, 8, 2.0, ui.theme.border);
        draw_rectangle_rounded(
            Rect::new(x, y, bar_w * self.step_progress, bar_h),
            0.5,
            8,
            ui.theme.primary,
        );

        let pct = format!("{:.0}%", self.step_progress * 100.0);
        let pct_dims = measure_text(&pct, ui.font("bold"), 16, 1.0);
        draw_text_ex(
            &pct,
            x + bar_w / 2.0 - pct_dims.width / 2.0,
            y + bar_h / 2.0 + 6.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 16,
                color: ui.theme.text_primary,
                ..Default::default()
            },
        );
    }

    fn draw_configuration(&self, _assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_config_options(ui, glitch);
        if let Some(err) = &self.hostname_error {
            let row = Self::config_row_rect(0);
            draw_text_ex(
                err,
                row.x,
                row.bottom() + 24.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: ui.theme.error,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_first_boot(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_limine_boot(assets, ui, glitch);
        // same invisible-button bug as the disk screen had. draw the plate.
        if self.message_index >= self.messages.len() {
            self.next_button
                .draw(&ui.theme, ui.font("condensed-bold"), 18.0);
        }
    }

    fn draw_dell_incident(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        self.draw_message_log(ui, glitch);
        self.draw_incident_effects(assets, ui, glitch);
    }

    fn draw_complete(&self, _assets: &AssetManager, ui: &UiManager) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.1, 0.05, 1.0),
        );

        let text = "HaliadeSYS is now running.";
        let dims = measure_text(text, ui.font("bold"), 32, 1.0);
        draw_text_ex(
            text,
            screen_width() / 2.0 - dims.width / 2.0,
            screen_height() / 2.0 - 50.0,
            TextParams {
                font: ui.font("bold"),
                font_size: 32,
                color: ui.theme.success,
                ..Default::default()
            },
        );

        let text2 = "Dell hardware status: questionable.";
        let dims2 = measure_text(text2, ui.font("regular"), 18, 1.0);
        draw_text_ex(
            text2,
            screen_width() / 2.0 - dims2.width / 2.0,
            screen_height() / 2.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 18,
                color: ui.theme.warning,
                ..Default::default()
            },
        );

        let text3 = "System recovery: successful.";
        let dims3 = measure_text(text3, ui.font("regular"), 18, 1.0);
        draw_text_ex(
            text3,
            screen_width() / 2.0 - dims3.width / 2.0,
            screen_height() / 2.0 + 40.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 18,
                color: ui.theme.text_primary,
                ..Default::default()
            },
        );
    }

    fn draw_message_log(&self, ui: &UiManager, glitch: f32) {
        self.draw_message_log_h(ui, glitch, StageLayout::new().log);
    }

    fn draw_message_log_h(&self, ui: &UiManager, glitch: f32, log: Rect) {
        let log_y = log.y;
        let log_h = log.h;
        let log_x = log.x;
        let log_w = log.w;

        draw_rectangle_rounded(
            Rect::new(log_x, log_y, log_w, log_h),
            0.05,
            12,
            Color::new(0.0, 0.0, 0.0, 0.8),
        );
        draw_rectangle_rounded_lines(
            Rect::new(log_x, log_y, log_w, log_h),
            0.05,
            12,
            1.0,
            ui.theme.border,
        );

        let visible_count = (((log_h - 28.0) / 22.0) as usize).max(1);
        // include the current (typing) message: newest line always visible
        let end = (self.message_index + 1).min(self.messages.len());
        let start = end.saturating_sub(visible_count);

        for i in start..end {
            let msg = &self.messages[i];
            let line_y = log_y + 15.0 + (i - start) as f32 * 22.0;
            let prefix = format!("[{}] ", msg.speaker);
            let full_text = format!("{}{}", prefix, msg.text);

            let display_text: String =
                if i == self.message_index && self.message_index < self.messages.len() {
                    // cut by chars, never bytes. byte slicing panicked on the fancy quotes once.
                    let n = (self.typing_effect as usize).min(full_text.chars().count());
                    full_text.chars().take(n).collect()
                } else {
                    full_text
                };
            let display_text = &display_text;

            let glitch_color = if glitch > 0.0
                && !self.flashing_reduction
                && rand::gen_range(0.0, 1.0) < glitch * 0.1
            {
                Color::new(
                    rand::gen_range(0.0, 1.0),
                    rand::gen_range(0.0, 1.0),
                    rand::gen_range(0.0, 1.0),
                    1.0,
                )
            } else {
                msg.color
            };

            draw_text_ex(
                display_text,
                log_x + 15.0,
                line_y,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 14,
                    color: glitch_color,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_dell_logo(&self, assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        assets.draw_dell(
            "main",
            Vec2::new(screen_width() / 2.0, screen_height() / 2.0 - 100.0),
            0.0,
            1.5,
            ui.theme.text_primary,
        );
    }

    fn draw_bios_ui(&self, _assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        use crate::ui::{plate, INK, PAPER, SILVER};
        let cx = screen_width() / 2.0;

        let secure_rect = Rect::new(cx - 260.0, screen_height() / 2.0 - 120.0, 520.0, 44.0);
        let secure_hovered = secure_rect.contains(mouse_pos());
        plate(
            secure_rect,
            10.0,
            if secure_hovered { SILVER } else { INK },
            3.0,
        );
        let secure_text = format!(
            "Secure Boot: {}",
            if self.bios_secure_boot {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        draw_text_ex(
            &secure_text,
            secure_rect.x + 16.0,
            secure_rect.center().y + 6.0,
            TextParams {
                font: ui.font("condensed"),
                font_size: 20,
                color: if secure_hovered { INK } else { PAPER },
                ..Default::default()
            },
        );

        draw_text_ex(
            "Boot order (click USB to move it first)",
            cx - 260.0,
            screen_height() / 2.0 - 76.0,
            TextParams {
                font: ui.font("regular"),
                font_size: 15,
                color: ui.theme.text_secondary,
                ..Default::default()
            },
        );
        for (i, entry) in self.boot_order.iter().enumerate() {
            let rect = Rect::new(
                cx - 260.0,
                screen_height() / 2.0 - 60.0 + i as f32 * 48.0,
                520.0,
                40.0,
            );
            let is_usb = *entry == "USB";
            let hovered = rect.contains(mouse_pos());
            plate(rect, 8.0, if hovered { SILVER } else { INK }, 3.0);
            let label = format!("{}. {}", i + 1, entry);
            draw_text_ex(
                &label,
                rect.x + 16.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 17,
                    color: if hovered {
                        INK
                    } else if is_usb {
                        ui.theme.success
                    } else {
                        PAPER
                    },
                    ..Default::default()
                },
            );
        }

        // confirm plate (drawn dim until both settings are right)
        let ready = !self.bios_secure_boot && self.boot_order.first() == Some(&"USB");
        if ready {
            self.next_button
                .draw(&ui.theme, ui.font("condensed-bold"), 19.0);
        } else {
            let rect = self.next_button.rect;
            plate(rect, 10.0, INK, 3.0);
            let label = "Save & boot from USB";
            let d = measure_text(label, ui.font("condensed-bold"), 19, 1.0);
            draw_text_ex(
                label,
                rect.center().x - d.width / 2.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("condensed-bold"),
                    font_size: 19,
                    color: ui.theme.text_disabled,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_disk_ui(&self, _assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        use crate::ui::{plate, INK, PAPER};
        // the disk is a plate now; invisible buttons are how we got here
        let rect = Self::disk_entry_rect();
        let hovered = rect.contains(mouse_pos());
        plate(rect, 10.0, if hovered { PAPER } else { INK }, 3.0);
        let label = "/dev/nvme0n1  [256GB]  [DELL NVMe]";
        let d = measure_text(label, ui.font("mono"), 16, 1.0);
        draw_text_ex(
            label,
            rect.center().x - d.width / 2.0,
            rect.center().y + 5.0,
            TextParams {
                font: ui.font("mono"),
                font_size: 16,
                color: if hovered { INK } else { ui.theme.primary },
                ..Default::default()
            },
        );
        if self.disk_confirmed {
            self.next_button
                .draw(&ui.theme, ui.font("condensed-bold"), 18.0);
        } else if self.message_index >= self.messages.len() {
            let hint = "Click the disk to select it";
            let hd = measure_text(hint, ui.font("regular"), 15, 1.0);
            draw_text_ex(
                hint,
                rect.center().x - hd.width / 2.0,
                rect.y - 12.0,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 15,
                    color: ui.theme.text_secondary,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_config_options(&self, ui: &UiManager, _glitch: f32) {
        use crate::ui::{plate, INK, PAPER, SILVER};
        for (i, opt) in self.config_options.iter().enumerate() {
            let rect = Self::config_row_rect(i);
            let selected = i == self.selected_config;
            let hovered = rect.contains(mouse_pos());
            plate(
                rect,
                10.0,
                if selected || hovered { SILVER } else { INK },
                3.0,
            );
            let tc = if selected || hovered { INK } else { PAPER };
            draw_text_ex(
                &opt.label,
                rect.x + 16.0,
                rect.center().y + 6.0,
                TextParams {
                    font: ui.font("condensed"),
                    font_size: 19,
                    color: tc,
                    ..Default::default()
                },
            );
            let val = if i == 0 && self.hostname_editing {
                format!("< {}_ >", self.hostname_input)
            } else {
                format!("< {} >", opt.value)
            };
            let dims = measure_text(&val, ui.font("mono"), 16, 1.0);
            draw_text_ex(
                &val,
                rect.right() - 16.0 - dims.width,
                rect.center().y + 5.0,
                TextParams {
                    font: ui.font("mono"),
                    font_size: 16,
                    color: if selected || hovered {
                        INK
                    } else {
                        ui.theme.primary
                    },
                    ..Default::default()
                },
            );
        }
        if self.message_index >= self.messages.len() {
            self.next_button
                .draw(&ui.theme, ui.font("condensed-bold"), 19.0);
        }
    }

    fn draw_limine_boot(&self, _assets: &AssetManager, ui: &UiManager, _glitch: f32) {
        let entries = ["HaliadeSYS 1.0 (Savonius)", "Generations >"];
        for (i, entry) in entries.iter().enumerate() {
            let y = screen_height() / 2.0 + 50.0 + i as f32 * 40.0;
            let color = if i == 0 {
                ui.theme.success
            } else {
                ui.theme.text_secondary
            };
            draw_text_ex(
                entry,
                screen_width() / 2.0 - 120.0,
                y,
                TextParams {
                    font: ui.font("regular"),
                    font_size: 18,
                    color,
                    ..Default::default()
                },
            );
        }
    }

    fn draw_incident_effects(&self, assets: &AssetManager, ui: &UiManager, glitch: f32) {
        let dell_x = screen_width() / 2.0;
        let dell_y = screen_height() / 2.0 - 50.0;

        let motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
        let shake_x = (self.animation_timer * 50.0).sin() * glitch * 20.0 * motion_scale;
        let shake_y = (self.animation_timer * 30.0).cos() * glitch * 10.0 * motion_scale;

        let color = Color::new(
            ui.theme.text_primary.r * (1.0 - glitch * 0.5) + glitch * 1.0,
            ui.theme.text_primary.g * (1.0 - glitch * 0.5),
            ui.theme.text_primary.b * (1.0 - glitch * 0.5),
            1.0,
        );

        assets.draw_dell(
            "main",
            Vec2::new(dell_x + shake_x, dell_y + shake_y),
            (self.animation_timer * 10.0).sin() * glitch * 0.1,
            1.5,
            color,
        );

        for _i in 0..10 {
            if self.flashing_reduction {
                break;
            }
            let fx = dell_x + rand::gen_range(-100.0, 100.0) * glitch;
            let fy = dell_y + rand::gen_range(-80.0, 80.0) * glitch;
            let fc = Color::new(1.0, rand::gen_range(0.0, 0.5), 0.0, glitch);
            draw_circle(fx, fy, rand::gen_range(2.0, 8.0) * glitch, fc);
        }
    }

    pub fn cleanup(&mut self) {
        self.messages.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mission_with_messages(msgs: Vec<InstallMessage>) -> InstallationMission {
        let mut m = InstallationMission::new();
        m.messages = msgs;
        m.message_index = 0;
        m.message_timer = 0.0;
        m
    }

    fn msg(text: &str, delay: f32, auto: bool) -> InstallMessage {
        InstallMessage {
            text: text.to_string(),
            speaker: "TEST",
            color: Color::new(1.0, 1.0, 1.0, 1.0),
            delay,
            auto_advance: auto,
        }
    }

    #[test]
    fn tokenizer_quotes_vars_and_glob_flags() {
        let env = |k: &str| match k {
            "USER" => "haliade".to_string(),
            "HOME" => "/home/haliade".to_string(),
            _ => String::new(),
        };
        let toks = tokenize_shell("echo 'a b' \"c $USER\" $HOME/x *.txt", &env);
        assert_eq!(toks[0].0, "echo");
        assert_eq!(toks[1], ("a b".to_string(), true));
        assert_eq!(toks[2], ("c haliade".to_string(), true));
        assert_eq!(toks[3], ("/home/haliade/x".to_string(), false));
        assert_eq!(toks[4], ("*.txt".to_string(), false));
    }

    #[test]
    fn levenshtein_and_glob_matching() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("hostname", "hosname"), 1);
        assert_eq!(levenshtein("", "abc"), 3);
        assert!(glob_match("*.txt", "notes.txt"));
        assert!(glob_match("src/*.rs", "src/main.rs"));
        assert!(glob_match("[a-c]x", "bx"));
        assert!(glob_match("a?c", "abc"));
        assert!(!glob_match("a?c", "ac"));
    }

    #[test]
    fn thesh_alias_suggestion_and_casing() {
        let mut term = TerminalState::new();
        term.files = sim_files("testbox", InitSystem::Systemd, "UTC", "limine");
        term.load_theshrc_from(THESHRC_DEFAULT);
        let (_, out) = term.exec("ll");
        assert!(out.iter().any(|l| l.contains("README.txt")), "{out:?}");
        let (_, out) = term.exec("hosname");
        assert!(
            out.iter().any(|l| l.contains("Did you mean 'hostname'?")),
            "{out:?}"
        );
        let (_, out) = term.exec("LS");
        assert!(out.iter().any(|l| l.contains("README.txt")), "{out:?}");
    }

    #[test]
    fn nacelle_spin_and_chronos_flow() {
        let mut term = TerminalState::new();
        term.files = sim_files("haliade", InitSystem::Openrc, "UTC", "limine");
        let (_, out) = term.exec("nacelle set hostname newbox");
        assert!(out.iter().any(|l| l.contains("staged hostname")), "{out:?}");
        let (_, out) = term.exec("nacelle set init bogus");
        assert!(out.iter().any(|l| l.contains("unknown init")), "{out:?}");
        let (_, out) = term.exec("nacelle spin system");
        assert!(
            out.iter().any(|l| l.contains("hostname: writing")),
            "{out:?}"
        );
        assert_eq!(term.hostname, "newbox");
        assert_eq!(term.generations.len(), 1);
        let (_, out) = term.exec("chronos list");
        assert!(out.iter().any(|l| l.contains("gen-1")), "{out:?}");
        let (_, out) = term.exec("chronos rollback 9");
        assert!(out.iter().any(|l| l.contains("not found")), "{out:?}");
        let (_, out) = term.exec("chronos rollback gen-1");
        assert!(out.iter().any(|l| l.contains("staged")), "{out:?}");
    }

    #[test]
    fn ghost_suggestion_and_tab_completion() {
        let mut term = TerminalState::new();
        term.history = vec!["zeta -List".to_string()];
        term.input = "ze".to_string();
        assert_eq!(term.ghost_suggestion(), Some("ta -List".to_string()));
        term.input = "hos".to_string();
        term.tab_complete();
        assert_eq!(term.input, "hostname ");
    }

    #[test]
    fn download_quotes_match_duration() {
        // systemd tarball (14 MB) is slow: runtime slowdownload quote
        let slow = download_quote("systemd", 14_148_943);
        assert!(ZETA_SLOW_QUOTES.contains(&slow), "{slow}");
        // tiny zstrappa tarball (7 KB): default quote
        let fast = download_quote("zstrappa", 7_004);
        assert!(ZETA_DEFAULT_QUOTES.contains(&fast), "{fast}");
    }

    #[test]
    fn hostname_validation_rules() {
        assert!(validate_hostname("haliade").is_ok());
        assert!(validate_hostname("my-deell").is_ok());
        assert!(validate_hostname("a").is_ok());
        assert!(validate_hostname("").is_err());
        assert!(validate_hostname("-bad").is_err());
        assert!(validate_hostname("bad-").is_err());
        assert!(validate_hostname("bad name").is_err());
        assert!(validate_hostname("bad_name").is_err());
        assert!(validate_hostname(&"x".repeat(64)).is_err());
        assert!(validate_hostname(&"x".repeat(63)).is_ok());
    }

    #[test]
    fn login_credentials_are_the_simulated_defaults() {
        assert!(check_login("haliade", "root"));
        assert!(!check_login("haliade", "wrong"));
        assert!(!check_login("root", "root"));
        assert!(!check_login("", ""));
    }

    #[test]
    fn boot_lines_are_init_specific_and_name_the_host() {
        let openrc = InitSystem::Openrc.boot_lines("testbox");
        let systemd = InitSystem::Systemd.boot_lines("testbox");
        assert!(openrc.iter().any(|l| l.contains("runlevel")));
        assert!(systemd.iter().any(|l| l.contains("multi-user.target")));
        assert_ne!(openrc, systemd);
        for init in InitSystem::all() {
            let lines = init.boot_lines("testbox");
            assert!(
                lines.iter().any(|l| l.contains("testbox")),
                "{init:?} missing hostname"
            );
            assert!(
                lines.iter().any(|l| l.contains(init.name())),
                "{init:?} missing own name"
            );
        }
    }

    #[test]
    fn terminal_commands_and_zeta_paths() {
        let mut term = TerminalState::new();
        term.hostname = "testbox".to_string();
        term.files = sim_files("testbox", InitSystem::Systemd, "UTC", "limine");
        let (_, out) = term.exec("whoami");
        assert_eq!(out, vec!["haliade".to_string()]);
        let (_, out) = term.exec("hostname");
        assert_eq!(out, vec!["testbox".to_string()]);
        let (_, out) = term.exec("cat /etc/hostname");
        assert_eq!(out, vec!["testbox".to_string()]);
        let (_, out) = term.exec("cat /etc/limine.conf");
        assert!(
            out.iter().any(|l| l.contains("init=/sbin/systemd")),
            "{out:?}"
        );
        let (_, out) = term.exec("frobnicate");
        assert!(out[0].contains("command not found"));
        let (_, out) = term.exec("zeta -Frobnicate");
        assert!(out[0].contains("part of your delusion"), "{out:?}");
        let (_, out) = term.exec("zeta -List");
        assert!(out[0].contains("no constructs"), "{out:?}");
        let (_, out) = term.exec("zeta -Inspect fastfetch");
        assert!(out.iter().any(|l| l.contains("name:")), "{out:?}");
        let (_, out) = term.exec("zeta -Localize zzz-no-match");
        assert!(out[0].contains("no constructs match"), "{out:?}");
    }

    #[test]
    fn zeta_index_parsing_and_download_timing() {
        let sample = "return {\n  { name = \"zeta\", version = \"9.9\", summary = \"the manager\", file_hash = \"abc123\" },\n  garbage line\n}\n";
        let parsed = parse_zeta_index(sample);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].name, "zeta");
        assert_eq!(parsed[0].version, "9.9");
        assert!(parse_zeta_index("not lua at all").is_empty());
        assert!(download_seconds(62_732_145) > download_seconds(7_004));
        assert!(download_seconds(0) >= 1.2);
    }

    #[macroquad::test]
    async fn installation_transitions() {
        let mut audio = crate::audio::AudioManager::silent_for_tests();
        let settings = Settings::default();

        // auto messages advance after their delay
        let mut m = mission_with_messages(vec![msg("a", 0.5, true), msg("b", 0.5, true)]);
        m.update_message_timing(0.4, &mut audio, &settings);
        assert_eq!(m.message_index, 0);
        m.update_message_timing(0.2, &mut audio, &settings);
        assert_eq!(m.message_index, 1);

        // manual messages wait for input
        let mut m = mission_with_messages(vec![msg("press something", 0.1, false)]);
        m.update_message_timing(1.0, &mut audio, &settings);
        assert_eq!(m.message_index, 0, "manual message must not auto-advance");

        // BIOS confirm is gated on Secure Boot off + USB first
        let mut m = InstallationMission::new();
        m.current_step = InstallationStep::BiosEntry;
        m.messages = vec![msg("only", 0.1, true)];
        m.message_index = 1;
        assert!(!m.bios_ready());
        m.update_bios_entry(0.016, &mut audio, &settings);
        assert_eq!(m.current_step, InstallationStep::BiosEntry);
        m.bios_secure_boot = false;
        m.boot_order = vec!["USB", "NVMe", "Network"];
        assert!(m.bios_ready());

        // repair quality: permanent vs temporary paths per fault
        let mut r = InstallationMission::new();
        r.recovery_fault = 0;
        assert_eq!(r.fault_quality(), 0);
        r.fan_air_hold = 1.6;
        assert_eq!(r.fault_quality(), 1); // air alone is temporary
        r.fan_clips = 3;
        r.fan_puffs = 3;
        assert_eq!(r.fault_quality(), 2);
        r.recovery_fault = 3;
        r.generation_restored = true;
        assert_eq!(r.fault_quality(), 1); // restored generation is a workaround
        r.cell_swapped = true;
        r.clock_set = true;
        r.boot_first = true;
        assert_eq!(r.fault_quality(), 2);

        // regression: buttons used to sit at fixed offsets over the text block
        let mut m = InstallationMission::new();
        for fault in 0..4 {
            m.recovery_fault = fault;
            m.recovery_inspected = true;
            m.recovery_cause = None;
            let tb = m.text_bottom();
            for rect in m.cause_rects() {
                assert!(rect.y + 22.0 >= tb, "cause button over text, fault {fault}");
                assert!(rect.bottom() <= InstallationMission::test_rect().y - 30.0);
            }
            m.recovery_cause = Some(0);
            let rects: Vec<Rect> = match fault {
                1 => {
                    let (a, b, c) = m.fault1_rects();
                    vec![a, b, c]
                }
                2 => vec![m.fault2_rect()],
                3 => {
                    let (a, b, c) = m.fault3_rects();
                    vec![a, b, c]
                }
                _ => vec![],
            };
            for rect in rects {
                assert!(rect.y + 22.0 >= tb, "fix button over text, fault {fault}");
                assert!(rect.bottom() <= InstallationMission::test_rect().y - 30.0);
            }
        }

        // reordered ending: repair first, cable before power, then BootReady
        let mut m = InstallationMission::new();
        m.recovery_fault = 4;
        assert!(!m.can_power_on());
        m.panel_on = true;
        assert!(!m.can_power_on(), "cable first, heroics second");
        m.power_cable_plugged = true;
        assert!(m.can_power_on());

        m.config_options[0].value = "testbox".to_string();
        m.config_options[2].value = "systemd".to_string();
        m.config_options[3].value = "grub".to_string();
        m.current_step = InstallationStep::Desktop;
        m.ending = true;
        m.step_timer = 5.1;
        let mut save = crate::save::SaveData::default();
        m.update_desktop(0.1, &mut audio, &mut save);
        assert_eq!(m.current_step, InstallationStep::BootReady);
        assert_eq!(save.installations_completed, 1);
        assert_eq!(save.installed_hostname, "testbox");
        assert_eq!(save.installed_init, Some(InitSystem::Systemd));
        assert_eq!(save.installed_bootloader, "grub");
        assert!(m.is_grub_bootloader());
        assert_eq!(m.boot_entry_count(), 4);

        // throw result dismissal: one click closes the plate, the still-held
        // key must not instantly charge the next throw
        let mut t = crate::game::throwing::ThrowingGameplay::new();
        t.debug_set_result();
        assert_eq!(t.phase(), crate::game::throwing::ThrowPhase::Result);
        t.dismiss_result(&settings);
        assert_eq!(t.phase(), crate::game::throwing::ThrowPhase::Aiming);
        // nothing is held in the test environment, so no guard is needed
        assert!(!t.awaiting_release());
    }
}
