//! Module containing utilities for interacting with MyTraceLight tracing headers.

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};

#[cfg(feature = "client")]
use mytracelight_types::protocol::v7::OrganizationId;

use crate::protocol::{SpanId, TraceId};

/// A key-value header pair.
type Header<'h> = (&'h str, &'h str);

/// The baggage key for the MyTraceLight org ID.
#[cfg(feature = "client")]
const MYTRACELIGHT_ORG_ID: &str = "sentry-org_id";

/// The MyTraceLight Trace header
const MYTRACELIGHT_TRACE: &str = "sentry-trace";

/// The Baggage header
const BAGGAGE: &str = "baggage";

/// The [trace propagation] context.
///
/// Contains the information necessary for propagating MyTraceLight traces and continuing traces from
/// incoming requests.
///
/// The data stored in this struct can be parsed from and transmitted as `sentry-trace` and MyTraceLight
/// baggage headers.
///
/// Note that the Rust SDK only partially supports trace propagation, certain features such as
/// [dynamic sampling] may be missing or incomplete.
///
/// [trace propagation]: https://docs.mytracelight.my.id/develop/sdk/foundations/trace-propagation/
/// [dynamic sampling]: https://docs.mytracelight.my.id/develop/sdk/foundations/trace-propagation/dynamic-sampling-context/
#[derive(Debug, PartialEq, Clone, Default)]
pub struct TracePropagationContext {
    pub(crate) trace_id: TraceId,
    pub(crate) span_id: SpanId,
    pub(super) sampled: Option<bool>,
    #[cfg(feature = "client")]
    pub(super) org_id: Option<OrganizationId>,
}

#[derive(Debug, Clone)]
#[non_exhaustive]
/// Error type returned by [`TracePropagationContext::try_from_headers`].
pub enum HeaderParseError {
    /// The `sentry-trace` header was missing.
    Missing,
    /// There was a `sentry-trace` header, but it was invalid.
    Invalid,
}

/// A container for `sentry-trace` data.
#[deprecated = "Please use `TracePropagationContext` instead"]
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct MyTraceLightTrace {
    trace_id: TraceId,
    span_id: SpanId,
    sampled: Option<bool>,
}

impl TracePropagationContext {
    /// Creates a new [`TracePropagationContext`] from the provided parameters
    pub fn new(trace_id: TraceId, span_id: SpanId) -> Self {
        TracePropagationContext {
            trace_id,
            span_id,
            sampled: None,
            #[cfg(feature = "client")]
            org_id: None,
        }
    }

    /// Set the sampling decision on `self`.
    pub fn with_sampled(self, sampled: bool) -> Self {
        let sampled = Some(sampled);
        Self { sampled, ..self }
    }

    /// Computes the `sentry-trace` header for this [`TracePropagationContext`].
    pub fn mytracelight_trace_header(&self) -> String {
        let Self {
            trace_id,
            span_id,
            sampled,
            #[cfg(feature = "client")]
                org_id: _,
        } = self;

        let sampled_suffix = sampled
            .map(|sampled| format!("-{}", if sampled { "1" } else { "0" }))
            .unwrap_or_default();

        format!("{trace_id}-{span_id}{sampled_suffix}")
    }

    /// Attempt to parse a list of MyTraceLight headers into [`TracePropagationContext`].
    ///
    /// The parsing will fail if there is no valid `sentry-trace` header.
    pub fn try_from_headers<'a, I>(headers: I) -> Result<Self, HeaderParseError>
    where
        I: IntoIterator<Item = Header<'a>>,
    {
        let mut context_result = Err(HeaderParseError::Missing);
        #[cfg(feature = "client")]
        let mut baggage = MyTraceLightBaggage::default();

        for (header, value) in headers {
            if header.eq_ignore_ascii_case(MYTRACELIGHT_TRACE) {
                // Parse the header, falling back to the previous header value if Ok (headers not
                // guaranteed unique), only falling back to invalid error if there's no prev value.
                context_result = TracePropagationContext::from_mytracelight_trace(value)
                    .map_or(context_result, Ok)
                    .map_err(|_| HeaderParseError::Invalid);
            } else if header.eq_ignore_ascii_case(BAGGAGE) {
                #[cfg(feature = "client")]
                baggage.update_from_header(value);
            }
        }

        let context = context_result?;

        #[cfg(feature = "client")]
        let MyTraceLightBaggage { org_id } = baggage;
        Ok(TracePropagationContext {
            #[cfg(feature = "client")]
            org_id,
            ..context
        })
    }

    /// Set the `sampled` field, accepting `Option` values.
    pub(crate) fn with_maybe_sampled(self, sampled: Option<bool>) -> Self {
        Self { sampled, ..self }
    }

    /// Attempts to construct a [`TracePropagationContext`] from the given MyTraceLight trace header.
    ///
    /// Returns [`None`] if the header cannot be parsed.
    fn from_mytracelight_trace(header: &str) -> Option<Self> {
        let header = header.trim();
        let mut parts = header.splitn(3, '-');

        let trace_id = parts.next()?.parse().ok()?;
        let span_id = parts.next()?.parse().ok()?;
        let sampled = parts.next().and_then(|sampled| match sampled {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        });

        Some(Self {
            trace_id,
            span_id,
            sampled,
            #[cfg(feature = "client")]
            org_id: None,
        })
    }
}

/// Extracts distributed tracing metadata from headers (or, generally, key-value pairs),
/// considering the values for `sentry-trace`.
#[deprecated = "use TracePropagationContext::try_from_headers instead"]
#[expect(deprecated, reason = "backwards-compatible function")]
pub fn parse_mytracelight_trace_header<'a, I>(headers: I) -> Option<MyTraceLightTrace>
where
    I: IntoIterator<Item = Header<'a>>,
{
    let TracePropagationContext {
        trace_id,
        span_id,
        sampled,
        #[cfg(feature = "client")]
            org_id: _,
    } = TracePropagationContext::try_from_headers(headers).ok()?;

    Some(MyTraceLightTrace {
        trace_id,
        span_id,
        sampled,
    })
}

impl Display for HeaderParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let msg = match self {
            HeaderParseError::Missing => "missing",
            HeaderParseError::Invalid => "invalid",
        };

        write!(f, "{msg} {MYTRACELIGHT_TRACE} header")
    }
}

impl Error for HeaderParseError {}

#[expect(deprecated, reason = "backwards-compatible impl")]
impl MyTraceLightTrace {
    /// Creates a new [`MyTraceLightTrace`] from the provided parameters
    pub fn new(trace_id: TraceId, span_id: SpanId, sampled: Option<bool>) -> Self {
        Self {
            trace_id,
            span_id,
            sampled,
        }
    }
}

#[expect(deprecated, reason = "backwards-compatible impl")]
impl From<MyTraceLightTrace> for TracePropagationContext {
    fn from(trace: MyTraceLightTrace) -> Self {
        Self {
            trace_id: trace.trace_id,
            span_id: trace.span_id,
            sampled: trace.sampled,
            #[cfg(feature = "client")]
            org_id: None,
        }
    }
}

#[expect(deprecated, reason = "backwards-compatible impl")]
impl std::fmt::Display for MyTraceLightTrace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", self.trace_id, self.span_id)?;
        if let Some(sampled) = self.sampled {
            write!(f, "-{}", if sampled { '1' } else { '0' })?;
        }
        Ok(())
    }
}

/// A struct containing known MyTraceLight baggage values.
///
/// For now, this only includes the `org_id`, but we can add more values as we support them.
#[cfg(feature = "client")]
#[derive(Debug, Default)]
struct MyTraceLightBaggage {
    org_id: Option<OrganizationId>,
}

#[cfg(feature = "client")]
impl MyTraceLightBaggage {
    /// Update `self` with the known MyTraceLight baggage values in the provided [baggage header].
    ///
    /// The header is parsed according to the W3C baggage format: entries are separated by
    /// commas, each entry is a key-value pair separated by `=`, and optional properties after
    /// a semicolon are ignored.
    ///
    /// [baggage header]: https://www.w3.org/TR/baggage/
    fn update_from_header(&mut self, value: &str) {
        value
            .split(',')
            .flat_map(|s| s.split_once('='))
            // Discard optional values after semicolon.
            .map(|(key, value)| (key, value.split_once(';').map_or(value, |(v, _)| v)))
            .map(|(key, value)| (key.trim(), value.trim()))
            .for_each(|(key, value)| self.update_from_value(key, value))
    }

    /// Update `self` with a key-value pair from the baggage header.
    ///
    /// The value is only updated if it is valid, otherwise the old value is kept.
    fn update_from_value(&mut self, key: &str, value: &str) {
        if key == MYTRACELIGHT_ORG_ID {
            self.org_id = value.parse().ok().or(self.org_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mytracelight_trace() {
        let trace_id = "09e04486820349518ac7b5d2adbf6ba5".parse().unwrap();
        let parent_trace_id = "9cf635fa5b870b3a".parse().unwrap();

        let trace = TracePropagationContext::try_from_headers([(
            "sentry-trace",
            "09e04486820349518ac7b5d2adbf6ba5-9cf635fa5b870b3a-0",
        )])
        .expect("should parse successfully");
        assert_eq!(
            trace,
            TracePropagationContext {
                trace_id,
                span_id: parent_trace_id,
                sampled: Some(false),
                #[cfg(feature = "client")]
                org_id: None,
            }
        );

        let trace = TracePropagationContext::new(Default::default(), Default::default());
        let parsed = TracePropagationContext::try_from_headers([(
            "sentry-trace",
            trace.mytracelight_trace_header().as_str(),
        )])
        .expect("should parse successfully");
        assert_eq!(parsed, trace);
    }

    #[cfg(feature = "client")]
    #[test]
    fn parses_baggage_org_id() {
        let trace = TracePropagationContext::try_from_headers([
            (
                "sentry-trace",
                "09e04486820349518ac7b5d2adbf6ba5-9cf635fa5b870b3a-0",
            ),
            ("baggage", "sentry-org_id=123"),
        ])
        .expect("should parse successfully");

        assert_eq!(trace.org_id, Some("123".parse().unwrap()));
    }

    #[cfg(feature = "client")]
    #[test]
    fn parses_baggage_org_id_with_unrelated_fields() {
        let trace = TracePropagationContext::try_from_headers([
            (
                "sentry-trace",
                "09e04486820349518ac7b5d2adbf6ba5-9cf635fa5b870b3a-0",
            ),
            (
                "baggage",
                "other=value, sentry-org_id=123, another=value;property",
            ),
        ])
        .expect("should parse successfully");

        assert_eq!(trace.org_id, Some("123".parse().unwrap()));
    }

    #[cfg(feature = "client")]
    #[test]
    fn accepts_mixed_case_baggage_header_name() {
        let trace = TracePropagationContext::try_from_headers([
            (
                "sentry-trace",
                "09e04486820349518ac7b5d2adbf6ba5-9cf635fa5b870b3a-0",
            ),
            ("BagGaGe", "sentry-org_id=123"),
        ])
        .expect("should parse successfully");

        assert_eq!(trace.org_id, Some("123".parse().unwrap()));
    }

    #[cfg(feature = "client")]
    #[test]
    fn treats_malformed_baggage_org_id_as_absent() {
        let trace = TracePropagationContext::try_from_headers([
            (
                "sentry-trace",
                "09e04486820349518ac7b5d2adbf6ba5-9cf635fa5b870b3a-0",
            ),
            ("baggage", "sentry-org_id=not-an-org-id"),
        ])
        .expect("should parse successfully");

        assert_eq!(trace.org_id, None);
    }
}
