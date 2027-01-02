# Changelog

## Unreleased

## 0.30.4

- No significant changes since `0.30.3`.

## 0.30.3

- Reject quotes, backslashes, delimiters, and control characters when serializing `Forwarded` header values, and respect quoted strings when parsing `Forwarded` headers. [GHSA-5g65-v2hj-hxq9](https://github.com/actix/actix-web-lab/security/advisories/GHSA-5g65-v2hj-hxq9)

## 0.30.2

- Add `web::group()` and `web::Group` to apply middleware to routes and services without a common path prefix.
- Better validation of `CacheDirective` names and arguments.

## 0.30.1

- Add `middleware::Bypass` type.
- Add `middleware::MiddlewareExt` extension trait.
- Add `middleware::MiddlewareExt::bypass()` to skip middleware on paths matching `regex::Regex` patterns.
- Improve performance of `Json`, `Query`, and `UrlEncodedForm` extractors in success cases.

## 0.30.0

- Support generic type parameters and trait bounds in `#[derive(FromRequest)]`.
- Fix `#[derive(FromRequest)]` when fields have unrelated attributes.
- Fix `#[derive(FromRequest)]` for structs with one extractor field or only `#[from_request(copy_from_app_data)]` fields.
- Fix `#[derive(FromRequest)]` field name collisions with internal macro bindings.
- Deprecate `body::{new_infallible_body_stream, new_infallible_sized_stream}` in favor of the upstream `actix_web::body::{BodyStream, SizedStream}::from_infallible()` constructors.
- Deprecate the `sse` module in favor of the [`actix-sse`](https://crates.io/crates/actix-sse) crate.

## 0.29.5

- Add `deser_0_10::DeserJson`, a JSON extractor with payload size limits and deserialization error context, behind the `deser-0_10` feature.

## 0.29.4

- No significant changes since `0.29.3`.

## 0.29.3

- No significant changes since `0.29.2`.

## 0.29.2

- No significant changes since `0.29.1`.

## 0.29.1

- Normalize line endings in SSE data and comments, and report encoding errors through the response body.

## 0.29.0

- Change the associated future types of `Host`, `LocalData`, `Path`, `SwapData`, `LoadShed`, and `NormalizePath` to `std::future::Ready`.

## 0.28.0

- Update all RustCrypto dependencies.
- Update `actix-files` dependency to `0.7`.

## 0.27.0

- Apply configured HSTS headers to error responses returned by wrapped services.
- `RedirectHttps` now requires wrapped services to use `actix_web::Error` as their error type.

## 0.26.0

- Add `middleware::HostAllowlist` and `RedirectHttps::allow_hosts()` to harden redirect middleware against host header poisoning when configured.
- Convert `RedirectToWww` and `RedirectToNonWww` to struct-based middleware with explicit `allow_hosts()` setters.

## 0.25.0

- Update `serde_cbor_2` dependency to `0.13`.
- Update `serde_html_form` dependency to `0.4`.
- Minimum supported Rust version (MSRV) is now 1.88.

## 0.24.3

- Add `ConditionOption` middleware.

## 0.24.2

- Add `LazyDataShared` extractor.

## 0.24.1

- Fix `RedirectHttps` middleware when used with IPv6 addresses.

## 0.24.0

- Re-work `Json` extractor error handling.
- Re-work `UrlEncodedForm` extractor error handling.
- Upgrade to edition 2024.
- Minimum supported Rust version (MSRV) is now 1.85.

## 0.23.0

- Add `header::ClearSiteData` header.
- Add `header::ClearSiteDataDirective` type
- Remove `response::Html` responder.
- Remove `middleware::from_fn()` middleware.
- Remove `extract::ThinData` extractor.

## 0.22.0

- Add `extract::QueryDeserializeError` type.
- Re-work `Query` deserialization error handling.
- Implement `Clone` for `extract::Path<T: Clone>`.
- The `Deref` implementation for `header::CacheControl` now returns a slice instead of a `Vec`.
- Deprecate `middleware::from_fn()` now it has graduated to Actix Web.
- Deprecate `extract::ThinData` now it has graduated to Actix Web.

## 0.21.0

- Remove use of `async-trait` on `RequestSignatureScheme` trait.
- Deprecate `respond::Html` now it has graduated to Actix Web.

## 0.20.2

- Add `extract::ThinData` extractor.

## 0.20.1

- Add `redirect_to_non_www` fn middleware.

## 0.20.0

- Add `sse::Sse::from_infallible_stream()` method.
- Add `sse::Sse::{from_receiver, from_infallible_receiver}()` methods.
- Remove `sse::{Sender, ChannelStream}` types.
- Remove `sse::{SendError, TrySendError}` types.
- Remove `sse::channel()` function.
- Remove `sse::{SseSendError, SseTrySendError, SseData, SseMessage}` type aliases.
- Remove `web::Redirect` responder and `web::redirect()` function.
- Remove `guard::Acceptable` guard type.

## 0.19.2

- Add `extract::ReconstructedPath` extractor.
- Add `header::XForwardedPath` header.
- Expose `extract::DEFAULT_BODY_LIMIT`.

## 0.19.1

- Add `Host` extractor.

## 0.19.0

- Deprecate `web::Redirect` now it has graduated to Actix Web.
- Deprecate `guard::Acceptable` now it has graduated to Actix Web.
- Update `serde_html_form` dependency (which powers the `Query` and `Form` extractors) to `0.2`.
- Remove `spa` and `cbor` default crate features.

## 0.18.9

- Add `middleware::map_response()` for mapping responses with an async function.
- Add `middleware::map_response_body()` for mapping response bodies with an async function.
- Add `respond::{MessagePack,MessagePackNamed}` responders.
- Add `respond::Cbor` responder.

## 0.18.8

- Always add `Content-Encoding: identity` header when using `Sse` as a responder.

## 0.18.7

- Add `UrlEncodedForm` extractor with const generic size limit that supports collecting multi-value items into a `Vec`.

## 0.18.6

- Add `#[from_request(copy_from_app_data)]` field attribute to the `FromRequest` derive macro.
- Add extractor support to `from_fn` when used as initial arguments.
- Feature gate `spa` features. Enabled by default.
- Fix `derive` feature flag.

## 0.18.5

- Expose `util::fork_request_payload()` helper.
- Add reduced `Bytes` extractor with const generic size limit.

## 0.18.4

- Add `Forwarded` typed header.

## 0.18.3

- Fix `NormalizePath` when used in redirecting mode.

## 0.18.2

- Add `LoadShed` middleware.

## 0.18.1

- No significant changes since `0.18.0`.

## 0.18.0

- Add `body::{writer, Writer}` rudimentary async-write body adapter.
- Add error type parameter to `body::channel` and `body::Sender`.
- Add `body::Sender::close()` with optional error argument.
- Unwrap `body::Sender::send()` return error type.

## 0.17.0

- Add `sse::Sse::from_stream()` constructor.
- Add `sse::Data::new_json()` constructor.
- Rename `sse::{sse => channel}()`.
- Rename `sse::{SseData => Data}()`.
- Rename `sse::{SseMessage => Event}()`.
- Rename `sse::{SseSendError => SendError}`.
- Rename `sse::{SseTrySendError => TrySendError}`.
- Remove `extract::BodyHash` and associated types; promoted to `actix-hash` crate.
- Remove `extract::BodyHmac` and associated types; prefer `RequestSignatureScheme` + `RequestSignature`. See `body_hmac` in examples folder.
- Remove `header::Hsts` alias; use `header::StrictTransportSecurity`.

## 0.16.9

- Add `SseSender::send`.
- Add `SseSender::try_send`.
- Expose `SseData`.
- Expose `SseMessage`.
- Expose `SseSendError`.
- Deprecate other `SseSender` methods.

## 0.16.8

- Add semantic `Sse` (server-sent events) responder with channel-like interface.

## 0.16.7

- Implement `FromStr` and `Header::parse` for `StrictTransportSecurity`.
- Implement `PartialEq` and `Eq` for `StrictTransportSecurity`.

## 0.16.6

- Add `PanicReporter` middleware.

## 0.16.5

- Add basic `CatchPanic` middleware.

## 0.16.4

- Add alternative `NormalizePath` middleware with redirect option.

## 0.16.3

- Add `ContentLength` typed header.
- Add `BodyLimit` extractor wrapper.

## 0.16.2

- Rename `Hsts` header to `StrictTransportSecurity`. Old name kept as alias for compatibility.

## 0.16.1

- `Query` extractor now supports collecting multi-value items into a `Vec`.
- Add `derive` crate feature (on-by-default) that enables derive macros.

## 0.16.0

- Add very basic `FromRequest` derive macro.
- `RequestSignatureScheme` associated types are no longer bound to RustCrypto ecosystem.
- Deprecate `BodyHmac`; migrate to `RequestSignature[Scheme]`.

## 0.15.2

- No significant changes since `0.15.1`.

## 0.15.1

- Add `RequestSignatureScheme` trait and `RequestSignature` extractor.
- Add `SwapData` extractor.
- Add `LocalData` extractor.
- Deprecate `BodyHash`; it has migrated to the [`actix-hash`](https://crates.io/crates/actix-hash) crate.

## 0.15.0

- Add `CacheControl` typed header.
- Add `CacheDirective` type with support for modern cache directives.

## 0.14.0

- Add `test` module containing new test request builders and response testing macros.
- Add `RedirectHttps::to_port()` for specifying custom HTTPS redirect port.
- Fix `RedirectHttps` when host contains port already.

## 0.13.0

- Add `Hsts` (Strict-Transport-Security) typed header.
- Convert `redirect_to_https` function middleware to `RedirectHttps` middleware type.
- Add HSTS configuration to new `RedirectHttps` middleware.

## 0.12.1

- Add `Body{Hash, Hmac}::verify_slice()`.

## 0.12.0

- Add `Path` extractor that can be deconstructed.
- `Json` limit const generic parameter now has a default and can be omitted.
- Update `actix-web` dependency to `4.0.0`.

## 0.11.0

- Add alternate `ErrorHandler` middleware.
- Dynamic `HmacConfig` uses async function.
- `BodyHmac::into_parts` includes `Bytes` buffer.

## 0.10.0

- Add `Html` responder.
- Add `BodyHash` extractor wrapper.
- Add `BodyHmac` extractor wrapper.

## 0.9.0

- Add quick SPA service builder `web::spa()`.
- Copy `Query` extractor from Actix Web that can track minor versions of `serde-urlencoded`.

## 0.8.0

- `Csv`, `NdJson`, and `DisplayStream` now take fallible streams.
- Add `{Csv, NdJson, DisplayStream}::new_infallible`.

## 0.7.1

- Add `Redirect::permanent`.
- Default `Redirect` status is now 307 (temporary redirect).

## 0.7.0

- Add `channel` body type.
- `from_fn` middleware can now alter the body type.
- `Next<B>` has an inherent `call` method so that the `Service` doesn't need importing.

## 0.6.1

- No significant changes since `0.6.0`.

## 0.6.0

- Add `DisplayStream` responder.
- Add `from_fn` middleware.

## 0.5.0

- Organise modules and exports.

## 0.4.0

- Add `Csv` responder.

## 0.3.0

- Add `NdJson` responder.

## 0.2.3

- No significant changes since `0.2.2`.

## 0.2.2

- Fix exports.
- Exclude default Actix Web features.

## 0.2.1

- Add `LazyData` extractor.

## 0.2.0

- Add reduced `Json` extractor with const generic size limit.
- Add `Redirect` service.
- Add `Acceptable` guard.

# 0.1.0

- Empty crate.
