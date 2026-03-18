use yew::{html, Html};
use yew_router::Routable;
use crate::app::{Home};
use crate::app::login::LoginPage;
use crate::app::not_found::NotFound;
use crate::app::profile::ProfilePage;
use crate::app::signup::SignupPage;

#[derive(Clone, Routable, PartialEq)]
pub enum AppRoute {
  #[at("/")]
  Home,
  #[at("/login")]
  Login,
  #[at("/signup")]
  Signup,
  #[at("/profile")]
  Profile,
  #[not_found]
  #[at("/404")]
  NotFound,
}

pub fn switch(route: AppRoute) -> Html {
  match route {
    AppRoute::Home => html! {<Home/>},
    AppRoute::Signup => html! {<SignupPage/>},
    AppRoute::Login => html! {<LoginPage/>},
    AppRoute::Profile => html! {<ProfilePage/>},
    AppRoute::NotFound => html! {<NotFound/>},
  }
}