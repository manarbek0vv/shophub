use actix_web::{web, App, HttpServer};
use shophub::{routes::configure, AppState};
use sqlx::{postgres::PgPoolOptions };

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
    .unwrap_or_else(|_| "postgres://user:password@localhost:5432/database_name".to_string());

    let pool = match PgPoolOptions::new()
    .max_connections(10)
    .connect(&database_url)
    .await {
        Ok(pool) => {
            println!("✅ Connection to the database is successful!");
            pool
        },
        Err(err) => {
            println!("🔥 Failed to connect to the database: {:?}", err);
            std::process::exit(1);
        }
    };

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(AppState { db: pool.clone() }))
            .configure(configure)
            
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}