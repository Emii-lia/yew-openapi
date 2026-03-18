use wasm_bindgen_futures::spawn_local;
use web_sys::{EventTarget, MouseEvent};
use web_sys::wasm_bindgen::JsCast;
use yew::{hook, html, use_state, Callback, Children};
use yew::html::onchange::Event;
use yew_router::prelude::use_navigator;
use crate::app::AppRoute;
use crate::components::toast::use_toast_store;
use crate::models::UserLoginDto;
use crate::services::auth::login::login;
use crate::store::auth::{use_auth_store, AuthState};

#[hook]
pub fn use_login() -> (UserLoginDto, Callback<Event>, Callback<MouseEvent>) {
  let navigator = use_navigator().unwrap();
  let toast = use_toast_store();
  let AuthState {
    token,
    user,
    ..
  } = use_auth_store();
  let form_data = use_state(|| UserLoginDto {
    email: "".to_string(),
    password: "".to_string()
  });

  let handle_input_change = {
    let form_data = form_data.clone();
    Callback::from(move |e: Event| {
      let target: Option<EventTarget> = e.target();
      let input = target.and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok());

      if let Some(input) = input {
        let name = input.name();
        let value = input.value();

        form_data.set(UserLoginDto {
          email: if name == "email" { value.clone() } else { form_data.email.clone() },
          password: if name == "password" { value.clone() } else { form_data.password.clone() }
        });
      }
    })
  };

  let handle_submit = {
    let form_data = form_data.clone();
    let navigator = navigator.clone();
    let toast = toast.clone();
    let user = user.clone();
    let token = token.clone();

    Callback::from(move |e: MouseEvent| {
      e.prevent_default();
      let form_data = form_data.clone();
      let navigator = navigator.clone();
      let toast = toast.clone();
      let user = user.clone();
      let token = token.clone();

      spawn_local(async move {
        let res = login((*form_data).clone()).await;
        match res {
          Ok(data) => {
            println!("{:#?}", data);
            if token.get().is_some() {
              token.clear();
            }
            token.set(data.token);
            if user.get().is_some() {
              user.clear()
            }
            user.set(*data.user);
            toast.success.emit((
              Children::new(vec![html! { <p>{ "Successfully logged in!" }</p>}]),
              None
            ));
            navigator.push(&AppRoute::Profile);
          },
          Err(e) => {
            println!("Error: {}", e);
            toast.error.emit((
              Children::new(vec![html! { <p>{ "Error while logging in" }</p>}]),
              None
            ));
          }
        }
      });
    })
  };

  ((*form_data).clone(), handle_input_change, handle_submit)
}
