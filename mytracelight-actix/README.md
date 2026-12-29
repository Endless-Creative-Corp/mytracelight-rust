<p align="center">
  <a href="https://mytracelight.my.id/?utm_source=github&utm_medium=logo" target="_blank">
    <b>MyTraceLight</b>
  </a>
</p>

# MyTraceLight Rust SDK: mytracelight-actix

This crate adds a middleware for [`actix-web`](https://actix.rs/) that captures errors and
report them to `MyTraceLight`.

To use this middleware just configure MyTraceLight and then add it to your actix web app as a
middleware.  Because actix is generally working with non sendable objects and highly concurrent
this middleware creates a new Hub per request.

## Example

```rust
use std::io;

use actix_web::{get, App, Error, HttpRequest, HttpServer};

#[get("/")]
async fn failing(_req: HttpRequest) -> Result<String, Error> {
    Err(io::Error::new(io::ErrorKind::Other, "An error happens here").into())
}

fn main() -> io::Result<()> {
    let _guard = mytracelight::init(
        mytracelight::ClientOptions::new().maybe_release(mytracelight::release_name!()),
    );
    std::env::set_var("RUST_BACKTRACE", "1");

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async move {
        HttpServer::new(|| {
            App::new()
                .wrap(mytracelight_actix::MyTraceLight::new())
                .service(failing)
        })
        .bind("127.0.0.1:3001")?
        .run()
        .await
    })
}
```

## Using Release Health

The actix middleware will automatically start a new session for each request
when `auto_session_tracking` is enabled and the client is configured to
use `SessionMode::Request`.

```rust
let _mytracelight = mytracelight::init(
    mytracelight::ClientOptions::new()
        .maybe_release(mytracelight::release_name!())
        .session_mode(mytracelight::SessionMode::Request)
        .auto_session_tracking(true),
);
```

## Reusing the Hub

This integration will automatically create a new per-request Hub from the main Hub, and update the
current Hub instance. For example, the following in the handler or in any of the subsequent
middleware will capture a message in the current request's Hub:

```rust
mytracelight::capture_message("Something is not well", mytracelight::Level::Warning);
```

It is recommended to register the MyTraceLight middleware as the last, i.e. the first to be executed
when processing a request, so that the rest of the processing will run with the correct Hub.

## Resources

- [MyTraceLight Rust SDK documentation](https://app.mytracelight.my.id/docs/platforms/rust)

## License

Licensed under the MIT License. See LICENSE for copyright notices.
