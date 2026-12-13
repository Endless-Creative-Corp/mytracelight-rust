//! The MyTraceLight Debug Images integration.
//!
//! The [`DebugImagesIntegration`] adds metadata about the loaded shared
//! libraries to MyTraceLight [`Event`]s.
//!
//! # Configuration
//!
//! The integration by default attaches this information to all [`Event`]s, but
//! a custom filter can be defined as well.
//!
//! ```rust
//! use mytracelight_core::Level;
//! let integration = mytracelight_debug_images::DebugImagesIntegration::new()
//!     .filter(|event| event.level >= Level::Warning);
//! ```
//!
//! [`Event`]: mytracelight_core::protocol::Event

#![doc(html_favicon_url = "https://mytracelight-brand.storage.googleapis.com/favicon.ico")]
#![doc(html_logo_url = "https://mytracelight-brand.storage.googleapis.com/mytracelight-glyph-black.png")]
#![deny(unsafe_code)]

mod images;
mod integration;

pub use images::debug_images;
pub use integration::DebugImagesIntegration;
