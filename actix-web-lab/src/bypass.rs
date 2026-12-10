//! For middleware documentation, see [`Bypass`].

use std::{
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{self, Poll, ready},
};

use actix_web::{
    body::EitherBody,
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
};
use futures_util::future::LocalBoxFuture;
use pin_project_lite::pin_project;
use regex::Regex;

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

/// Middleware wrapper that skips an inner middleware when a request matches configured rules.
///
/// Matching operates on [`ServiceRequest::path`], which excludes the query string.
///
/// # Middleware Order and Path Normalization
///
/// In `App::wrap`, middleware runs before routing. Paths are matched as received on the request
/// URI without percent-decoding or trailing-slash normalization. If your application normalizes
/// paths with `NormalizePath`, register `NormalizePath` outside `Bypass`.
///
/// # Examples
///
/// ```
/// use actix_web::{App, middleware::DefaultHeaders};
/// use actix_web_lab::middleware::{Bypass, MiddlewareExt as _};
/// use regex::Regex;
///
/// let health_re = Regex::new(r"^/(health|ready)$").unwrap();
/// let metrics_re = Regex::new(r"^/metrics(?:/.*)?$").unwrap();
///
/// // Using the extension trait:
/// let _app = App::new().wrap(
///     DefaultHeaders::new()
///         .add(("x-example", "1"))
///         .bypass()
///         .paths_matching(&health_re)
///         .paths_matching(&metrics_re),
/// );
///
/// // Using Bypass::new directly:
/// let _app = App::new().wrap(
///     Bypass::new(DefaultHeaders::new().add(("x-example", "1"))).paths_matching(&health_re),
/// );
/// ```
#[derive(Debug, Clone)]
pub struct Bypass<M> {
    middleware: M,
    patterns: Vec<Regex>,
}

impl<M> Bypass<M> {
    /// Creates a new `Bypass` wrapper around `middleware` with no bypass rules.
    pub fn new(middleware: M) -> Self {
        Self {
            middleware,
            patterns: Vec::new(),
        }
    }

    /// Bypasses the wrapped middleware for requests whose path matches `regex`.
    ///
    /// This method accepts `&Regex`, so it works directly with static regex macros such as
    /// `lazy_regex::regex!` as well as borrowed [`Regex`] values.
    ///
    /// Call this method multiple times to register additional patterns. The wrapped middleware is
    /// skipped if any registered pattern matches [`ServiceRequest::path`].
    pub fn paths_matching(mut self, regex: &Regex) -> Self {
        self.patterns.push(regex.clone());
        self
    }
}

impl<S, M, BE, BD, Err> Transform<S, ServiceRequest> for Bypass<M>
where
    S: Service<ServiceRequest, Response = ServiceResponse<BD>, Error = Err> + 'static,
    M: Transform<Rc<S>, ServiceRequest, Response = ServiceResponse<BE>, Error = Err>,
    M::Future: 'static,
    M::InitError: 'static,
    M::Transform: 'static,
{
    type Response = ServiceResponse<EitherBody<BE, BD>>;
    type Error = Err;
    type Transform = BypassService<M::Transform, S>;
    type InitError = M::InitError;
    type Future = LocalBoxFuture<'static, Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        let bypass = Rc::new(service);
        let fut = self.middleware.new_transform(Rc::clone(&bypass));
        let patterns = self.patterns.clone();

        Box::pin(async move {
            let wrapped = fut.await?;

            Ok(BypassService {
                wrapped,
                bypass,
                patterns,
            })
        })
    }
}

/// Middleware service used by [`Bypass`] to dispatch to the wrapped or inner service.
#[derive(Debug)]
pub struct BypassService<M, S> {
    wrapped: M,
    bypass: Rc<S>,
    patterns: Vec<Regex>,
}

impl<M, S, BE, BD, Err> Service<ServiceRequest> for BypassService<M, S>
where
    M: Service<ServiceRequest, Response = ServiceResponse<BE>, Error = Err>,
    S: Service<ServiceRequest, Response = ServiceResponse<BD>, Error = Err>,
{
    type Response = ServiceResponse<EitherBody<BE, BD>>;
    type Error = Err;
    type Future = BypassFuture<M::Future, S::Future>;

    fn poll_ready(&self, cx: &mut task::Context<'_>) -> Poll<Result<(), Self::Error>> {
        ready!(self.wrapped.poll_ready(cx))?;
        self.bypass.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let path = req.path();

        if self.patterns.iter().any(|re| re.is_match(path)) {
            BypassFuture::Bypassed {
                fut: self.bypass.call(req),
            }
        } else {
            BypassFuture::Wrapped {
                fut: self.wrapped.call(req),
            }
        }
    }
}

pin_project! {
    /// Future returned by [`BypassService`].
    #[doc(hidden)]
    #[project = BypassFutureProj]
    #[derive(Debug)]
    pub enum BypassFuture<E, D> {
        Wrapped { #[pin] fut: E },
        Bypassed { #[pin] fut: D },
    }
}

impl<E, D, BE, BD, Err> Future for BypassFuture<E, D>
where
    E: Future<Output = Result<ServiceResponse<BE>, Err>>,
    D: Future<Output = Result<ServiceResponse<BD>, Err>>,
{
    type Output = Result<ServiceResponse<EitherBody<BE, BD>>, Err>;

    #[inline]
    fn poll(self: Pin<&mut Self>, cx: &mut task::Context<'_>) -> Poll<Self::Output> {
        let res = match self.project() {
            BypassFutureProj::Wrapped { fut } => ready!(fut.poll(cx))?.map_into_left_body(),
            BypassFutureProj::Bypassed { fut } => ready!(fut.poll(cx))?.map_into_right_body(),
        };

        Poll::Ready(Ok(res))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use actix_web::{
        App, Error, HttpResponse,
        body::MessageBody,
        http::{StatusCode, header},
        middleware::{Compat, DefaultHeaders, Logger, Next, from_fn},
        test, web,
    };
    use static_assertions::assert_impl_all;

    use super::*;
    use crate::middleware::RedirectHttps;

    assert_impl_all!(Bypass<RedirectHttps>: Clone, Send, Sync, std::fmt::Debug);

    static HEALTH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/health$").unwrap());

    #[actix_web::test]
    async fn bypasses_matching_path_and_applies_to_others() {
        let app = test::init_service(
            App::new()
                .wrap(
                    DefaultHeaders::new()
                        .add(("x-wrapped", "yes"))
                        .bypass()
                        .paths_matching(&HEALTH_RE),
                )
                .route("/health", web::get().to(|| async { "ok" }))
                .route("/api", web::get().to(|| async { "data" })),
        )
        .await;

        let req = test::TestRequest::get().uri("/health").to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert!(!res.headers().contains_key("x-wrapped"));

        let req = test::TestRequest::get().uri("/api").to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers().get("x-wrapped").unwrap(), "yes");
    }

    #[actix_web::test]
    async fn ignores_query_string_when_matching() {
        let app = test::init_service(
            App::new()
                .wrap(
                    DefaultHeaders::new()
                        .add(("x-wrapped", "yes"))
                        .bypass()
                        .paths_matching(&HEALTH_RE),
                )
                .route("/health", web::get().to(|| async { "ok" })),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/health?verbose=1")
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert!(!res.headers().contains_key("x-wrapped"));
    }

    #[actix_web::test]
    async fn multiple_patterns_use_or_semantics() {
        let ready_re = Regex::new(r"^/ready$").unwrap();
        let metrics_re = Regex::new(r"^/metrics(?:/.*)?$").unwrap();

        let app = test::init_service(
            App::new()
                .wrap(
                    Bypass::new(DefaultHeaders::new().add(("x-wrapped", "yes")))
                        .paths_matching(&HEALTH_RE)
                        .paths_matching(&ready_re)
                        .paths_matching(&metrics_re),
                )
                .default_service(web::to(HttpResponse::Ok)),
        )
        .await;

        for bypassed_path in ["/health", "/ready", "/metrics", "/metrics/prometheus"] {
            let req = test::TestRequest::get().uri(bypassed_path).to_request();
            let res = test::call_service(&app, req).await;
            assert!(
                !res.headers().contains_key("x-wrapped"),
                "expected {bypassed_path} to bypass middleware",
            );
        }

        for wrapped_path in ["/", "/api/health", "/metrics-extra"] {
            let req = test::TestRequest::get().uri(wrapped_path).to_request();
            let res = test::call_service(&app, req).await;
            assert_eq!(
                res.headers().get("x-wrapped").map(|v| v.as_bytes()),
                Some(b"yes".as_slice()),
                "expected {wrapped_path} to run middleware",
            );
        }
    }

    #[actix_web::test]
    async fn empty_bypass_always_runs_middleware() {
        let app = test::init_service(
            App::new()
                .wrap(DefaultHeaders::new().add(("x-wrapped", "yes")).bypass())
                .default_service(web::to(HttpResponse::Ok)),
        )
        .await;

        let req = test::TestRequest::get().uri("/health").to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.headers().get("x-wrapped").unwrap(), "yes");
    }

    #[actix_web::test]
    async fn bypasses_short_circuiting_middleware() {
        let app = test::init_service(
            App::new()
                .wrap(RedirectHttps::default().bypass().paths_matching(&HEALTH_RE))
                .route("/health", web::get().to(|| async { "ok" }))
                .route("/app", web::get().to(|| async { "app" })),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("http://localhost/health")
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert!(res.headers().get(header::LOCATION).is_none());

        let req = test::TestRequest::get()
            .uri("http://localhost/app")
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(
            res.headers().get(header::LOCATION).unwrap(),
            "https://localhost/app",
        );
    }

    #[actix_web::test]
    async fn works_with_from_fn_logger_compat_and_scope() {
        async fn tag_response(
            req: ServiceRequest,
            next: Next<impl MessageBody>,
        ) -> Result<ServiceResponse<impl MessageBody>, Error> {
            let mut res = next.call(req).await?;
            res.headers_mut()
                .insert(header::WARNING, header::HeaderValue::from_static("from-fn"));
            Ok(res)
        }

        let public_re = Regex::new(r"^/api/public$").unwrap();

        let app = test::init_service(
            App::new()
                .wrap(Compat::new(
                    Logger::default().bypass().paths_matching(&HEALTH_RE),
                ))
                .service(
                    web::scope("/api")
                        .wrap(from_fn(tag_response).bypass().paths_matching(&public_re))
                        .route("/public", web::get().to(|| async { "public" }))
                        .route("/private", web::get().to(|| async { "private" })),
                ),
        )
        .await;

        let req = test::TestRequest::get().uri("/api/public").to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert!(!res.headers().contains_key(header::WARNING));

        let req = test::TestRequest::get().uri("/api/private").to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers().get(header::WARNING).unwrap(), "from-fn");
    }
}
