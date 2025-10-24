use sqlx::{Pool, Postgres};

use crate::favorite::repository::{self, FavoriteProduct};
use crate::error::ApiError;

pub async fn get_favorite_by_user_id(
    user_id: i32,
    db: &Pool<Postgres>
) -> Result<Vec<FavoriteProduct>, ApiError> {
    repository::get_favorite_by_user_id(db, user_id)
    .await.map_err(ApiError::from)
}

pub async fn add_product_to_favorite(
    user_id: i32,
    product_id: i32,
    db: &Pool<Postgres>,
) -> Result<(), ApiError> {
    repository::add_product_to_favorite(db, product_id, user_id)
    .await.map_err(ApiError::from)
}

pub async fn delete_product_from_favorite(
    user_id: i32,
    product_id: i32,
    db: &Pool<Postgres>,
) -> Result<(), ApiError> {
    repository::delete_product_from_favorite(db, product_id, user_id)
    .await.map_err(ApiError::from)
}