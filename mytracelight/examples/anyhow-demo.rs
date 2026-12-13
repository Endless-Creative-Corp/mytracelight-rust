#![expect(missing_docs, reason = "predates lint enforcement")]

fn execute() -> anyhow::Result<usize> {
    let parsed = "NaN".parse()?;
    Ok(parsed)
}

fn main() {
    let _mytracelight = mytracelight::init(
        mytracelight::ClientOptions::new()
            .maybe_release(mytracelight::release_name!())
            .debug(true),
    );

    if let Err(err) = execute() {
        println!("error: {err}");
        mytracelight_anyhow::capture_anyhow(&err);
    }
}
