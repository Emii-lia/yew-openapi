use gloo_net::http::{RequestBuilder};
use crate::config::env::EnvVars;
use crate::store::auth::token::get_token;

pub fn endpoint(path: &str) -> String {
  format!("{}/api{}", EnvVars::api_url(), path)
}

pub fn with_auth(req: RequestBuilder) -> RequestBuilder {
  if let Some(token) = get_token() {
    req.header("Authorization", &format!("Bearer {}", token))
  } else {
    req
  }
}