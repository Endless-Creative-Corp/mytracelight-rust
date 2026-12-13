use mytracelight::{ClientOptions, Hub};
use mytracelight_core::test::TestTransport;

use std::sync::Arc;

pub fn init_mytracelight(traces_sample_rate: f32) -> Arc<TestTransport> {
    let transport = TestTransport::new();
    let options = ClientOptions::new()
        .dsn("https://test@mytracelight-opentelemetry.com/test")
        .transport(transport.clone())
        .sample_rate(1.0)
        .traces_sample_rate(traces_sample_rate);
    Hub::current().bind_client(Some(Arc::new(options.into())));
    transport
}
