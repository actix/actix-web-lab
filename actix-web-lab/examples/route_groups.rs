//! Add a response header to selected routes without changing their paths.
//!
//! Run with `cargo run -p actix-web-lab --example route_groups`.
//! Responses from `/dashboard` and `/users/7` include `x-group: account`.
//! The app registers `/public` after the group. Its response has no `x-group` header.

use actix_web::{App, HttpResponse, HttpServer, middleware::DefaultHeaders, web};
use actix_web_lab::web::group;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .configure(
                group((
                    web::resource("/dashboard").to(|| async { "dashboard" }),
                    web::scope("/users").route(
                        "/{id}",
                        web::get().to(|id: web::Path<u32>| async move { format!("user {id}") }),
                    ),
                ))
                .wrap(DefaultHeaders::new().add(("x-group", "account")))
                .into_config(),
            )
            .route("/public", web::get().to(HttpResponse::Ok))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
