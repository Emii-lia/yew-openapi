use std::collections::HashMap;
use gloo::console::log;
use wasm_bindgen_futures::spawn_local;
use web_sys::{EventTarget, MouseEvent};
use web_sys::wasm_bindgen::JsCast;
use yew::{hook, html, use_state, Callback, Children};
use yew::html::onchange::Event;
use yew_router::prelude::use_navigator;
use crate::app::AppRoute;
use crate::components::toast::use_toast_store;
use crate::models::UserSignUpDto;
use crate::services::auth::signup::sign_up;
use crate::utils::validator::{is_email, is_password, is_str_required};

#[hook]
pub fn use_signup() -> (UserSignUpDto, HashMap<String, String>, Callback<Event>, Callback<MouseEvent>) {
  let navigator = use_navigator().unwrap();
  let toast = use_toast_store();
  let form_data = use_state(|| UserSignUpDto {
    name: "".to_string(),
    email: "".to_string(),
    password: "".to_string(),
  });

  let error = use_state(|| HashMap::<String, String>::new());

  let validate_form = {
    let error = error.clone();
    move |name: String, value: String| {
      if name == "name" && !is_str_required(&name) {
        let mut new_error = (*error).clone();
        new_error.insert(name, "Name is required".to_string());
        error.set(new_error);
      } else if name == "email" && !is_email(&value) {
        let mut new_error = (*error).clone();
        new_error.insert(name, "Invalid Email".to_string());
        error.set(new_error);
      } else if name == "password" && !is_password(&value) {
        let mut new_error = (*error).clone();
        new_error.insert(name, "Password must be at least 8 characters.".to_string());
        error.set(new_error);
      } else {
        let mut new_error = (*error).clone();
        new_error.remove(&name);
        error.set(new_error);
      }
    }
  };

  let validate_data = {
    let form_data = form_data.clone();
    let error = error.clone();
    let validate_form = validate_form.clone();
    move || {
      validate_form("name".to_string(), form_data.name.clone());
      validate_form("email".to_string(), form_data.email.clone());
      validate_form("password".to_string(), form_data.password.clone());
      println!("{:#?}", (*error).clone());
      (*error).is_empty()
    }
  };

  let handle_input_change = {
    let form_data = form_data.clone();
    Callback::from(move |e: Event| {
      let target: Option<EventTarget> = e.target();
      let input = target.and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok());
      if let Some(input) = input {
        let value = input.value();
        let name = input.name();
        let new_form_data = UserSignUpDto {
          name: if name == "name" { value.clone() } else { form_data.name.clone() },
          email: if name == "email" { value.clone() } else { form_data.email.clone() },
          password: if name == "password" { value.clone() } else { form_data.password.clone() },
        };
        form_data.set(new_form_data.clone());
        validate_form(name, value);
      }
    })
  };

  let handle_submit = {
    let form_data = form_data.clone();
    let navigator = navigator.clone();
    let toast = toast.clone();
    Callback::from(move |e: MouseEvent| {
      e.prevent_default();
      if !validate_data() {
        log!("Form is invalid");
        return;
      }
      let form_data = form_data.clone();
      let navigator = navigator.clone();
      let toast = toast.clone();
      spawn_local(async move {
        println!("{:#?}", form_data);
        let res = sign_up((*form_data).clone()).await;
        match res {
          Ok(data) => {
            println!("{:#?}", data);
            toast.success.emit((
              Children::new(vec![html! { <p>{ "Successfully signed up!" }</p>}]),
              None
            ));
            navigator.push(&AppRoute::Login)
          },
          Err(e) => {
            log!("Error: {}", e);
            toast.error.emit((
              Children::new(vec![html! { <p>{ "Error while signing up" }</p>}]),
              None
            ));
          },
        }
      });
    })
  };

  ((*form_data).clone(), (*error).clone(), handle_input_change, handle_submit)
}