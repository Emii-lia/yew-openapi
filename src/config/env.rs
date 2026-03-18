use std::error::Error;
use std::fmt::{Display, Formatter};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct EnvVars;

#[derive(Debug)]
pub enum EnvVarsError {
  MissingEnvVar(String),
}

impl Display for EnvVarsError {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
      EnvVarsError::MissingEnvVar(var) => write!(f, "Missing environment variable: {}", var),
    }
  }
}

impl Error for EnvVarsError {}

impl EnvVars {
  pub fn api_url() -> &'static str {
    env!("API_URL")
  }
  pub fn openapi_json() -> &'static str {
    env!("OPENAPI_JSON")
  }
}