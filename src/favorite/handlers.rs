use actix_web::{delete, get, post, HttpResponse};
use actix_web::web::{ Data, Json, Path };
use serde::Deserialize;

use crate::favorite::services;
use crate::{error::ApiError, AppState};

#[get("/{user_id}")]
pub async fn get_favorite_by_user_id(
    path: Path<i32>,
    data: Data<AppState>
) -> Result<HttpResponse, ApiError> {
    let user_id = path.into_inner();
    let db = &data.db;
    let favorites = services::get_favorite_by_user_id(user_id, db).await?;
    Ok(HttpResponse::Ok().json(favorites))
}

#[derive(Deserialize)]
struct FavoriteRequest {
    product_id: i32
}

#[post("{user_id}")]
pub async fn add_product_to_favorite(
    path: Path<i32>,
    body: Json<FavoriteRequest>,
    data: Data<AppState>,
) -> Result<HttpResponse, ApiError> {
    let user_id = path.into_inner();
    let product_id = body.product_id;
    let db = &data.db;
    services::add_product_to_favorite(user_id, product_id, db).await?;
    Ok(HttpResponse::Created().finish())
}


#[delete("{user_id}")]
pub async fn delete_product_from_favorite(
    path: Path<i32>,
    body: Json<FavoriteRequest>,
    data: Data<AppState>,
) -> Result<HttpResponse, ApiError> {
    let user_id = path.into_inner();
    let product_id = body.product_id;
    let db = &data.db;
    services::delete_product_from_favorite(user_id, product_id, db).await?;
    Ok(HttpResponse::Ok().finish())
}