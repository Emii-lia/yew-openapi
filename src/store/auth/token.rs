use gloo::storage::{LocalStorage, Storage};

const TOKEN_KEY: &str = "auth_token";

pub fn get_token() -> Option<String> {
  LocalStorage::get(TOKEN_KEY).ok()
}

pub fn set_token(token: String) {
  LocalStorage::set(TOKEN_KEY, token).ok();
}

pub fn clear_token() {
  LocalStorage::delete(TOKEN_KEY);
}