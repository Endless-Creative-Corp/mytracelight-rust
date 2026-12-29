#![expect(missing_docs, reason = "predates lint enforcement")]

mod shared;

use mytracelight_tracing::SpanLayer;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::prelude::*;

#[tracing::instrument(fields(
    some = "value",
    mytracelight.name = "updated name",
    mytracelight.op = "updated op",
))]
fn test_fun_record_on_creation() {}

#[tracing::instrument(fields(
    some = "value",
    mytracelight.name = tracing::field::Empty,
    mytracelight.op = tracing::field::Empty,
))]
fn test_fun_record_later() {
    tracing::Span::current().record("mytracelight.name", "updated name");
    tracing::Span::current().record("mytracelight.op", "updated op");
}

#[test]
fn should_update_mytracelight_op_and_name_based_on_fields() {
    let transport = shared::init_mytracelight(1.0);
    let _subscriber = tracing_subscriber::registry()
        .with(SpanLayer::new().with_filter(LevelFilter::INFO))
        .set_default();

    for f in [test_fun_record_on_creation, test_fun_record_later] {
        f();

        let data = transport.fetch_and_clear_envelopes();
        assert_eq!(data.len(), 1);

        let transaction = data.first().expect("should have 1 transaction");
        let transaction = match transaction.items().next().unwrap() {
            mytracelight::protocol::EnvelopeItem::Transaction(transaction) => transaction,
            unexpected => panic!("Expected transaction, but got {unexpected:#?}"),
        };

        assert_eq!(transaction.name.as_deref().unwrap(), "updated name");
        let ctx = transaction.contexts.get("trace");
        match ctx {
            Some(mytracelight::protocol::Context::Trace(trace_ctx)) => {
                assert_eq!(trace_ctx.op, Some("updated op".to_owned()))
            }
            _ => panic!("expected trace context"),
        }
    }
}
