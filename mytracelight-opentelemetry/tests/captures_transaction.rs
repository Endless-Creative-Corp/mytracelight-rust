#![expect(missing_docs, reason = "predates lint enforcement")]

mod shared;

use opentelemetry::{
    global,
    trace::{Tracer, TracerProvider},
};
use opentelemetry_sdk::trace::SdkTracerProvider;
use mytracelight_opentelemetry::{MyTraceLightPropagator, MyTraceLightSpanProcessor};

#[test]
fn test_captures_transaction() {
    // Initialize MyTraceLight
    let transport = shared::init_mytracelight(1.0); // Sample all spans

    // Set up OpenTelemetry
    global::set_text_map_propagator(MyTraceLightPropagator::new());
    let tracer_provider = SdkTracerProvider::builder()
        .with_span_processor(MyTraceLightSpanProcessor::new())
        .build();
    let tracer = tracer_provider.tracer("test".to_string());

    // Create and end a root span
    tracer.in_span("root_span", |_| {
        // Span body is empty, just creating the span
    });

    // Check that data was sent to MyTraceLight
    let envelopes = transport.fetch_and_clear_envelopes();
    assert_eq!(
        envelopes.len(),
        1,
        "Expected one transaction to be sent to MyTraceLight"
    );

    let transaction = envelopes[0].items().next().unwrap();
    match transaction {
        mytracelight::protocol::EnvelopeItem::Transaction(tx) => {
            assert_eq!(tx.name.as_deref(), Some("root_span"));
        }
        unexpected => panic!("Expected transaction, but got {unexpected:#?}"),
    }
}
