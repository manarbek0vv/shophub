# ShopHub

Short description: A server-side Rust application for a product catalog, shopping cart, and reviews.

## Quick start
- Requirements: Rust, Cargo

## Configure environment
- Create .env file in the root of the directory
- fill with following data: DATABASE_URL=postgres://<username>:<password>@localhost/<db_name>

## Apply Database migrations
- In the root directory run: sqlx migrate run

## Run application
- Local: cargo run
- The server listens by default on http://localhost:8080 (change PORT if necessary)
