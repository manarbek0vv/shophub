use serde::Serialize;
use sqlx::{Pool, Postgres};

// -------------------------------------------------

#[derive(sqlx::FromRow, Serialize)]
pub struct FavoriteProduct {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub price: i32,
    pub rating: i32,
    pub amount: i32,
}

pub async fn get_favorite_by_user_id(
    db: &Pool<Postgres>,
    user_id: i32
) -> Result<Vec<FavoriteProduct>, sqlx::Error> {
    sqlx::query_as::<_, FavoriteProduct>("
        SELECT p.id, p.title, p.description, p.price, p.rating, p.amount
        FROM favorites AS f
        JOIN products AS p ON f.product_id = p.id
        WHERE f.user_id = $1
    ").bind(user_id)
    .fetch_all(db)
    .await
}

// ------------------------------------------------

pub async fn add_product_to_favorite(
    db: &Pool<Postgres>,
    product_id: i32,
    user_id: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query("
        INSERT INTO favorites (product_id, user_id)
        VALUES ($1, $2)
    ")
    .bind(product_id)
    .bind(user_id)
    .execute(db)
    .await?;
    Ok(())
}

// --------------------------------------------

pub async fn delete_product_from_favorite(
    db: &Pool<Postgres>,
    product_id: i32,
    user_id: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query("
        DELETE FROM favorites
        WHERE product_id = $1 AND user_id = $2
    ")
    .bind(product_id)
    .bind(user_id)
    .execute(db).await?;
    Ok(())
}