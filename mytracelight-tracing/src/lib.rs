//! Capture `tracing` spans and events as MyTraceLight traces and structured logs.
//!
//! We recommend enabling these two layers:
//!
//! - [`SpanLayer`] captures `tracing` spans as MyTraceLight transactions and spans.
//! - [`LogLayer`] captures `tracing` events as MyTraceLight structured logs. Requires the `logs` feature.
//!
//! If you would like MyTraceLight issues for error-level `tracing` events, you can also enable
//! [`ErrorLayer`], which captures `tracing` events as MyTraceLight error events, with support for
//! tags and exception information. Error events count against your error quota, which is
//! typically more expensive than logs. See [Errors](#errors).
//!
//! We also provide [`BreadcrumbLayer`], which adds `tracing` events as breadcrumbs on subsequent
//! MyTraceLight error events. This layer primarily exists to support legacy workflows; we recommend
//! [`LogLayer`] instead.
//!
//! For migration from the legacy combined layer, see [`MyTraceLightLayer`].
//!
//! # Getting started
//!
//! Enable the `tracing` and `logs` features on `mytracelight` to use its tracing integration re-export.
//! Set a traces sample rate to capture transactions, then install the span and log layers with
//! explicit level filters:
//!
//! ```
//! # #[cfg(feature = "logs")]
//! # {
//! use mytracelight::integrations::tracing::{LogLayer, SpanLayer};
//! use tracing_subscriber::filter::LevelFilter;
//! use tracing_subscriber::prelude::*;
//!
//! let _guard = mytracelight::init(
//!     mytracelight::ClientOptions::new()
//!         // Use a lower sample rate in production.
//!         .traces_sample_rate(1.0),
//! );
//!
//! tracing_subscriber::registry()
//!     .with(SpanLayer::new().with_filter(LevelFilter::INFO))
//!     .with(LogLayer::new().with_filter(LevelFilter::INFO))
//!     .init();
//! # }
//! ```
//!
//! The layers do not filter by level internally. The filters above capture `INFO`, `WARN`, and
//! `ERROR` telemetry, excluding `DEBUG` and `TRACE`. Adjust each layer's filter independently to
//! control volume. Global subscriber filters also apply and can suppress telemetry before the
//! MyTraceLight layers receive it.
//!
//! # Spans
//!
//! `SpanLayer` creates a MyTraceLight transaction when no MyTraceLight span is active, or a child span
//! otherwise. For example,
//! [`tracing::instrument`](https://docs.rs/tracing/latest/tracing/attr.instrument.html) creates
//! spans for instrumented functions; arguments become span data unless skipped.
//!
//! With the log layer installed, the `info!` event below produces a log associated with the same
//! trace as the instrumented functions:
//!
//! ```
//! #[tracing::instrument]
//! async fn outer() {
//!     inner(42).await;
//! }
//!
//! #[tracing::instrument]
//! async fn inner(value: i32) {
//!     tracing::info!(value, "completed step");
//! }
//! ```
//!
//! By default, the MyTraceLight span name matches the `tracing` span name, and its operation is
//! `<target>::<span name>`.
//!
//! ## Special span fields
//!
//! - `mytracelight.name` overrides the MyTraceLight span name, including when recorded after creation.
//! - `sentry.op` overrides the MyTraceLight span operation, including when recorded after creation.
//! - `mytracelight.trace` continues the trace from a `sentry-trace` header. It must be set when a
//!   **root MyTraceLight span** is created, meaning no MyTraceLight span is active in the current scope.
//!   Applying it to a child MyTraceLight span or recording it after creation has no effect.
//!
//! ```
//! #[tracing::instrument(skip_all, fields(
//!     mytracelight.name = "GET /payments",
//!     sentry.op = "http.server",
//!     mytracelight.trace = headers.get("sentry-trace").unwrap_or(&"".to_owned()),
//! ))]
//! async fn handle_request(headers: std::collections::HashMap<String, String>) {
//!     // ...
//! }
//! ```
//!
//! # Logs
//!
//! `LogLayer` sends events accepted by its filter as structured logs. Event fields become log
//! attributes.
//!
//! ```
//! tracing::info!(number = 42, my.key = "value", "Processed request");
//! ```
//!
//! # Errors
//!
//! `ErrorLayer` sends events accepted by its filter as MyTraceLight error events, which create MyTraceLight
//! issues. If you would like MyTraceLight issues for `ERROR` events in addition to logs, you can enable
//! the error layer alongside the span and log layers, with an `ERROR` filter:
//!
//! ```
//! # #[cfg(feature = "logs")]
//! # {
//! use mytracelight::integrations::tracing::{ErrorLayer, LogLayer, SpanLayer};
//! use tracing_subscriber::filter::LevelFilter;
//! use tracing_subscriber::prelude::*;
//!
//! tracing_subscriber::registry()
//!     .with(SpanLayer::new().with_filter(LevelFilter::INFO))
//!     .with(LogLayer::new().with_filter(LevelFilter::INFO))
//!     .with(ErrorLayer::new().with_filter(LevelFilter::ERROR))
//!     .init();
//! # }
//! ```

#![cfg_attr(doc_cfg, feature(doc_cfg))]
#![doc(html_favicon_url = "https://mytracelight-brand.storage.googleapis.com/favicon.ico")]
#![doc(html_logo_url = "https://mytracelight-brand.storage.googleapis.com/mytracelight-glyph-black.png")]

mod converters;
mod layer;

#[cfg(feature = "logs")]
#[expect(deprecated, reason = "re-exporting deprecated legacy mapper helpers")]
pub use converters::log_from_event;
#[expect(deprecated, reason = "re-exporting deprecated legacy mapper helpers")]
pub use converters::{breadcrumb_from_event, event_from_event};
pub use layer::*;

const TAGS_PREFIX: &str = "tags.";
const MYTRACELIGHT_OP_FIELD: &str = "sentry.op";
const MYTRACELIGHT_NAME_FIELD: &str = "mytracelight.name";
const MYTRACELIGHT_TRACE_FIELD: &str = "mytracelight.trace";
