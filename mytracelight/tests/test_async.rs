#![expect(missing_docs, reason = "predates lint enforcement")]

// Regression test: the transport must work inside and next to other runtimes.
#[tokio::test]
async fn test_nested_async_runtimes() {
    let _guard = mytracelight::init("https://public@example.com/42");
}
