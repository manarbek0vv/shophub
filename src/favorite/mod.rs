use actix_web::web::{ ServiceConfig, scope};

pub mod handlers;
pub mod services;
pub mod repository;

pub fn routes(cfg: &mut ServiceConfig) {
    use handlers::*;
    cfg
    .service(
        scope("favorite")
        .service(get_favorite_by_user_id)
        .service(add_product_to_favorite)
        .service(delete_product_from_favorite)
    );
}