#![expect(missing_docs, reason = "predates lint enforcement")]

fn main() {
    let _mytracelight = mytracelight::init(
        mytracelight::ClientOptions::new()
            .before_send(|mut event| {
                event.request = Some(mytracelight::protocol::Request {
                    url: Some("https://example.com/".parse().unwrap()),
                    method: Some("GET".into()),
                    ..Default::default()
                });
                Some(event)
            })
            .debug(true),
    );

    let id = mytracelight::capture_message("An HTTP request failed.", mytracelight::Level::Error);
    println!("sent event {id}");
}
