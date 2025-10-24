use actix_web::web::{self, scope};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        scope("/api")
            .configure(crate::auth::routes)
            .configure(crate::cart::routes)
            .configure(crate::favorite::routes)
            .configure(crate::review::routes)
    );
}
