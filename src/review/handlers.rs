use actix_web::post;
use actix_web::web::{Json, Path};
use actix_web::{get, web::Data, HttpResponse};

use crate::review::repository::CreateReview;
use crate::review::services;
use crate::{error::ApiError, AppState};

#[get("")]
pub async fn get_reviews(
    data: Data<AppState>
) -> Result<HttpResponse, ApiError> {
    let db = &data.db;
    let reviews = services::get_reviews(db).await?;
    Ok(HttpResponse::Ok().json(reviews))
}

#[post("")]
pub async fn add_review(
    creating_data: Json<CreateReview>,
    data: Data<AppState>
) -> Result<HttpResponse, ApiError> {
    let creating_data = creating_data.into_inner();
    let db = &data.db;
    services::add_reviws(creating_data, db).await?;
    Ok(HttpResponse::Created().finish())
}

#[post("/{review_id}")]
pub async fn like_review(
    path: Path<i32>,
    data: Data<AppState>
) -> Result<HttpResponse, ApiError> {
    let review_id = path.into_inner();
    let db = &data.db;
    services::like_review(review_id, db).await?;
    Ok(HttpResponse::Created().finish())
}