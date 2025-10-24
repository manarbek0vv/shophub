// src/auth/services.rs
use sqlx::{Pool, Postgres};
use crate::auth::repository::{self, NewUser, User};
use crate::auth::handlers::{RegisterRequest, LoginRequest};
use crate::error::ApiError;

pub async fn register_user(db: &Pool<Postgres>, req: RegisterRequest) -> Result<(), ApiError> {
    if repository::find_user_by_email(db, &req.email).await.unwrap().is_some() {
        return Err(ApiError::conflict("user already exists"));
    }
    let new_user = NewUser {
        first_name: req.first_name,
        last_name: req.last_name,
        email: req.email,
        password: req.password,
    };
    repository::insert_user(db, new_user).await?;
    Ok(())
}

pub async fn login_user(db: &Pool<Postgres>, req: LoginRequest) -> Result<User, ApiError> {
    let user = repository::find_user_by_email(db, &req.email)
        .await.unwrap()
        .ok_or_else(|| ApiError::unauthorized("invalid credentials"))?;
    Ok(user)
}
