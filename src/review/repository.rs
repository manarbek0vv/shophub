use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};

#[derive(sqlx::FromRow, Serialize)]
pub struct Review {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub rating: i32,
    pub likes: i32,
    pub product_title: String,
    pub user: String
}

pub async fn get_reviews(
    db: &Pool<Postgres>
) -> Result<Vec<Review>, sqlx::Error> {
    sqlx::query_as::<_, Review>("
        SELECT r.id, r.title, r.description, r.rating, r.likes, p.title AS product_title, u.first_name || ' ' || u.last_name AS user
        FROM reviews AS r
        JOIN products AS p ON r.product_id = p.id
        JOIN users AS u ON r.user_id = u.id
    ")
    .fetch_all(db)
    .await
}

#[derive(Deserialize)]
pub struct CreateReview {
    title: String,
    description: String,
    rating: i32,
    product_id: i32,
    user_id: i32,
}

pub async fn add_review(
    create_data: CreateReview,
    db: &Pool<Postgres>
) -> Result<(), sqlx::Error> {
    sqlx::query("
        INSERT INTO reviews (title, description, rating, product_id, user_id)
        VALUES ($1, $2, $3, $4, $5)
    ")
    .bind(create_data.title)
    .bind(create_data.description)
    .bind(create_data.rating)
    .bind(create_data.product_id)
    .bind(create_data.user_id)
    .execute(db)
    .await?;

    Ok(())
}


pub async fn like_review(
    review_id: i32,
    db: &Pool<Postgres>,
) -> Result<(), sqlx::Error> {
    sqlx::query("
        UPDATE reviews
        SET likes = COALESCE(likes, 0) + 1
        WHERE id = $1
    ")
    .bind(review_id)
    .execute(db).await?;

    Ok(())
}