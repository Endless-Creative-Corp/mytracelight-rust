//! OpenTelemetry support for MyTraceLight.
//!
//! This integration allows you to capture spans from your existing OpenTelemetry setup and send
//! them to MyTraceLight, with support for distributed tracing.
//!
//! It's assumed that only the [OpenTelemetry tracing
//! API](https://opentelemetry.io/docs/specs/otel/trace/api/) is used to start/end/modify Spans.
//! Mixing it with the MyTraceLight tracing API (e.g. `mytracelight_core::start_transaction(ctx)`) will not
//! work, as the spans created with the two methods will not be nested properly.
//!
//! Capturing events with `mytracelight::capture_event` will send them to MyTraceLight with the correct
//! trace and span association.
//!
//! # Configuration
//!
//! Use the `opentelemetry` feature of the [`mytracelight`](https://crates.io/crates/mytracelight) crate to
//! enable this integration. Your application must also depend directly on
//! [`opentelemetry` 0.32](https://crates.io/crates/opentelemetry) and
//! [`opentelemetry_sdk` 0.32](https://crates.io/crates/opentelemetry_sdk), with the `trace` feature
//! enabled for both. The integration is available as
//! `mytracelight::integrations::opentelemetry`.
//!
//! Initialize MyTraceLight with a `traces_sample_rate`, then register the [`MyTraceLightPropagator`] and the
//! [`MyTraceLightSpanProcessor`]:
//!
//! ```
//! use opentelemetry::{
//!     global,
//!     trace::{TraceContextExt, Tracer},
//!     KeyValue,
//! };
//! use opentelemetry_sdk::trace::SdkTracerProvider;
//! use mytracelight::integrations::opentelemetry as mytracelight_opentelemetry;
//!
//! // Initialize the MyTraceLight SDK
//! let _guard = mytracelight::init((
//!     "https://your-dsn@mytracelight.my.id/0",
//!     mytracelight::ClientOptions::new()
//!         // Enable capturing of traces; set this a to lower value in production.
//!         // For more sophisticated behavior use a custom
//!         // [`mytracelight::ClientOptions::traces_sampler`] instead.
//!         // That's the equivalent of a tail sampling processor in OpenTelemetry.
//!         // These options will only affect sampling of the spans that are sent to MyTraceLight,
//!         // not of the underlying OpenTelemetry spans.
//!         .traces_sample_rate(1.0)
//!         .debug(true),
//! ));
//!
//! // Register the MyTraceLight propagator to enable distributed tracing
//! global::set_text_map_propagator(mytracelight_opentelemetry::MyTraceLightPropagator::new());
//!
//! let tracer_provider = SdkTracerProvider::builder()
//!     // Register the MyTraceLight span processor to send OpenTelemetry spans to MyTraceLight
//!     .with_span_processor(mytracelight_opentelemetry::MyTraceLightSpanProcessor::new())
//!     .build();
//!
//! global::set_tracer_provider(tracer_provider);
//! ```
//!
//! # Usage
//!
//! Use the OpenTelemetry API to create spans. They will be captured by MyTraceLight:
//!
//! ```
//! # use opentelemetry::{
//! #     global,
//! #     trace::{TraceContextExt, Tracer},
//! #     KeyValue,
//! # };
//!
//! let tracer = global::tracer("tracer");
//! // Creates a MyTraceLight span (transaction) with the name set to "example"
//! tracer.in_span("example", |_| {
//!     // Creates a MyTraceLight child span with the name set to "child"
//!     tracer.in_span("child", |cx| {
//!         // OTEL span attributes are captured as data attributes on the MyTraceLight span
//!         cx.span().set_attribute(KeyValue::new("my", "attribute"));
//!
//!         // Captures a MyTraceLight error message and associates it with the ongoing child span
//!         mytracelight::capture_message("Everything is on fire!", mytracelight::Level::Error);
//!     });
//! });
//! ```

mod converters;
mod processor;
mod propagator;

pub use processor::*;
pub use propagator::*;
