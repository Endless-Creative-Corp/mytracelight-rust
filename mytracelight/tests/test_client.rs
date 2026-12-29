#![expect(missing_docs, reason = "predates lint enforcement")]
#![cfg(feature = "test")]

use std::panic;
use std::sync::Arc;

#[test]
fn test_into_client() {
    let c: mytracelight::Client =
        mytracelight::Client::from_config("https://public@example.com/42%21");
    {
        let dsn = c.dsn().unwrap();
        assert_eq!(dsn.public_key(), "public");
        assert_eq!(dsn.host(), "example.com");
        assert_eq!(dsn.scheme(), mytracelight::types::Scheme::Https);
        assert_eq!(dsn.project_id().value(), "42%21");
    }

    let c: mytracelight::Client = mytracelight::Client::from_config((
        "https://public@example.com/42%21",
        mytracelight::ClientOptions::new()
            .release("foo@1.0")
            .traces_sampler(|ctx| if ctx.name().is_empty() { 0.0 } else { 1.0 }),
    ));
    {
        let dsn = c.dsn().unwrap();
        assert_eq!(dsn.public_key(), "public");
        assert_eq!(dsn.host(), "example.com");
        assert_eq!(dsn.scheme(), mytracelight::types::Scheme::Https);
        assert_eq!(dsn.project_id().value(), "42%21");
        assert_eq!(&c.options().release.as_ref().unwrap(), &"foo@1.0");
    }

    assert!(mytracelight::Client::from_config(())
        .options()
        .dsn
        .is_none());
}

#[test]
fn test_unwind_safe() {
    let transport = mytracelight::test::TestTransport::new();
    let options = mytracelight::ClientOptions::new()
        .dsn("https://public@example.com/1")
        .transport(transport.clone());

    let client: Arc<mytracelight::Client> = Arc::new(options.into());

    panic::catch_unwind(|| {
        mytracelight::Hub::current().bind_client(Some(client));
        mytracelight::capture_message("Hello World!", mytracelight::Level::Warning);
    })
    .unwrap();

    mytracelight::Hub::current().bind_client(None);

    let events = transport.fetch_and_clear_events();

    assert_eq!(events.len(), 1);
}

#[test]
fn test_concurrent_init() {
    let _guard = mytracelight::init(mytracelight::ClientOptions::new());

    std::thread::spawn(|| {
        let _guard = mytracelight::init(mytracelight::ClientOptions::new());
    })
    .join()
    .unwrap();
}

#[test]
fn test_invalid_proxy() {
    let _guard = mytracelight::init(mytracelight::ClientOptions::new().https_proxy(""));
}
