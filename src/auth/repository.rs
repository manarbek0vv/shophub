use sqlx::{prelude::FromRow, Pool, Postgres};

#[derive(FromRow, Clone)]
pub struct User {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub password: String,
}

pub struct NewUser {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub password: String,
}

pub async fn find_user_by_email(
    db: &Pool<Postgres>,
    email: &str,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("
        SELECT id, first_name, last_name, email, password
        FROM users
        WHERE email = $1
        ")
    .bind(email)
    .fetch_optional(db)
    .await
}

pub async fn insert_user(
    db: &Pool<Postgres>,
    new_user: NewUser
) -> Result<(), sqlx::Error> {
    sqlx::query("
        INSERT INTO users (first_name, last_name, email, password)
        VALUES ($1, $2, $3, $4)
    ")
    .bind(new_user.first_name)
    .bind(new_user.last_name)
    .bind(new_user.email)
    .bind(new_user.password)
    .execute(db)
    .await
    .map(|_| ())
}