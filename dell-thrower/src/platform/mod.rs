use std::path::{Path, PathBuf};

// release builds abort on panic, so a crash is just the window vanishing.
// log it next to the save or bug reports have nothing to work with.
pub fn install_crash_log() {
    std::panic::set_hook(Box::new(|info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic".to_string()
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "?".to_string());
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let text = format_crash_log(secs, &payload, &location);
        eprintln!("{text}");
        let path = data_dir().join("crash.log");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            f.write_all(text.as_bytes()).ok();
        }
    }));
}

fn format_crash_log(secs: u64, payload: &str, location: &str) -> String {
    format!("--- crash at unix {secs} ---\n{payload}\n  at {location}\n")
}

// tmp file + rename. crash halfway through and the old save is still intact
pub fn write_atomic(path: &Path, data: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path)
}

// desktop keeps the dirs spots people already have saves in.
// android: app-private files dir, there is no HOME to anchor to.

pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(files) = android_files_dir() {
            return files;
        }
    }
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("dell-thrower-2")
}

pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(files) = android_files_dir() {
            return files;
        }
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("dell-thrower-2")
}

// where exported saves land: downloads on desktop, app external files on
// android. neither needs a storage permission nag.
pub fn shared_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(ext) = android_external_files_dir() {
            return ext;
        }
        if let Some(files) = android_files_dir() {
            return files;
        }
    }
    if let Some(downloads) = dirs::download_dir() {
        return downloads;
    }
    data_dir()
}

pub fn is_android() -> bool {
    cfg!(target_os = "android")
}

// miniquad stashes the Activity for us. game thread only, call it upfront.
#[cfg(target_os = "android")]
fn android_files_dir() -> Option<PathBuf> {
    android_dir_of("getFilesDir")
}

#[cfg(target_os = "android")]
fn android_external_files_dir() -> Option<PathBuf> {
    // app-specific external dir. android does not ask permission for this one
    unsafe {
        let env = miniquad::native::android::attach_jni_env();
        let activity = miniquad::native::android::ACTIVITY;
        if activity.is_null() {
            return None;
        }
        let file = miniquad::call_object_method!(
            env,
            activity,
            "getExternalFilesDir",
            "(Ljava/lang/String;)Ljava/io/File;",
            std::ptr::null_mut::<std::ffi::c_void>()
        );
        if file.is_null() {
            return None;
        }
        let path =
            miniquad::call_object_method!(env, file, "getAbsolutePath", "()Ljava/lang/String;");
        if path.is_null() {
            return None;
        }
        Some(PathBuf::from(miniquad::get_utf_str!(env, path)))
    }
}

#[cfg(target_os = "android")]
fn android_dir_of(method: &str) -> Option<PathBuf> {
    unsafe {
        let env = miniquad::native::android::attach_jni_env();
        let activity = miniquad::native::android::ACTIVITY;
        if activity.is_null() {
            return None;
        }
        let file = miniquad::call_object_method!(env, activity, method, "()Ljava/io/File;");
        if file.is_null() {
            return None;
        }
        let path =
            miniquad::call_object_method!(env, file, "getAbsolutePath", "()Ljava/lang/String;");
        if path.is_null() {
            return None;
        }
        Some(PathBuf::from(miniquad::get_utf_str!(env, path)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crash_log_format_carries_payload_and_location() {
        let text = format_crash_log(42, "boom", "src/game/mod.rs:1:2");
        assert!(text.contains("unix 42"));
        assert!(text.contains("boom"));
        assert!(text.contains("src/game/mod.rs:1:2"));
    }

    #[test]
    fn app_dirs_have_expected_leaf_names() {
        // these folder names are a promise to existing installs
        for dir in [data_dir(), config_dir(), shared_dir()] {
            assert!(!dir.as_os_str().is_empty());
        }
        if !is_android() {
            assert!(data_dir().ends_with("dell-thrower-2"));
            assert!(config_dir().ends_with("dell-thrower-2"));
        }
    }
}
