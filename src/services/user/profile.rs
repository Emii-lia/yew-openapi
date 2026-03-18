use gloo_net::http::Request;
use crate::models::UserDto;
use crate::utils::api::{endpoint, with_auth};

pub async fn get_profile() -> Result<UserDto, String> {
  let res = with_auth(Request::get(&endpoint("/users/me")))
    .send()
    .await
    .unwrap()
    .json()
    .await
    .unwrap();

  Ok(res)
}