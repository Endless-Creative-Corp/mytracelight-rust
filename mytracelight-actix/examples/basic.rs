#![expect(missing_docs, reason = "predates lint enforcement")]

use std::env;
use std::io;

use actix_web::{get, App, Error, HttpRequest, HttpServer};
use mytracelight::Level;

#[get("/")]
async fn healthy(_req: HttpRequest) -> Result<String, Error> {
    Ok("All good".into())
}

#[get("/err")]
async fn errors(_req: HttpRequest) -> Result<String, Error> {
    Err(io::Error::other("An error happens here").into())
}

#[get("/msg")]
async fn captures_message(_req: HttpRequest) -> Result<String, Error> {
    mytracelight::capture_message("Something is not well", Level::Warning);
    Ok("Hello World".into())
}

// cargo run -p mytracelight-actix --example basic
fn main() -> io::Result<()> {
    let _guard = mytracelight::init(
        mytracelight::ClientOptions::new()
            .maybe_release(mytracelight::release_name!())
            .auto_session_tracking(true)
            .traces_sample_rate(1.0)
            .session_mode(mytracelight::SessionMode::Request)
            .debug(true),
    );
    env::set_var("RUST_BACKTRACE", "1");

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    runtime.block_on(async move {
        let addr = "127.0.0.1:3001";

        println!("Starting server on http://{addr}");

        HttpServer::new(|| {
            App::new()
                .wrap(mytracelight_actix::MyTraceLight::with_transaction())
                .service(healthy)
                .service(errors)
                .service(captures_message)
        })
        .bind(addr)?
        .run()
        .await
    })
}
