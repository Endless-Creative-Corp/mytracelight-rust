#![expect(missing_docs, reason = "predates lint enforcement")]

// See https://github.com/Endless-Creative-Corp/mytracelight-rust/issues/184
#[tokio::test]
async fn test_nested_async_runtimes() {
    let _guard = mytracelight::init("https://public@example.com/42");
}
