//! For trait documentation, see [`MiddlewareExt`].

use crate::bypass::Bypass;

/// Extension trait that adds fluent bypass configuration to Actix Web middleware.
///
/// # Examples
///
/// ```
/// use actix_web::{App, middleware::Logger};
/// use actix_web_lab::middleware::MiddlewareExt as _;
/// use regex::Regex;
///
/// let health_re = Regex::new(r"^/health$").unwrap();
///
/// let app = App::new().wrap(Logger::default().bypass().paths_matching(&health_re));
/// ```
pub trait MiddlewareExt: Sized {
    /// Wraps this middleware in a [`Bypass`] builder.
    fn bypass(self) -> Bypass<Self> {
        Bypass::new(self)
    }
}

impl<M> MiddlewareExt for M {}
