use yew::Renderer;
use crate::app::App;

mod app;
pub mod components;
pub mod types;
pub mod config;
pub mod models;
pub mod services;
pub mod utils;
pub mod store;
pub mod features;

fn main() {
  wasm_logger::init(wasm_logger::Config::default());
  Renderer::<App>::new().render();
}
