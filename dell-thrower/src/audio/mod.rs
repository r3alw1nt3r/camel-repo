use crate::settings::AudioSettings;
use macroquad::audio::{self, PlaySoundParams, Sound};
use macroquad::prelude::*;
use std::collections::HashMap;

pub struct AudioManager {
    sounds: HashMap<String, Sound>,
    music: HashMap<String, Sound>,
    current_music: Option<String>,
    suspended_music: Option<String>,
    looping_sound: Option<String>,
    looping_volume: f32,
    suspended_loop: Option<(String, f32)>,
    settings: AudioSettings,
    enabled: bool,
    last_played: std::sync::Mutex<HashMap<String, std::time::Instant>>,
}

impl AudioManager {
    pub async fn new(settings: &AudioSettings) -> Self {
        let mut sounds = HashMap::new();
        let mut music = HashMap::new();

        Self::load_sounds(&mut sounds).await;
        Self::load_music(&mut music).await;

        Self {
            sounds,
            music,
            current_music: None,
            suspended_music: None,
            looping_sound: None,
            looping_volume: 0.0,
            suspended_loop: None,
            settings: settings.clone(),
            enabled: !settings.mute,
            last_played: std::sync::Mutex::new(HashMap::new()),
        }
    }

    async fn load_sounds(sounds: &mut HashMap<String, Sound>) {
        let sound_files: Vec<(&str, Vec<u8>)> = vec![
            // 1.wav is the natural release whoosh; 2.wav is the same take cranked ~8x into clipping
            (
                "throw",
                include_bytes!("../../assets/audio/sfx/1.wav").to_vec(),
            ),
            (
                "throw_heavy",
                include_bytes!("../../assets/audio/sfx/2.wav").to_vec(),
            ),
            (
                "impact",
                include_bytes!("../../assets/audio/sfx/impact.wav").to_vec(),
            ),
            (
                "impact_heavy",
                include_bytes!("../../assets/audio/sfx/impact_heavy.wav").to_vec(),
            ),
            (
                "bounce",
                include_bytes!("../../assets/audio/sfx/bounce.wav").to_vec(),
            ),
            (
                "destroy",
                include_bytes!("../../assets/audio/sfx/destroy.wav").to_vec(),
            ),
            (
                "upgrade",
                include_bytes!("../../assets/audio/sfx/upgrade.wav").to_vec(),
            ),
            (
                "coin",
                include_bytes!("../../assets/audio/sfx/coin.wav").to_vec(),
            ),
            (
                "menu_select",
                include_bytes!("../../assets/audio/sfx/menu_select.wav").to_vec(),
            ),
            (
                "menu_navigate",
                include_bytes!("../../assets/audio/sfx/menu_navigate.wav").to_vec(),
            ),
            (
                "fan_spin",
                include_bytes!("../../assets/audio/sfx/fan_spin.wav").to_vec(),
            ),
            (
                "error_beep",
                include_bytes!("../../assets/audio/sfx/error_beep.wav").to_vec(),
            ),
            (
                "success_chime",
                include_bytes!("../../assets/audio/sfx/success_chime.wav").to_vec(),
            ),
            (
                "defense_wave",
                include_bytes!("../../assets/audio/sfx/defense_wave.ogg").to_vec(),
            ),
            (
                "achievement_unlock",
                include_bytes!("../../assets/audio/sfx/achievement_unlock.wav").to_vec(),
            ),
        ];

        for (name, data) in sound_files {
            match audio::load_sound_from_bytes(&data).await {
                Ok(sound) => {
                    sounds.insert(name.to_string(), sound);
                }
                Err(e) => {
                    // silent audio is worse than no audio: say which file failed
                    eprintln!("[audio] {name} failed to load: {e}");
                }
            }
        }
    }

    async fn load_music(music: &mut HashMap<String, Sound>) {
        let music_files: Vec<(&str, Vec<u8>)> = vec![
            (
                "menu",
                include_bytes!("../../assets/audio/music/menu_greta.ogg").to_vec(),
            ),
            (
                "gameplay",
                include_bytes!("../../assets/audio/music/gameplay.wav").to_vec(),
            ),
            (
                "installation",
                include_bytes!("../../assets/audio/music/installation.wav").to_vec(),
            ),
            (
                "garage",
                include_bytes!("../../assets/audio/music/garage.wav").to_vec(),
            ),
            (
                "victory",
                include_bytes!("../../assets/audio/music/victory.wav").to_vec(),
            ),
        ];

        for (name, data) in music_files {
            match audio::load_sound_from_bytes(&data).await {
                Ok(track) => {
                    music.insert(name.to_string(), track);
                }
                Err(e) => {
                    eprintln!("[audio] music {name} failed to load: {e}");
                }
            }
        }
    }

    fn claim_cooldown(&self, name: &str) -> bool {
        self.claim_window(name, 50)
    }

    // like claim_cooldown, but with a caller-chosen minimum gap. long
    // one-shots (wave stings) use this so a retrigger waits its turn.
    fn claim_window(&self, name: &str, window_ms: u128) -> bool {
        if let Ok(mut map) = self.last_played.lock() {
            let now = std::time::Instant::now();
            if let Some(last) = map.get(name) {
                if now.duration_since(*last).as_millis() < window_ms {
                    return false;
                }
            }
            map.insert(name.to_string(), now);
        }
        true
    }

    pub fn play_looped(&mut self, name: &str, volume: f32) {
        if !self.enabled || self.looping_sound.as_deref() == Some(name) {
            return;
        }
        self.stop_looped_inner();
        if let Some(sound) = self.sounds.get(name) {
            audio::play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: volume * self.settings.sfx_volume * self.settings.master_volume,
                },
            );
            self.looping_sound = Some(name.to_string());
            self.looping_volume = volume;
        }
    }

    fn stop_looped_inner(&mut self) {
        if let Some(name) = self.looping_sound.take() {
            if let Some(sound) = self.sounds.get(&name) {
                audio::stop_sound(sound);
            }
        }
        self.suspended_loop = None;
    }

    pub fn stop_looped(&mut self) {
        self.stop_looped_inner();
    }

    pub fn stop_sound(&self, name: &str) {
        if let Some(sound) = self.sounds.get(name) {
            audio::stop_sound(sound);
        }
        if let Ok(mut map) = self.last_played.lock() {
            map.remove(name);
        }
    }

    pub fn play_sound_min_interval(&self, name: &str, volume: f32, min_secs: f32) {
        if !self.enabled || !self.claim_window(name, (min_secs * 1000.0) as u128) {
            return;
        }
        if let Some(sound) = self.sounds.get(name) {
            audio::play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: volume * self.settings.sfx_volume * self.settings.master_volume,
                },
            );
        }
    }

    pub fn play_sound(&self, name: &str) {
        if !self.enabled || !self.claim_cooldown(name) {
            return;
        }
        if let Some(sound) = self.sounds.get(name) {
            audio::play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: self.settings.sfx_volume * self.settings.master_volume,
                },
            );
        }
    }

    pub fn play_sound_with_volume(&self, name: &str, volume: f32) {
        if !self.enabled || !self.claim_cooldown(name) {
            return;
        }
        if let Some(sound) = self.sounds.get(name) {
            audio::play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: volume * self.settings.sfx_volume * self.settings.master_volume,
                },
            );
        }
    }

    pub fn play_music(&mut self, name: &str) {
        if !self.enabled {
            self.suspended_music = Some(name.to_string());
            return;
        }
        self.suspended_music = None;
        if self.current_music.as_deref() == Some(name) {
            return;
        }

        if let Some(current) = self.current_music.take() {
            if let Some(music) = self.music.get(&current) {
                audio::stop_sound(music);
            }
        }

        if let Some(music) = self.music.get(name) {
            audio::play_sound(
                music,
                PlaySoundParams {
                    looped: true,
                    volume: self.settings.music_volume * self.settings.master_volume,
                },
            );
            self.current_music = Some(name.to_string());
        }
    }

    pub fn stop_music(&mut self) {
        if let Some(current) = self.current_music.take() {
            if let Some(music) = self.music.get(&current) {
                audio::stop_sound(music);
            }
        }
    }

    pub fn set_master_volume(&mut self, volume: f32) {
        self.settings.master_volume = volume.clamp(0.0, 1.0);
        self.update_music_volume();
    }

    pub fn set_music_volume(&mut self, volume: f32) {
        self.settings.music_volume = volume.clamp(0.0, 1.0);
        self.update_music_volume();
    }

    pub fn set_sfx_volume(&mut self, volume: f32) {
        self.settings.sfx_volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_mute(&mut self, mute: bool) {
        self.enabled = !mute;
        self.settings.mute = mute;
        if mute {
            if let Some(name) = self.looping_sound.take() {
                if let Some(sound) = self.sounds.get(&name) {
                    audio::stop_sound(sound);
                }
                self.suspended_loop = Some((name, self.looping_volume));
            }
            if let Some(current) = self.current_music.take() {
                if let Some(music) = self.music.get(&current) {
                    audio::stop_sound(music);
                }
                self.suspended_music = Some(current);
            }
        } else {
            if let Some((name, volume)) = self.suspended_loop.take() {
                self.play_looped(&name, volume);
            }
            if let Some(suspended) = self.suspended_music.take() {
                self.play_music(&suspended);
            }
        }
    }

    fn update_music_volume(&self) {
        if let Some(current) = &self.current_music {
            if let Some(music) = self.music.get(current) {
                audio::set_sound_volume(
                    music,
                    self.settings.music_volume * self.settings.master_volume,
                );
            }
        }
    }

    pub fn get_settings(&self) -> &AudioSettings {
        &self.settings
    }
}

#[cfg(test)]
impl AudioManager {
    pub(crate) fn silent_for_tests() -> Self {
        Self {
            sounds: HashMap::new(),
            music: HashMap::new(),
            current_music: None,
            suspended_music: None,
            looping_sound: None,
            looping_volume: 0.0,
            suspended_loop: None,
            settings: AudioSettings {
                master_volume: 1.0,
                music_volume: 1.0,
                sfx_volume: 1.0,
                mute: true,
            },
            enabled: false,
            last_played: std::sync::Mutex::new(HashMap::new()),
        }
    }
}
