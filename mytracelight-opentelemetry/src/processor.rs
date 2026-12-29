//! An OpenTelemetry [SpanProcessor](https://opentelemetry.io/docs/specs/otel/trace/sdk/#span-processor) for MyTraceLight.
//!
//! [`MyTraceLightSpanProcessor`] allows the MyTraceLight Rust SDK to integrate with OpenTelemetry.
//! It transforms OpenTelemetry spans into MyTraceLight transactions/spans and sends them to MyTraceLight.
//!
//! # Configuration
//!
//! Unless you have no need for distributed tracing, this should be used together with [`crate::propagator::MyTraceLightPropagator`]. An example of
//! setting up both is provided in the [crate-level documentation](../).

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, SystemTime};

use opentelemetry::global::ObjectSafeSpan;
use opentelemetry::trace::{get_active_span, SpanId};
use opentelemetry::Context;
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::trace::{Span, SpanData, SpanProcessor};

use mytracelight_core::{TracePropagationContext, TransactionContext, TransactionOrSpan};
use opentelemetry_sdk::Resource;

use crate::converters::{
    convert_span_id, convert_span_kind, convert_span_status, convert_trace_id, convert_value,
};

/// A mapping from MyTraceLight span IDs to MyTraceLight spans/transactions.
/// MyTraceLight spans are created with the same SpanId as the corresponding OTEL span, so this is used
/// to track OTEL spans across start/end calls.
type SpanMap = Arc<Mutex<HashMap<mytracelight_core::protocol::SpanId, TransactionOrSpan>>>;

static SPAN_MAP: LazyLock<SpanMap> = LazyLock::new(|| Arc::new(Mutex::new(HashMap::new())));

/// An OpenTelemetry SpanProcessor that converts OTEL spans to MyTraceLight spans/transactions and sends
/// them to MyTraceLight.
#[derive(Debug, Clone)]
pub struct MyTraceLightSpanProcessor {}

impl MyTraceLightSpanProcessor {
    /// Creates a new `MyTraceLightSpanProcessor`.
    pub fn new() -> Self {
        mytracelight_core::configure_scope(|scope| {
            // Associate MyTraceLight events with the correct span and trace.
            // This works as long as all MyTraceLight spans/transactions are managed exclusively through OTEL APIs.
            scope.add_event_processor(|mut event| {
                get_active_span(|otel_span| {
                    let span_map = SPAN_MAP.lock().unwrap();

                    let Some(mytracelight_span) =
                        span_map.get(&convert_span_id(&otel_span.span_context().span_id()))
                    else {
                        return;
                    };

                    let (span_id, trace_id) = match mytracelight_span {
                        TransactionOrSpan::Transaction(transaction) => (
                            transaction.get_trace_context().span_id,
                            transaction.get_trace_context().trace_id,
                        ),
                        TransactionOrSpan::Span(span) => {
                            (span.get_span_id(), span.get_trace_context().trace_id)
                        }
                    };

                    if let Some(mytracelight_core::protocol::Context::Trace(trace_context)) =
                        event.contexts.get_mut("trace")
                    {
                        trace_context.trace_id = trace_id;
                        trace_context.span_id = span_id;
                    } else {
                        event.contexts.insert(
                            "trace".into(),
                            mytracelight_core::protocol::TraceContext {
                                span_id,
                                trace_id,
                                ..Default::default()
                            }
                            .into(),
                        );
                    }
                });
                Some(event)
            });
        });
        Self {}
    }
}

impl Default for MyTraceLightSpanProcessor {
    /// Creates a default `MyTraceLightSpanProcessor`.
    fn default() -> Self {
        Self::new()
    }
}

impl SpanProcessor for MyTraceLightSpanProcessor {
    fn on_start(&self, span: &mut Span, ctx: &Context) {
        let span_id = span.span_context().span_id();
        let trace_id = span.span_context().trace_id();

        let mut span_map = SPAN_MAP.lock().unwrap();

        let mut span_description = String::new();
        let mut span_op = String::new();
        let mut span_start_timestamp = SystemTime::now();
        let mut parent_mytracelight_span = None;
        if let Some(data) = span.exported_data() {
            span_description = data.name.to_string();
            span_op = span_description.clone(); // TODO: infer this from OTEL span attributes
            span_start_timestamp = data.start_time;
            if data.parent_span_id != SpanId::INVALID {
                parent_mytracelight_span = span_map.get(&convert_span_id(&data.parent_span_id));
            };
        }
        let span_description = span_description.as_str();
        let span_op = span_op.as_str();

        let mytracelight_span = {
            if let Some(parent_mytracelight_span) = parent_mytracelight_span {
                // continue local trace
                TransactionOrSpan::Span(parent_mytracelight_span.start_child_with_details(
                    span_op,
                    span_description,
                    convert_span_id(&span_id),
                    span_start_timestamp,
                ))
            } else {
                let mytracelight_ctx = {
                    if let Some(trace_context) = ctx.get::<TracePropagationContext>() {
                        // continue remote trace
                        TransactionContext::continue_from_trace_propagation_context(
                            span_description,
                            span_op,
                            trace_context,
                            Some(convert_span_id(&span_id)),
                        )
                    } else {
                        // start a new trace
                        TransactionContext::new_with_details(
                            span_description,
                            span_op,
                            convert_trace_id(&trace_id),
                            Some(convert_span_id(&span_id)),
                            None,
                        )
                    }
                };
                let tx = mytracelight_core::start_transaction_with_timestamp(
                    mytracelight_ctx,
                    span_start_timestamp,
                );
                TransactionOrSpan::Transaction(tx)
            }
        };
        span_map.insert(convert_span_id(&span_id), mytracelight_span);
    }

    fn on_end(&self, data: SpanData) {
        let span_id = data.span_context.span_id();

        let mut span_map = SPAN_MAP.lock().unwrap();

        let Some(mytracelight_span) = span_map.remove(&convert_span_id(&span_id)) else {
            return;
        };

        // TODO: read OTEL span events and convert them to MyTraceLight breadcrumbs/events

        mytracelight_span.set_data("otel.kind", convert_span_kind(data.span_kind));
        for attribute in data.attributes {
            mytracelight_span.set_data(attribute.key.as_str(), convert_value(attribute.value));
        }

        // TODO: read OTEL semantic convention span attributes and map them to the appropriate
        // MyTraceLight span attributes/context values

        if let TransactionOrSpan::Transaction(transaction) = &mytracelight_span {
            transaction.set_origin("auto.otel");
        }
        mytracelight_span.set_status(convert_span_status(&data.status));
        mytracelight_span.finish_with_timestamp(data.end_time);
    }

    fn force_flush(&self) -> OTelSdkResult {
        Ok(())
    }

    fn shutdown(&self) -> OTelSdkResult {
        Ok(())
    }

    fn shutdown_with_timeout(&self, _timeout: Duration) -> OTelSdkResult {
        Ok(())
    }

    fn set_resource(&mut self, resource: &Resource) {
        mytracelight_core::configure_scope(|scope| {
            let otel_context = mytracelight_core::protocol::OtelContext {
                resource: resource
                    .iter()
                    .map(|(key, value)| (key.as_str().into(), convert_value(value.clone())))
                    .collect(),
                ..Default::default()
            };
            scope.set_context(
                "otel",
                mytracelight_core::protocol::Context::from(otel_context),
            );
        });
    }
}
