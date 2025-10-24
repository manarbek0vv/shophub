use actix_web::web::{self, scope };

pub mod handlers;
pub mod services;
pub mod repository;

pub fn routes(cfg: &mut web::ServiceConfig) {
    use handlers::*;
    cfg
    .service(
scope("/auth")
        .service(register)
        .service(login)
    );
}