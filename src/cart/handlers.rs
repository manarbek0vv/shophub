use actix_web::{delete, get, patch, post, web::{Data, Json, Path}, HttpResponse};
use serde::Deserialize;
use crate::cart::services;
use crate::{error::ApiError, AppState};

#[get("/{id}")]
pub async fn get_cart(
    path: Path<i32>,
    data: Data<AppState>
) -> Result<HttpResponse, ApiError> {
    let db = &data.db;
    let user_id = path.into_inner();
    let data = services::get_cart(db, user_id).await?;
    Ok(HttpResponse::Ok().json(data))
}

#[derive(Deserialize)]
struct AddItemToCartRequest {
    product_id: i32
}

#[post("/{id}")]
pub async fn add_item_to_cart(
    path: Path<i32>,
    body: Json<AddItemToCartRequest>,
    data: Data<AppState>
) -> Result<HttpResponse, ApiError> {
    let user_id = path.into_inner();
    let product_id = body.product_id;
    let db = &data.db;
    let data = services::add_item_to_cart(db, product_id, user_id).await?;
    Ok(HttpResponse::Ok().json(data))
}

#[patch("/{id}")]
pub async fn decrement_quantity(
    path: Path<i32>,
    body: Json<AddItemToCartRequest>,
    data: Data<AppState>
) -> Result<HttpResponse, ApiError> {
    let user_id = path.into_inner();
    let product_id = body.product_id;
    let db = &data.db;
    let data = services::decrement_quantity(db, product_id, user_id).await?;
    Ok(HttpResponse::Ok().json(data))
}

#[delete("/{id}")]
pub async fn delete_product_from_cart(
    path: Path<i32>,
    body: Json<AddItemToCartRequest>,
    data: Data<AppState>
) -> Result<HttpResponse, ApiError> {
    let user_id = path.into_inner();
    let product_id = body.product_id;
    let db = &data.db;
    let data = services::delete_product_from_cart(db, product_id, user_id).await?;
    Ok(HttpResponse::Ok().json(data))
}