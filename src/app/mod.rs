mod routes;
mod page;
mod not_found;
pub mod signup;
pub mod login;
pub mod profile;

pub(crate) use routes::*;
pub(crate) use page::*;

use yew::{function_component, html, Html};
use yew_router::prelude::{BrowserRouter, Switch};
use crate::components::toast::{ToastContainer, ToastProvider};
use crate::store::auth::AuthProvider;

#[function_component(App)]
pub fn app() -> Html {
  html! {
    <BrowserRouter>
      <ToastProvider>
      <AuthProvider>
        <div class="app">
          <ToastContainer/>
          <Switch<AppRoute> render={switch}/>
        </div>
      </AuthProvider>
      </ToastProvider>
    </BrowserRouter>
  }
}