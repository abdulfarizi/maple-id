use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    pub email: String,
}

const KEY: &str = "mid.session";
const MODE: &str = "mid.mode";
const API: &str = "mid.api";

pub fn load_session() -> Option<Session> {
    storage_get(KEY).and_then(|s| serde_json::from_str(&s).ok())
}

pub fn save_session(session: Option<&Session>) {
    match session {
        Some(s) => storage_set(KEY, &serde_json::to_string(s).unwrap_or_default()),
        None => storage_remove(KEY),
    }
}

pub fn load_mode() -> String {
    storage_get(MODE).unwrap_or_else(|| "dark".into())
}

pub fn save_mode(mode: &str) {
    storage_set(MODE, mode);
}

pub fn load_api_base() -> String {
    if let Some(saved) = storage_get(API) {
        if !saved.is_empty() {
            return saved;
        }
    }
    api_default()
}

pub fn save_api_base(base: &str) {
    storage_set(API, base.trim_end_matches('/'));
}

fn api_default() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.location().origin().ok())
            .unwrap_or_else(|| mid_core::SITE_ORIGIN.to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("MID_API_BASE").unwrap_or_else(|_| mid_core::SITE_ORIGIN.to_string())
    }
}

fn storage_get(key: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(key).ok().flatten())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::read_to_string(native_path(key)).ok()
    }
}

fn storage_set(key: &str, value: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = store.set_item(key, value);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = native_path(key);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, value);
    }
}

fn storage_remove(key: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = store.remove_item(key);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = std::fs::remove_file(native_path(key));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_path(key: &str) -> std::path::PathBuf {
    std::env::temp_dir().join("m-id").join(key)
}
