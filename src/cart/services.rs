use sqlx::{Pool, Postgres};

use crate::cart::repository::{ self, Cart, ProductFromCart };
use crate::error::ApiError;

pub async fn get_cart(
    db: &Pool<Postgres>,
    user_id: i32
) -> Result<Vec<ProductFromCart>, ApiError> {
    let carts = repository::get_cart_by_user_id(db, user_id)
    .await
    .map_err(ApiError::from)?;

    Ok(carts)
}

pub async fn add_item_to_cart(
    db: &Pool<Postgres>,
    product_id: i32,
    user_id: i32,
) -> Result<Cart, ApiError> {
    repository::add_item_to_cart(&db, user_id, product_id)
    .await.map_err(ApiError::from)
}

pub async fn decrement_quantity(
    db: &Pool<Postgres>,
    product_id: i32,
    user_id: i32,
) -> Result<Cart, ApiError> {
    let updated = repository::decrement_quantity(db, user_id, product_id)
    .await.map_err(ApiError::from)?;

    updated.ok_or_else(|| ApiError::conflict("Cart item not found or quantity is zero"))
}


pub async fn delete_product_from_cart(
    db: &Pool<Postgres>,
    product_id: i32,
    user_id: i32,
) -> Result<Cart, ApiError> {
    repository::delete_product_from_cart(db, user_id, product_id)
    .await?
    .ok_or_else(|| ApiError::conflict("Error on deleting product in cart"))
}