use yew::{function_component, hook, html, use_context, Callback, ContextProvider, Html};
use yew::html::ChildrenProps;
use crate::models::UserDto;
use crate::store::auth::hooks::use_auth;

pub mod token;
pub mod user;
pub mod hooks;

#[derive(Clone)]
pub struct StorageHandler<T>
where T: Clone + 'static {
  pub get: fn() -> Option<T>,
  pub set: fn(T),
  pub clear: fn(),
}

impl PartialEq for StorageHandler<()> {
  fn eq(&self, other: &Self) -> bool {
    (self.get)() == (other.get)()
  }
}
impl<T> StorageHandler<T>
where T: Clone + PartialEq + 'static
{
  pub fn get(&self) -> Option<T> {
    (self.get)()
  }
  pub fn set(&self, value: T) {
    (self.set)(value)
  }
  pub fn clear(&self) {
    (self.clear)()
  }
}

#[derive(Clone)]
pub struct AuthState {
  pub token: StorageHandler<String>,
  pub user: StorageHandler<UserDto>,
  pub is_authenticated: bool,
  pub logout: Callback<()>,
}

impl PartialEq for AuthState {
  fn eq(&self, other: &Self) -> bool {
    self.is_authenticated == other.is_authenticated
    && self.token.get() == other.token.get()
    && self.user.get() == other.user.get()
  }
}

#[function_component(AuthProvider)]
pub fn auth_provider(props: &ChildrenProps) -> Html {
  let ctx = use_auth();
  html! {
    <ContextProvider<AuthState> context={ctx} >
      { props.children.clone()}
    </ContextProvider<AuthState>>
  }
}

#[hook]
pub fn use_auth_store() -> AuthState {
  use_context::<AuthState>()
    .expect("AuthState not found. Make sure you are using AuthProvider.")
}