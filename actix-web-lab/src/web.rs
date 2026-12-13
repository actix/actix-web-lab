//! Experimental services.
//!
//! Analogous to the `web` module in Actix Web.

pub use crate::group::{Group, GroupMiddleware, GroupService};

/// Groups services so you can apply the same middleware without changing their paths.
///
/// Pass a single [`GroupService`], or use an array or vector for services of the same type.
/// To mix resources, scopes, and other groups, use a tuple of up to twelve items.
///
/// You can also start with [`Group::new()`] and add individual routes with
/// [`Group::route`].
///
/// # Examples
///
/// ```
/// use actix_web::{App, HttpResponse, middleware::DefaultHeaders, web};
/// use actix_web_lab::web::group;
///
/// let app = App::new().configure(
///     group([
///         web::resource("/a").to(HttpResponse::Ok),
///         web::resource("/b").to(HttpResponse::Accepted),
///     ])
///     .wrap(DefaultHeaders::new().add(("x-group", "shared")))
///     .into_config(),
/// );
/// ```
pub fn group(services: impl GroupService) -> Group {
    Group::new().service(services)
}

#[cfg(feature = "spa")]
pub use crate::spa::Spa;

/// Constructs a new Single-page Application (SPA) builder.
///
/// See [`Spa`] docs for more details.
///
/// # Examples
/// ```
/// # use actix_web::App;
/// # use actix_web_lab::web::spa;
/// let app = App::new()
///     // ...api routes...
///     .service(
///         spa()
///             .index_file("./examples/assets/spa.html")
///             .static_resources_mount("/static")
///             .static_resources_location("./examples/assets")
///             .finish(),
///     );
/// ```
#[cfg(feature = "spa")]
pub fn spa() -> Spa {
    Spa::default()
}
