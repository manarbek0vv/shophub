use serde::Serialize;
use sqlx::{Pool, Postgres, prelude::FromRow};
#[derive(sqlx::FromRow)]

// --------------------------------------------------------------

#[derive(Serialize)]
pub struct ProductFromCart {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub price: i32,
    pub rating: i32,
    pub amount: i32,
    pub quantity: i32,
}

pub async fn get_cart_by_user_id(
    db: &Pool<Postgres>,
    user_id: i32,
) -> Result<Vec<ProductFromCart>, sqlx::Error> {
    let products = sqlx::query_as::<_, ProductFromCart>(
        "
            SELECT p.id, p.title, p.description, p.price, p.rating, p.amount, c.quantity
            FROM carts as c
            JOIN products as p ON p.id = c.product_id
            WHERE c.user_id = $1
        ",
    )
    .bind(user_id)
    .fetch_all(db)
    .await?;
    Ok(products)
}

// ----------------------------------------------------------------

#[derive(FromRow, Serialize)]
pub struct Cart {
    pub id: i32,
    pub user_id: i32,
    pub product_id: i32,
    pub quantity: i32,
}

// ADD NEW PRODUCT TO CART (INCREMENT || INSERT NEW ROW IF DOESN'T EXISTS)
pub async fn add_item_to_cart(
    db: &Pool<Postgres>,
    user_id: i32,
    product_id: i32,
) -> Result<Cart, sqlx::Error> {
    // CHECK IF THE CART IS EXISTS
    let existing = sqlx::query_as::<_, Cart>(
        "
        SELECT id, user_id, product_id, quantity
        FROM carts
            WHERE product_id = $1 AND user_id = $2
    ",
    )
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    // IF THE CART IS EXISTS -> INCREASE QUANTITY
    if let Some(cart) = existing {
        let new_quantity = cart.quantity + 1;
        let updated = sqlx::query_as::<_, Cart>(
            "
                UPDATE carts
                SET quantity = $1
                WHERE id = $2
                RETURNING id, product_id, user_id, quantity
            ",
        )
        .bind(new_quantity)
        .bind(cart.id)
        .fetch_one(db)
        .await?;
        Ok(updated)
    }
    // ELSE -> INSERT NEW ROW INTO DB
    else {
        let inserted = sqlx::query_as::<_, Cart>(
            "
                    INSERT INTO carts (product_id, user_id, quantity)
                    VALUES ($1, $2, $3)
                    RETURNING id, product_id, user_id, quantity
                ",
        )
        .bind(product_id)
        .bind(user_id)
        .bind(1)
        .fetch_one(db)
        .await?;
        Ok(inserted)
    }
}

// ---------------------------------------------------

#[derive(sqlx::FromRow)]
struct CartQty { quantity: i32 }

pub async fn decrement_quantity(
    db: &Pool<Postgres>,
    user_id: i32,
    product_id: i32,
) -> Result<Option<Cart>, sqlx::Error> {
    let existing = sqlx::query_as::<_, CartQty>(
        "
        SELECT quantity
        FROM carts
        WHERE product_id = $1 AND user_id = $2
    ",
    )
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(db)
    .await?;

    if let Some(cart) = existing {
        let new_quantity = cart.quantity - 1;

        if new_quantity <= 0 {
            return delete_product_from_cart(db, user_id, product_id).await;
        } else {
            let updated = sqlx::query_as::<_, Cart>(
                "
            UPDATE carts
            SET quantity = $1
            WHERE product_id = $2 AND user_id = $3
            RETURNING id, user_id, product_id, quantity
        ",
            )
            .bind(new_quantity)
            .bind(product_id)
            .bind(user_id)
            .fetch_one(db)
            .await?;

            Ok(Some(updated))
        }
    } else {
        Ok(None)
    }
}

// --------------------------------------------------

pub async fn delete_product_from_cart(
    db: &Pool<Postgres>,
    user_id: i32,
    product_id: i32,
) -> Result<Option<Cart>, sqlx::Error> {
    sqlx::query_as::<_, Cart>("
        DELETE FROM carts
        WHERE product_id = $1 AND user_id = $2
        RETURNING id, product_id, user_id, quantity
    ")
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(db)
    .await
}