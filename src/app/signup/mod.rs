use yew::{function_component, html, Html};
use crate::features::signup::Signup;

#[function_component(SignupPage)]
pub fn signup_page() -> Html {
  html! {
    <div class="SignupPage">
      <Signup/>
    </div>
  }
}