use yew::{function_component, html, Html};
use crate::features::profile::Profile;

#[function_component(ProfilePage)]
pub fn profile_page() -> Html {
  html! {
    <div class="ProfilePage">
      <Profile/>
    </div>
  }
}