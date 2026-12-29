//! This crate provides support for logging events and errors / panics to the
//! [MyTraceLight] error logging service. It integrates with the standard panic
//! system in Rust as well as a few popular error handling setups.
//!
//! [MyTraceLight]: https://mytracelight.my.id/
//!
//! # Quickstart
//!
//! The most convenient way to use this library is via the [`mytracelight::init`] function,
//! which starts a mytracelight client with a default set of integrations, and binds
//! it to the current [`Hub`]. More Information on how to use MyTraceLight in parallel,
//! concurrent and async scenarios can be found on the [`Hub`] docs as well.
//!
//! The [`mytracelight::init`] function returns a guard that when dropped will flush Events that were not
//! yet sent to the mytracelight service. It has a two second deadline for this so shutdown of
//! applications might slightly delay as a result of this. Keep the guard around or sending events
//! will not work.
//!
//! ```rust
//! let _guard = mytracelight::init("https://key@mytracelight.my.id/42");
//! mytracelight::capture_message("Hello World!", mytracelight::Level::Info);
//! // when the guard goes out of scope here, the client will wait up to two
//! // seconds to send remaining events to the service.
//! ```
//!
//! More complex examples on how to use mytracelight can also be found in [examples]. Extended instructions
//! may also be found on [MyTraceLight itself].
//!
//! [`mytracelight::init`]: fn.init.html
//! [`Hub`]: struct.Hub.html
//! [examples]: https://github.com/Endless-Creative-Corp/mytracelight-rust/tree/main/mytracelight/examples
//! [MyTraceLight itself]: https://docs.mytracelight.my.id/platforms/rust
//!
//! # Integrations
//!
//! What makes this crate useful are its various integrations. Some of them are enabled by
//! default; See [Features]. Uncommon integrations or integrations for deprecated parts of
//! the ecosystem require a feature flag. For available integrations and how to use them, see
//! [integrations] and [apply_defaults].
//!
//! [Features]: #features
//! [integrations]: integrations/index.html
//! [apply_defaults]: fn.apply_defaults.html
//!
//! # Minimal API
//!
//! This crate comes fully-featured. If the goal is to instrument libraries for usage
//! with mytracelight, or to extend mytracelight with a custom [`Integration`] or a [`Transport`],
//! one should use the [`mytracelight-core`] crate instead.
//!
//! [`Integration`]: trait.Integration.html
//! [`Transport`]: trait.Transport.html
//! [`mytracelight-core`]: https://crates.io/crates/mytracelight-core
//!
//!
//! # Features
//!
//! Additional functionality and integrations are enabled via feature flags. Some features require
//! extra setup to function properly.
//!
//! | Feature           | Default | Is Integration | Deprecated | Additional notes                                                                         |
//! | --------------    | ------- | -------------- | ---------- | ---------------------------------------------------------------------------------------- |
//! | `backtrace`       | ✅      | 🔌             |            |                                                                                          |
//! | `contexts`        | ✅      | 🔌             |            |                                                                                          |
//! | `panic`           | ✅      | 🔌             |            |                                                                                          |
//! | `transport`       | ✅      |                |            |                                                                                          |
//! | `anyhow`          |         | 🔌             |            |                                                                                          |
//! | `test`            |         |                |            |                                                                                          |
//! | `logs`            | ✅      |                |            | Enables structured log capture APIs.                                                     |
//! | `metrics`         | ✅      |                |            | Enables metrics capture APIs.                                                            |
//! | `debug-images`    | ✅      | 🔌             |            |                                                                                          |
//! | `log`             |         | 🔌             |            | Requires extra setup; See [`mytracelight-log`]'s documentation.                                |
//! | `minidump`        |         | 🔌             |            | Linux, macOS and Windows only. See [`mytracelight-minidump`]'s documentation.                  |
//! | `slog`            |         | 🔌             |            | Requires extra setup; See [`mytracelight-slog`]'s documentation.                               |
//! | `reqwest`         | ✅      |                |            |                                                                                          |
//! | `native-tls`      | ✅      |                |            | `reqwest` must be enabled.                                                               |
//! | `rustls`          |         |                |            | `reqwest` must be enabled. `native-tls` must be disabled via `default-features = false`. |
//! | `ureq`            |         |                |            | `ureq` transport support using `rustls` by default                                       |
//! | `ureq-native-tls` |         |                |            |                                                                                          |
//! | `curl`            |         |                |            |                                                                                          |
//! | `actix`           |         | 🔌             |            | Requires extra setup; See [`mytracelight-actix`]'s documentation.                              |
//! | `tower`           |         | 🔌             |            | Requires extra setup; See [`mytracelight-tower`]'s documentation.                              |
//! | `tracing`         |         | 🔌             |            | Requires extra setup; See [`mytracelight-tracing`]'s documentation.                            |
//! | `opentelemetry`   |         | 🔌             |            | Requires extra setup; See [`mytracelight-opentelemetry`]'s documentation.                      |
//!
//! [`mytracelight-log`]: https://crates.io/crates/mytracelight-log
//! [`mytracelight-minidump`]: https://crates.io/crates/mytracelight-minidump
//! [`mytracelight-slog`]: https://crates.io/crates/mytracelight-slog
//! [`mytracelight-actix`]: https://crates.io/crates/mytracelight-actix
//! [`mytracelight-tower`]: https://crates.io/crates/mytracelight-tower
//! [`mytracelight-tracing`]: https://crates.io/crates/mytracelight-tracing
//! [`mytracelight-opentelemetry`]: https://crates.io/crates/mytracelight-opentelemetry
//!
//! ## Default features
//! - `backtrace`: Enables backtrace support.
//! - `contexts`: Enables capturing device, OS, and Rust contexts.
//! - `panic`: Enables support for capturing panics.
//! - `transport`: Enables the default transport, which is currently `reqwest` with `native-tls`.
//! - `debug-images`: Enables capturing metadata about the loaded shared libraries.
//! - `logs`: Enables structured log capture APIs and support in the `log` and `tracing` integrations.
//! - `metrics`: Enables metric capture APIs.
//!
//! ## Debugging/Testing
//! - `anyhow`: Enables support for the `anyhow` crate.
//! - `test`: Enables testing support.
//!
//! ## Metrics
//! - `metrics`: Enables [`mytracelight::metrics`](crate::metrics) APIs for counters, gauges, and
//!   distributions.
//!
//! ## Logging
//! - `log`: Enables support for the `log` crate.
//! - `slog`: Enables support for the `slog` crate.
//!
//! ## Transports
//! - `reqwest`: **Default**. Enables the `reqwest` transport.
//! - `native-tls`: **Default**. Uses the `native-tls` crate. This only affects the `reqwest` transport.
//! - `rustls`: Enables `rustls` support for `reqwest`. Please note that `native-tls` is a default
//!   feature, and `default-features = false` must be set to completely disable building `native-tls`
//!   dependencies.
//! - `curl`: Enables the `curl` transport.
//! - `ureq`: Enables the `ureq` transport using `rustls`.
//! - `ureq-native-tls`: Enables the `ureq` transport using `native-tls`.
//!
//! ## Integrations
//! - `actix`: Enables support for the `actix-web` crate.
//! - `minidump`: Captures native crashes as minidumps. Linux, macOS and Windows only.
//! - `tower`: Enables support for the `tower` crate and those using it.
//! - `tracing`: Enables support for the `tracing` crate and those using it.
//! - `opentelemetry`: Enables support for the `opentelemetry` and `opentelemetry-sdk` crates.

#![doc(html_favicon_url = "https://mytracelight-brand.storage.googleapis.com/favicon.ico")]
#![doc(html_logo_url = "https://mytracelight-brand.storage.googleapis.com/mytracelight-glyph-black.png")]
// Only enables the `doc_cfg` feature when the `doc_cfg` configuration attribute
// is defined. Used to expose docs for feature-locked integrations, and other
// feature-gated documentation.
#![cfg_attr(doc_cfg, feature(doc_cfg))]

mod defaults;
mod init;
pub mod transports;

// re-export from core
#[doc(inline)]
pub use mytracelight_core::*;

// added public API
pub use crate::defaults::apply_defaults;
pub use crate::init::{init, ClientInitGuard};

/// Available MyTraceLight Integrations.
///
/// Integrations extend the functionality of the SDK for some common frameworks and
/// libraries. There are two different kinds of integrations:
/// - Event sources
/// - Event processors
///
/// Integrations which are **event sources** such as
/// [`mytracelight::integrations::anyhow`] typically provide one or more functions to
/// create new events. These integrations will have an extension trait which exposes
/// a new method on the [`Hub`].
///
/// Integrations which **process events** in some way usually implement the
/// [`Integration`] trait and need to be installed when mytracelight is initialised.
///
/// # Installing Integrations
///
/// Processing integrations which implement [`Integration`] need to be installed
/// when mytracelight is initialised. This can be accomplished by using
/// [`ClientOptions::add_integration()`].
///
/// For example, if one were to disable the default integrations (see below) but
/// still wanted to use [`mytracelight::integrations::debug_images`]:
///
/// ```
/// # #[cfg(feature = "debug-images")] {
/// use mytracelight::integrations::debug_images::DebugImagesIntegration;
/// use mytracelight::ClientOptions;
///
/// let options = ClientOptions::new()
///     .default_integrations(false)
///     .add_integration(DebugImagesIntegration::new());
/// let _guard = mytracelight::init(options);
/// # }
/// ```
///
/// # Default Integrations
///
/// The [`ClientOptions::default_integrations`] option is a boolean field that
/// when enabled will enable all of the default integrations via
/// [`apply_defaults()`] **before** any integrations provided by
/// [`ClientOptions::integrations`] are installed. Those interested in a list
/// of default integrations and how they are applied are advised to visit
/// [`apply_defaults()`]'s implementation.
///
/// [`mytracelight::integrations::anyhow`]: integrations::anyhow
/// [`Integration`]: crate::Integration
/// [`ClientOptions::add_integration()`]: crate::ClientOptions::add_integration
/// [`mytracelight::integrations::debug_images`]: integrations::debug_images
/// [`ClientOptions::default_integrations`]: crate::ClientOptions::default_integrations
/// [`apply_defaults()`]: ../fn.apply_defaults.html
pub mod integrations {
    #[cfg(feature = "actix")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "actix")))]
    #[doc(inline)]
    pub use mytracelight_actix as actix;
    #[cfg(feature = "anyhow")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "anyhow")))]
    #[doc(inline)]
    pub use mytracelight_anyhow as anyhow;
    #[cfg(feature = "backtrace")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "backtrace")))]
    #[doc(inline)]
    pub use mytracelight_backtrace as backtrace;
    #[cfg(feature = "contexts")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "contexts")))]
    #[doc(inline)]
    pub use mytracelight_contexts as contexts;
    #[cfg(feature = "debug-images")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "debug_images")))]
    #[doc(inline)]
    pub use mytracelight_debug_images as debug_images;
    #[cfg(feature = "log")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "log")))]
    #[doc(inline)]
    pub use mytracelight_log as log;
    #[cfg(all(
        feature = "minidump",
        any(target_os = "linux", target_os = "macos", target_os = "windows")
    ))]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "minidump")))]
    #[doc(inline)]
    pub use mytracelight_minidump as minidump;
    #[cfg(feature = "opentelemetry")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "opentelemetry")))]
    #[doc(inline)]
    pub use mytracelight_opentelemetry as opentelemetry;
    #[cfg(feature = "panic")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "panic")))]
    #[doc(inline)]
    pub use mytracelight_panic as panic;
    #[cfg(feature = "slog")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "slog")))]
    #[doc(inline)]
    pub use mytracelight_slog as slog;
    #[cfg(feature = "tower")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "tower")))]
    #[doc(inline)]
    pub use mytracelight_tower as tower;
    #[cfg(feature = "tracing")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "tracing")))]
    #[doc(inline)]
    pub use mytracelight_tracing as tracing;
}

#[doc(inline)]
pub use mytracelight_core::types::protocol::latest as protocol;
