use wasm_bindgen_futures::spawn_local;
use web_sys::MouseEvent;
use yew::{hook, html, use_effect_with, use_state, Callback, Children};
use yew_router::hooks::use_navigator;
use crate::app::AppRoute;
use crate::components::toast::use_toast_store;
use crate::models::UserDto;
use crate::services::user::profile::get_profile;
use crate::store::auth::{use_auth_store, AuthState};

#[hook]
pub fn use_profile() -> (UserDto, Callback<MouseEvent>) {
  let navigator = use_navigator().unwrap();
  let AuthState {
    logout,
    ..
  } = use_auth_store();
  let toast = use_toast_store();
  let user = use_state(|| UserDto {
    id: "".to_string(),
    name: "".to_string(),
    email: "".to_string(),
  });
  
  let handle_logout = {
    let navigator = navigator.clone();
    let logout = logout.clone();
    Callback::from(move |_| {
      logout.emit(());
      navigator.push(&AppRoute::Login);
    })
  };

  {
    let user = user.clone();
    let toast = toast.clone();
    use_effect_with((), move |_| {
      let user = user.clone();
      let toast = toast.clone();
      spawn_local(async move {
        let res = get_profile().await;
        match res {
          Ok(data) => {
            println!("{:#?}", data);
            user.set(data);
          },
          Err(e) => {
            println!("Error fetching profile: {}", e);
            toast.error.emit((
              Children::new(vec![html! {<p>{"Failed to fetch profile"}</p>}]),
              None
            ))
          }
        }
      });
      || ()
    })
  };

  ((*user).clone(), handle_logout)
}