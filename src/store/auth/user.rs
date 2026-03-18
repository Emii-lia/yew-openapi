use gloo::storage::{LocalStorage, Storage};
use crate::models::UserDto;

const USER_KEY: &str = "user";

pub fn get_user() -> Option<UserDto> {
  let user_str: String = LocalStorage::get(USER_KEY).ok()?;

  serde_json::from_str(&user_str).ok()
}

pub fn set_user(user: UserDto) {
  LocalStorage::set(USER_KEY, serde_json::to_string(&user).unwrap()).ok();
}

pub fn clear_user() {
  LocalStorage::delete(USER_KEY);
}