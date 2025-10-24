use actix_web::web::{scope, ServiceConfig};

pub mod handlers;
pub mod services;
pub mod repository;

pub fn routes(cfg: &mut ServiceConfig) {
    cfg
    .service(
        scope("/review")
        .service(handlers::get_reviews)
        .service(handlers::add_review)
        .service(handlers::like_review)
    );
}