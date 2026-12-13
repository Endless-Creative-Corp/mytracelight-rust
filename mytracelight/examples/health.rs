#![expect(missing_docs, reason = "predates lint enforcement")]

fn main() {
    let _mytracelight = mytracelight::init(
        mytracelight::ClientOptions::new()
            // release health requires a release to be set
            .maybe_release(mytracelight::release_name!())
            .debug(true)
            // session tracking is enabled by default, but we want to explicitly
            // create the session
            .auto_session_tracking(false),
    );

    let handle = std::thread::spawn(|| {
        // this session will be set to crashed
        mytracelight::start_session();
        std::thread::sleep(std::time::Duration::from_secs(3));
        panic!("oh no!");
    });

    mytracelight::start_session();

    mytracelight::capture_message(
        "anything with a level >= Error will increase the error count",
        mytracelight::Level::Error,
    );

    // or any error that has an explicit exception attached
    let err = "NaN".parse::<usize>().unwrap_err();
    mytracelight::capture_error(&err);

    std::thread::sleep(std::time::Duration::from_secs(2));

    // this session will have an error count of 2, but otherwise have
    // a clean exit.
    mytracelight::end_session();

    handle.join().ok();
}
