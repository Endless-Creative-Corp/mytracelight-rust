#![expect(missing_docs, reason = "predates lint enforcement")]

fn main() {
    let _mytracelight = mytracelight::init(
        mytracelight::ClientOptions::new()
            .maybe_release(mytracelight::release_name!())
            .debug(true),
    );

    mytracelight::with_scope(
        |scope| {
            scope.set_level(Some(mytracelight::Level::Warning));
            scope.set_fingerprint(Some(["a-message"].as_ref()));
            scope.set_tag("foo", "bar");
        },
        || {
            panic!("Shit's on fire yo. 🔥 🚒");
        },
    );
}
