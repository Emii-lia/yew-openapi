use yew::{hook, use_effect_with, use_state, Callback};
use crate::models::UserDto;
use crate::store::auth::{AuthState, StorageHandler};
use crate::store::auth::token::{clear_token, get_token, set_token};
use crate::store::auth::user::{clear_user, get_user, set_user};

#[hook]
pub fn use_auth() -> AuthState {
  let is_authenticated = use_state(|| get_token().is_some() && get_user().is_some());
  
  let token: StorageHandler<String> = StorageHandler {
    get: get_token,
    set: set_token,
    clear: clear_token
  };
  
  let user: StorageHandler<UserDto> = StorageHandler {
    get: get_user,
    set: set_user,
    clear: clear_user
  };
  
  let logout = Callback::from(move |_| {
    clear_token();
    clear_user();
  });

  {
    let is_authenticated = is_authenticated.clone();
    use_effect_with(is_authenticated, move |is_authenticated| {
      let is_authenticated = is_authenticated.clone();
      let auth_state = get_token().is_some() && get_user().is_some();
      if *is_authenticated != auth_state {
        is_authenticated.set(auth_state);
      }
      ||()
    });
  }
  
  AuthState {
    token,
    user,
    is_authenticated: (*is_authenticated).clone(),
    logout
  }
  
}