use yew::{function_component, html, Html};
use crate::features::login::Login;

#[function_component(LoginPage)]
pub fn login_page() -> Html {
  html! {
    <div class="LoginPage">
      <Login/>
    </div>
  }
}