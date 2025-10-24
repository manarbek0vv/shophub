use actix_web::web::{scope, ServiceConfig};

pub mod handlers;
pub mod services;
pub mod repository;

pub fn routes(cfg: &mut ServiceConfig) {
    cfg
    .service(
        scope("/cart")
        .service(handlers::get_cart)
        .service(handlers::add_item_to_cart)
        .service(handlers::decrement_quantity)
        .service(handlers::delete_product_from_cart)
    );
}