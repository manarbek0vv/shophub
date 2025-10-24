use actix_web::{post, web, HttpResponse};
use serde::Deserialize;
use crate::auth::services;
use crate::state::AppState;
use crate::error::ApiError;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub password: String
}

#[post("/register")]
pub async fn register(
    body: web::Json<RegisterRequest>,
    data: web::Data<AppState>
) -> Result<HttpResponse, ApiError> {
    services::register_user(&data.db, body.into_inner()).await?;
    Ok(HttpResponse::Created().finish())
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String
}

#[post("/login")]
async fn login(
    body: web::Json<LoginRequest>,
    data: web::Data<AppState>
) -> Result<HttpResponse, ApiError> {
    services::login_user(&data.db, body.into_inner()).await?;
    Ok(HttpResponse::Ok().finish())
}