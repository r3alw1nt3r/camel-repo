use crate::save::{SaveData, SaveExport};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// sync is manual and paranoid on purpose. local save always works offline,
// nothing here runs on the render thread, nothing overwrites without asking.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    NotConnected,
    Connecting,
    Connected,
    Syncing,
    Offline,
    SyncFailed,
    ConflictDetected,
}

impl SyncStatus {
    pub fn label(self) -> &'static str {
        match self {
            SyncStatus::NotConnected => "Not connected",
            SyncStatus::Connecting => "Connecting",
            SyncStatus::Connected => "Connected",
            SyncStatus::Syncing => "Syncing",
            SyncStatus::Offline => "Offline",
            SyncStatus::SyncFailed => "Sync failed",
            SyncStatus::ConflictDetected => "Conflict detected",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncIdentity {
    pub device_id: String,
    pub device_name: String,
    pub account_id: Option<String>,
    pub account_label: Option<String>,
    pub server_url: String,
    pub last_sync_unix: Option<u64>,
    pub last_remote_revision: Option<u64>,
}

impl SyncIdentity {
    pub fn new(device_id: String, device_name: String, server_url: String) -> Self {
        Self {
            device_id,
            device_name,
            account_id: None,
            account_label: None,
            server_url,
            last_sync_unix: None,
            last_remote_revision: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthSession {
    pub access_token: String,
    pub account_id: String,
    pub account_label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinkStartResponse {
    pub device_code: String,
    pub user_code: String,
    pub verify_url: String,
    pub expires_in_secs: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinkPollResponse {
    pub status: String, // pending | approved | expired
    pub session: Option<AuthSession>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RemoteSave {
    pub revision: u64,
    pub updated_at_unix: u64,
    pub device_id: String,
    pub payload: SaveExport,
}

#[derive(Clone, Debug)]
pub struct SyncConflict {
    pub local: SaveData,
    pub remote: SaveData,
    pub remote_revision: u64,
}

#[derive(Clone, Debug)]
pub enum SyncOutcome {
    Uploaded { revision: u64 },
    Downloaded { save: SaveData, revision: u64 },
    Conflict(SyncConflict),
    Noop,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn token_path() -> PathBuf {
    crate::platform::data_dir().join("sync-session.json")
}

fn identity_path() -> PathBuf {
    crate::platform::data_dir().join("sync-identity.json")
}

pub fn load_identity(default: SyncIdentity) -> SyncIdentity {
    std::fs::read_to_string(identity_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(default)
}

pub fn save_identity(id: &SyncIdentity) {
    if let Some(parent) = identity_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(id) {
        let _ = std::fs::write(identity_path(), text);
    }
}

pub fn load_session() -> Option<AuthSession> {
    std::fs::read_to_string(token_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
}

pub fn save_session(session: &AuthSession) {
    if let Some(parent) = token_path().parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(session) {
        let _ = std::fs::write(token_path(), text);
    }
}

pub fn clear_session() {
    let _ = std::fs::remove_file(token_path());
}

pub fn has_session() -> bool {
    load_session().is_some()
}

// api contract (versioned, backend-replaceable):
// POST /v1/device/link/start -> {device_code,user_code,verify_url,expires_in_secs}
// POST /v1/device/link/poll  {device_code} -> {status,session?}
// GET  /v1/save              Authorization: Bearer <token> -> RemoteSave | 404
// PUT  /v1/save              Authorization: Bearer <token> body RemoteSave -> {ok,revision}
// no secrets in the client; token is issued by the backend after account auth.

pub fn start_device_link(
    server: &str,
    device_id: &str,
    device_name: &str,
) -> Result<LinkStartResponse, String> {
    let url = format!("{}/v1/device/link/start", server.trim_end_matches('/'));
    let body = serde_json::json!({"device_id": device_id, "device_name": device_name});
    let resp = crate::net::http_request("POST", &url, None, Some(&body), 15)?;
    if resp.status != 200 {
        return Err(format!("link start failed (http {})", resp.status));
    }
    serde_json::from_str(&resp.body).map_err(|e| format!("link start response: {e}"))
}

pub fn poll_device_link(server: &str, device_code: &str) -> Result<LinkPollResponse, String> {
    let url = format!("{}/v1/device/link/poll", server.trim_end_matches('/'));
    let body = serde_json::json!({"device_code": device_code});
    let resp = crate::net::http_request("POST", &url, None, Some(&body), 15)?;
    if resp.status != 200 {
        return Err(format!("link poll failed (http {})", resp.status));
    }
    serde_json::from_str(&resp.body).map_err(|e| format!("link poll response: {e}"))
}

pub fn fetch_remote(server: &str, token: &str) -> Result<Option<RemoteSave>, String> {
    let url = format!("{}/v1/save", server.trim_end_matches('/'));
    let resp = crate::net::http_request("GET", &url, Some(token), None, 20)?;
    match resp.status {
        200 => serde_json::from_str(&resp.body)
            .map(Some)
            .map_err(|e| format!("remote save parse: {e}")),
        404 => Ok(None),
        401 | 403 => Err("not authorized (connect the account again)".to_string()),
        s => Err(format!("fetch failed (http {s})")),
    }
}

pub fn upload_save(
    server: &str,
    token: &str,
    save: &SaveData,
    device_id: &str,
) -> Result<u64, String> {
    let url = format!("{}/v1/save", server.trim_end_matches('/'));
    let remote = RemoteSave {
        revision: save.revision,
        updated_at_unix: now_unix(),
        device_id: device_id.to_string(),
        payload: SaveExport::new(save),
    };
    let body = serde_json::to_value(&remote).map_err(|e| e.to_string())?;
    let resp = crate::net::http_request("PUT", &url, Some(token), Some(&body), 20)?;
    match resp.status {
        200 | 201 => Ok(save.revision),
        409 => Err("conflict".to_string()),
        401 | 403 => Err("not authorized (connect the account again)".to_string()),
        s => Err(format!("upload failed (http {s})")),
    }
}

// both sides moved since we last agreed? conflict. keep both copies,
// let the player pick.
pub fn decide(
    local: &SaveData,
    remote: Option<&RemoteSave>,
    last_seen_remote: Option<u64>,
) -> SyncOutcome {
    let Some(remote) = remote else {
        return SyncOutcome::Uploaded {
            revision: local.revision,
        };
    };
    let remote_changed = last_seen_remote
        .map(|s| remote.revision != s)
        .unwrap_or(true);
    let local_changed = last_seen_remote
        .map(|s| local.revision != s)
        .unwrap_or(local.revision > 0);

    if remote_changed && local_changed && remote.payload.save.revision != local.revision {
        return SyncOutcome::Conflict(SyncConflict {
            local: local.clone(),
            remote: remote.payload.save.clone(),
            remote_revision: remote.revision,
        });
    }
    if remote.payload.save.revision > local.revision {
        return SyncOutcome::Downloaded {
            save: remote.payload.save.clone(),
            revision: remote.revision,
        };
    }
    if local.revision > remote.payload.save.revision {
        return SyncOutcome::Uploaded {
            revision: local.revision,
        };
    }
    SyncOutcome::Noop
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save_with_rev(rev: u64) -> SaveData {
        let mut s = SaveData::default();
        s.revision = rev;
        s
    }

    fn remote(rev: u64) -> RemoteSave {
        RemoteSave {
            revision: rev,
            updated_at_unix: 1,
            device_id: "dev".to_string(),
            payload: SaveExport::new(&save_with_rev(rev)),
        }
    }

    #[test]
    fn decide_uploads_when_no_remote() {
        let local = save_with_rev(2);
        assert!(matches!(
            decide(&local, None, None),
            SyncOutcome::Uploaded { revision: 2 }
        ));
    }

    #[test]
    fn decide_downloads_newer_remote() {
        let local = save_with_rev(2);
        let r = remote(5);
        match decide(&local, Some(&r), Some(2)) {
            SyncOutcome::Downloaded { revision, .. } => assert_eq!(revision, 5),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn decide_conflict_when_both_changed() {
        let local = save_with_rev(4);
        let r = remote(5);
        assert!(matches!(
            decide(&local, Some(&r), Some(2)),
            SyncOutcome::Conflict(_)
        ));
    }

    #[test]
    fn decide_noop_when_equal() {
        let local = save_with_rev(3);
        let r = remote(3);
        assert!(matches!(
            decide(&local, Some(&r), Some(3)),
            SyncOutcome::Noop
        ));
    }
}
