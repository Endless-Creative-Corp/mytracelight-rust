//! Adds support for automatic Breadcrumb, Event, and Log capturing from `log` records.
//!
//! The `log` crate is supported in three ways:
//! - Records can be captured as MyTraceLight events. These are grouped and show up in the MyTraceLight
//!   [issues](https://docs.mytracelight.my.id/product/issues/) page, representing high severity issues to be
//!   acted upon.
//! - Records can be captured as [breadcrumbs](https://docs.mytracelight.my.id/product/issues/issue-details/breadcrumbs/).
//!   Breadcrumbs create a trail of what happened prior to an event, and are therefore sent only when
//!   an event is captured, either manually through e.g. `mytracelight::capture_message` or through integrations
//!   (e.g. the panic integration is enabled (default) and a panic happens).
//! - Records can be captured as traditional [logs](https://docs.mytracelight.my.id/product/explore/logs/)
//!   Logs can be viewed and queried in the Logs explorer.
//!
//! By default anything at or above `Info` is recorded as a breadcrumb and
//! anything at or above `Error` is captured as error event.
//! Additionally, if the `mytracelight` crate is used with the `logs` feature flag, anything at or above `Info`
//! is captured as a [Structured Log](https://docs.mytracelight.my.id/product/explore/logs/).
//!
//! # Examples
//!
//! ```
//! let mut log_builder = pretty_env_logger::formatted_builder();
//! log_builder.parse_filters("info");
//! let logger = mytracelight_log::MyTraceLightLogger::with_dest(log_builder.build());
//!
//! log::set_boxed_logger(Box::new(logger)).unwrap();
//! log::set_max_level(log::LevelFilter::Info);
//!
//! let _mytracelight = mytracelight::init(());
//!
//! log::info!("Generates a breadcrumb");
//! log::error!("Generates an event");
//! ```
//!
//! Or one might also set an explicit filter, to customize how to treat log
//! records:
//!
//! ```
//! use mytracelight_log::LogFilter;
//!
//! let logger = mytracelight_log::MyTraceLightLogger::new().filter(|md| match md.level() {
//!     log::Level::Error => LogFilter::Event,
//!     _ => LogFilter::Ignore,
//! });
//! ```
//!
//! # Sending multiple items to MyTraceLight
//!
//! To map a log record to multiple items in MyTraceLight, you can combine multiple log filters
//! using the bitwise or operator:
//!
//! ```
//! use mytracelight_log::LogFilter;
//!
//! let logger = mytracelight_log::MyTraceLightLogger::new().filter(|md| match md.level() {
//!     log::Level::Error => LogFilter::Event,
//!     log::Level::Warn => LogFilter::Breadcrumb | LogFilter::Log,
//!     _ => LogFilter::Ignore,
//! });
//! ```
//!
//! If you're using a custom record mapper instead of a filter, you can return a `Vec<RecordMapping>`
//! from your mapper function to send multiple items to MyTraceLight from a single log record:
//!
//! ```
//! use mytracelight_log::{RecordMapping, MyTraceLightLogger, event_from_record, breadcrumb_from_record};
//!
//! let logger = MyTraceLightLogger::new().mapper(|record| {
//!     match record.level() {
//!         log::Level::Error => {
//!             // Send both an event and a breadcrumb for errors
//!             vec![
//!                 RecordMapping::Event(event_from_record(record).into()),
//!                 RecordMapping::Breadcrumb(breadcrumb_from_record(record)),
//!             ]
//!         }
//!         log::Level::Warn => RecordMapping::Breadcrumb(breadcrumb_from_record(record)).into(),
//!         _ => RecordMapping::Ignore.into(),
//!     }
//! });
//! ```

#![doc(html_favicon_url = "https://mytracelight-brand.storage.googleapis.com/favicon.ico")]
#![doc(html_logo_url = "https://mytracelight-brand.storage.googleapis.com/mytracelight-glyph-black.png")]

mod converters;
mod logger;

pub use converters::*;
pub use logger::*;
