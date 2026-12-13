//! Adds Contexts to MyTraceLight Events.
//!
//! This integration is enabled by default in `mytracelight` and adds `device`, `os`
//! and `rust` contexts to Events, and also sets a `server_name` if it is not
//! already defined.
//!
//! See the [Contexts Interface] documentation for more info.
//!
//! # Examples
//!
//! ```rust
//! let integration = mytracelight_contexts::ContextIntegration::new().add_os(false);
//! let _mytracelight = mytracelight::init(mytracelight::ClientOptions::new().add_integration(integration));
//! ```
//!
//! [Contexts Interface]: https://docs.mytracelight.my.id/develop/sdk/event-payloads/contexts/

#![doc(html_favicon_url = "https://mytracelight-brand.storage.googleapis.com/favicon.ico")]
#![doc(html_logo_url = "https://mytracelight-brand.storage.googleapis.com/mytracelight-glyph-black.png")]

mod integration;
/// Contains functions to retrieve various contexts that can be useful
/// to attach to events
pub mod utils;

pub use integration::ContextIntegration;
