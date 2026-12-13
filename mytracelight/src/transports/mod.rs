//! The provided transports.
//!
//! This module exposes all transports that are compiled into the mytracelight
//! library.  The `reqwest`, `curl`, and `ureq` features turn on these transports.

use mytracelight_core::TransportOptions;

use crate::{Transport, TransportFactory};
#[cfg(all(mytracelight_any_http_transport, not(mytracelight_embedded_svc_http)))]
use std::num::NonZeroUsize;
use std::sync::Arc;

#[cfg(feature = "httpdate")]
mod ratelimit;
#[cfg(feature = "httpdate")]
pub use self::ratelimit::{RateLimiter, RateLimitingCategory};

#[cfg(any(feature = "curl", feature = "ureq"))]
mod thread;
#[cfg(any(feature = "curl", feature = "ureq"))]
pub use self::thread::{
    TransportThread as StdTransportThread, TransportThreadOptions as StdTransportThreadOptions,
};

#[cfg(feature = "reqwest")]
mod tokio_thread;
#[cfg(feature = "reqwest")]
pub use self::tokio_thread::{
    TransportThread as TokioTransportThread, TransportThreadOptions as TokioTransportThreadOptions,
};

#[cfg(feature = "reqwest")]
mod reqwest;
#[cfg(feature = "reqwest")]
pub use self::reqwest::{ReqwestHttpTransport, ReqwestHttpTransportOptions};

#[cfg(mytracelight_embedded_svc_http)]
mod embedded_svc_http;
#[cfg(mytracelight_embedded_svc_http)]
pub use self::embedded_svc_http::{EmbeddedSVCHttpTransport, EmbeddedSVCHttpTransportOptions};

#[cfg(feature = "curl")]
mod curl;
#[cfg(feature = "curl")]
pub use self::curl::{CurlHttpTransport, CurlHttpTransportOptions};

#[cfg(feature = "ureq")]
mod ureq;
#[cfg(feature = "ureq")]
pub use self::ureq::{UreqHttpTransport, UreqHttpTransportOptions};

#[cfg(mytracelight_any_http_transport)]
pub(crate) const HTTP_PAYLOAD_TOO_LARGE: u16 = 413;

#[cfg(mytracelight_any_http_transport)]
pub(crate) const HTTP_PAYLOAD_TOO_LARGE_MESSAGE: &str =
    "Envelope was discarded due to size limits (HTTP 413).";

/// The default transport channel capacity.
#[cfg(all(mytracelight_any_http_transport, not(mytracelight_embedded_svc_http)))]
pub(crate) const DEFAULT_CHANNEL_CAPACITY: NonZeroUsize = NonZeroUsize::new(30).unwrap();

#[cfg(feature = "reqwest")]
type DefaultTransport = ReqwestHttpTransport;

#[cfg(all(
    feature = "curl",
    not(mytracelight_embedded_svc_http),
    not(feature = "reqwest"),
    not(feature = "ureq")
))]
type DefaultTransport = CurlHttpTransport;

#[cfg(all(
    feature = "ureq",
    not(mytracelight_embedded_svc_http),
    not(feature = "reqwest"),
    not(feature = "curl"),
))]
type DefaultTransport = UreqHttpTransport;

#[cfg(all(
    mytracelight_embedded_svc_http,
    not(feature = "reqwest"),
    not(feature = "curl"),
    not(feature = "ureq")
))]
type DefaultTransport = EmbeddedSVCHttpTransport;

/// The default http transport.
#[cfg(mytracelight_any_http_transport)]
pub type HttpTransport = DefaultTransport;

/// Creates the default HTTP transport.
///
/// This is the default value for `transport` on the client options.  It
/// creates a `HttpTransport`.  If no http transport was compiled into the
/// library it will panic on transport creation.
#[derive(Clone)]
pub struct DefaultTransportFactory;

impl TransportFactory for DefaultTransportFactory {
    fn create_transport_with_options(&self, options: TransportOptions) -> Arc<dyn Transport> {
        #[cfg(mytracelight_any_http_transport)]
        {
            Arc::new(HttpTransport::with_options(options.into()))
        }
        #[cfg(not(mytracelight_any_http_transport))]
        {
            let _ = options;
            panic!("mytracelight crate was compiled without transport")
        }
    }
}
