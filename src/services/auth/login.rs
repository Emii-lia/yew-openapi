use gloo_net::http::Request;
use crate::models::{LoginResponseDto, UserLoginDto};
use crate::utils::api::endpoint;

pub async fn login(req: UserLoginDto) -> Result<LoginResponseDto, String> {
  let res = Request::post(&endpoint("/auth/login"))
    .json(&req)
    .unwrap()
    .send()
    .await
    .map_err(|e| e.to_string())?;
  
  res.json().await.map_err(|e| e.to_string()) 
}