//! For trait documentation, see [`MiddlewareExt`].

use crate::bypass::Bypass;

/// Extension trait that adds fluent bypass configuration to Actix Web middleware.
///
/// # Examples
///
/// ```
/// use actix_web::{App, middleware::Logger};
/// use actix_web_lab::middleware::MiddlewareExt as _;
/// use lazy_regex::regex;
///
/// let app = App::new().wrap(
///     Logger::default()
///         .bypass()
///         .paths_matching(regex!(r"^/health$")),
/// );
/// ```
pub trait MiddlewareExt: Sized {
    /// Wraps this middleware in a [`Bypass`] builder.
    fn bypass(self) -> Bypass<Self> {
        Bypass::new(self)
    }
}

impl<M> MiddlewareExt for M {}
