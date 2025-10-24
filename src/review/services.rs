use sqlx::{Pool, Postgres};

use crate::{error::ApiError, review::repository::{self, CreateReview, Review}};

pub async fn get_reviews(
    db: &Pool<Postgres>
) -> Result<Vec<Review>, ApiError> {
    repository::get_reviews(db).await
    .map_err(ApiError::from)
}

pub async fn add_reviws(
    data: CreateReview,
    db: &Pool<Postgres>
) -> Result<(), ApiError> {
    repository::add_review(data, db).await?;
    Ok(())
}

pub async fn like_review(
    review_id: i32,
    db: &Pool<Postgres>
) -> Result<(), ApiError> {
    repository::like_review(review_id, db).await?;
    Ok(())
}