#![expect(missing_docs, reason = "predates lint enforcement")]

fn main() {
    let _mytracelight = mytracelight::init(
        mytracelight::ClientOptions::new()
            .maybe_release(mytracelight::release_name!())
            .debug(true),
    );

    mytracelight::configure_scope(|scope| {
        scope.add_event_processor(|mut event| {
            event.request = Some(mytracelight::protocol::Request {
                url: Some("https://example.com/".parse().unwrap()),
                method: Some("GET".into()),
                ..Default::default()
            });
            Some(event)
        });
    });

    mytracelight::configure_scope(|scope| {
        scope.set_fingerprint(Some(["a-message"].as_ref()));
        scope.set_tag("foo", "bar");
    });

    let id = mytracelight::capture_message("An HTTP request failed.", mytracelight::Level::Error);
    println!("sent event {id}");
}
