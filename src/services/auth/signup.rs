use gloo_net::http::Request;
use crate::models::{UserDto, UserSignUpDto};
use crate::utils::api::endpoint;

pub async fn sign_up(req: UserSignUpDto) -> Result<UserDto, String> {
  let res = Request::post(&endpoint("/auth/signup"))
    .json(&req)
    .unwrap()
    .send()
    .await
    .map_err(|e| e.to_string())?;

  res.json().await.map_err(|e| e.to_string())
}