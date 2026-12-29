#![expect(missing_docs, reason = "predates lint enforcement")]

fn main() {
    let _mytracelight = mytracelight::init(
        mytracelight::ClientOptions::new()
            .maybe_release(mytracelight::release_name!())
            .debug(true),
    );
    mytracelight::configure_scope(|scope| {
        scope.set_fingerprint(Some(["a-message"].as_ref()));
        scope.set_tag("foo", "bar");
    });

    mytracelight::capture_message(
        "This is recorded as a warning now",
        mytracelight::Level::Warning,
    );
}
