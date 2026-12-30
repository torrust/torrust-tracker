//! `Announce` request for the HTTP tracker.
//!
//! Data structures and logic for parsing and building the `announce` request.
//! This type is used both for server-side parsing (via `TryFrom<Query>`) and
//! client-side construction (via `AnnounceBuilder` + `Display`).
use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;

use thiserror::Error;
use torrust_info_hash::InfoHash;
use torrust_peer_id::PeerId;

use crate::percent_encoding::{
    InfoHashDecodeError, MalformedPercentEncoding, PeerIdConversionError, check_percent_escapes, percent_decode_info_hash,
    percent_decode_peer_id, percent_encode_byte_array,
};
use crate::v1::echo::echo;
use crate::v1::query::{ParseQueryError, Query, RepeatedParamError};
use crate::v1::responses;

// Query param names
const INFO_HASH: &str = "info_hash";
const PEER_ID: &str = "peer_id";
const PORT: &str = "port";
const DOWNLOADED: &str = "downloaded";
const UPLOADED: &str = "uploaded";
const LEFT: &str = "left";
const EVENT: &str = "event";
const COMPACT: &str = "compact";
const NUMWANT: &str = "numwant";
const IP: &str = "ip";

/// The announce params the tracker reads, each with a single value.
///
/// An announce that repeats one of them is refused (see
/// [`ParseAnnounceQueryError::RepeatedParam`]). The parser checks the whole
/// set, in this order, before any extractor runs, so the first repeated name
/// of this list is the one an error names. The completeness test iterates this
/// same constant.
///
/// A new extractor must read a name that is in this set. A name read outside
/// it is still protected by [`Query::get_param`], but only if the extractor
/// propagates the error; no test catches an extractor that reads another key
/// and discards it, or that reads it with `get_param_vec`. Review is the guard.
const SCALAR_PARAMS: [&str; 10] = [
    INFO_HASH, PEER_ID, PORT, DOWNLOADED, UPLOADED, LEFT, EVENT, COMPACT, NUMWANT, IP,
];

// Intentionally protocol-local: this currently mirrors the UDP protocol
// `NumberOfBytes` concept and domain byte counters, but it is kept local so
// HTTP wire semantics can evolve independently without forcing cross-protocol
// or domain-wide refactors.
// adr: docs/adrs/20260527175600_keep_protocol_and_domain_types_decoupled.md
//
// BEP 3 gives the byte counts no width and no sign, so a `u64` holds every
// value the parser accepts and a negative count cannot be represented.
// adr: docs/adrs/20261111170611_reject_malformed_inbound_protocol_values_unless_clients_need_tolerance.md
/// A byte count of an announce request: `uploaded`, `downloaded` or `left`.
///
/// ```rust
/// use torrust_tracker_http_protocol::v1::requests::announce::NumberOfBytes;
///
/// let left = NumberOfBytes::new(16_384);
///
/// assert_eq!(left.get(), 16_384);
/// ```
///
/// The constructor takes no signed integer:
///
/// ```rust,compile_fail,E0308
/// use torrust_tracker_http_protocol::v1::requests::announce::NumberOfBytes;
///
/// let signed: i64 = -1;
/// let _left = NumberOfBytes::new(signed);
/// ```
///
/// and the field is private, so code outside this crate cannot build the
/// value with the tuple constructor:
///
/// ```rust,compile_fail,E0423
/// use torrust_tracker_http_protocol::v1::requests::announce::NumberOfBytes;
///
/// let _left = NumberOfBytes(16_384);
/// ```
#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub struct NumberOfBytes(u64);

impl NumberOfBytes {
    #[must_use]
    pub const fn new(v: u64) -> Self {
        Self(v)
    }

    #[must_use]
    pub const fn get(&self) -> u64 {
        self.0
    }
}

/// Raw state of the optional BEP 3 `ip` parameter.
///
/// This preserves the distinction between an absent parameter, `ip=`, an IP
/// literal, a DNS name, and another non-empty invalid value for service-level
/// policy enforcement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeerIp {
    /// The request did not include an `ip` parameter.
    Absent,
    /// The request included `ip=`.
    Empty,
    /// The request included an IPv4 or IPv6 literal.
    Literal(IpAddr),
    /// The request included a DNS name. DNS resolution is deliberately unsupported.
    DnsName,
    /// The request included a non-empty value that is neither an IP literal nor a DNS name.
    Invalid,
}

impl PeerIp {
    /// Classifies a raw query value after strict percent-decoding.
    ///
    /// This is public because [`Announce::ip`] is public. Consumers that
    /// construct requests manually must use this method so malformed encoding
    /// is not silently treated as an invalid address.
    ///
    /// # Errors
    ///
    /// Returns an error when `value` contains malformed percent encoding or
    /// bytes that are not valid UTF-8.
    pub fn from_raw(value: Option<String>) -> Result<Self, ParseAnnounceQueryError> {
        match value {
            None => Ok(Self::Absent),
            Some(value) if value.is_empty() => Ok(Self::Empty),
            Some(value) => {
                let value = percent_decode_ip_parameter(&value)?;

                Ok(match IpAddr::from_str(&value) {
                    Ok(ip) => Self::Literal(ip),
                    Err(_) if is_dns_name(&value) => Self::DnsName,
                    Err(_) => Self::Invalid,
                })
            }
        }
    }
}

fn is_dns_name(value: &str) -> bool {
    value.bytes().any(|byte| byte.is_ascii_alphabetic())
        && value.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
}

fn percent_decode_ip_parameter(value: &str) -> Result<String, ParseAnnounceQueryError> {
    check_percent_escapes(value).map_err(|_| ParseAnnounceQueryError::MalformedIpEncoding)?;

    percent_encoding::percent_decode_str(value)
        .decode_utf8()
        .map(std::borrow::Cow::into_owned)
        .map_err(|_| ParseAnnounceQueryError::MalformedIpEncoding)
}

/// The `Announce` request. Fields use protocol-local types after parsing the
/// query params of the request; boundary layers map them to domain types.
///
/// This type is used both for server-side parsing and client-side construction.
/// The `ip` field preserves its raw semantic state (absent, empty, literal, DNS
/// name or invalid) and holds no policy: the service decides what each state
/// means, and no value is ignored silently.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announce {
    // Mandatory params
    /// The `InfoHash` of the torrent.
    pub info_hash: InfoHash,

    /// The `PeerId` of the peer.
    pub peer_id: PeerId,

    /// The port of the peer.
    pub port: u16,

    // Optional params
    /// The raw-state-preserving peer IP parameter (BEP 3 `ip`).
    pub ip: PeerIp,

    /// The number of bytes downloaded by the peer.
    pub downloaded: Option<NumberOfBytes>,

    /// The number of bytes uploaded by the peer.
    pub uploaded: Option<NumberOfBytes>,

    /// The number of bytes left to download by the peer.
    pub left: Option<NumberOfBytes>,

    /// The event that the peer is reporting. It can be `Started`, `Stopped`,
    /// `Completed` or `Empty`. `Empty` is what the tracker reads from `event=`
    /// (the key present with an empty value) and from `event=empty`; both mean
    /// the same as an absent key (`None`): a regular announce. See [`Event`].
    pub event: Option<Event>,

    /// Whether the response should be in compact mode or not.
    pub compact: Option<Compact>,

    /// Number of peers that the client would receive from the tracker. The
    /// value is permitted to be zero.
    pub numwant: Option<u32>,
}

/// Errors that can occur when parsing the `Announce` request.
///
/// The `info_hash` and `peer_id` query params are special because they contain
/// binary data. The `info_hash` is a 20-byte SHA1 hash and the `peer_id` is a
/// 20-byte array. This parser error includes raw query values and is not a
/// suitable event payload. See the [general error-events
/// EPIC](../../../../../docs/issues/drafts/generalize-error-events/EPIC.md) before
/// exposing parser failures through an event stream.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ParseAnnounceQueryError {
    /// The request has no URL query at all.
    #[error("missing query params for announce request: the URL has no query string")]
    MissingParams,
    /// A mandatory param is missing.
    #[error("missing param {param_name}")]
    MissingParam { param_name: String },
    /// The param cannot be parsed into the domain type.
    #[error("invalid param value {} for {param_name}", echo(param_value))]
    InvalidParam { param_name: String, param_value: String },
    /// The `info_hash` is invalid.
    ///
    /// The message does not print the source: its text comes from the
    /// `torrust-info-hash` crate, which this workspace does not control, and
    /// the message reaches the client.
    #[error(
        "invalid param value {} for {param_name}: it must percent-decode to exactly 20 bytes",
        echo(param_value)
    )]
    InvalidInfoHashParam {
        param_name: String,
        param_value: String,
        #[source]
        source: torrust_info_hash::ConversionError,
    },
    /// The `peer_id` is invalid.
    #[error(
        "invalid param value {} for {param_name}: it must percent-decode to exactly 20 bytes",
        echo(param_value)
    )]
    InvalidPeerIdParam {
        param_name: String,
        param_value: String,
        #[source]
        source: PeerIdConversionError,
    },
    /// A parameter holds a `%` that is not followed by two hexadecimal digits.
    ///
    /// It is a bad request the client can fix: the message names the parameter and repeats its value.
    #[error("invalid param value {} for {param_name}: {source}", echo(param_value))]
    MalformedPercentEncoding {
        param_name: String,
        param_value: String,
        #[source]
        source: MalformedPercentEncoding,
    },
    /// The `ip` parameter contains malformed percent encoding or invalid UTF-8.
    #[error("malformed percent encoding or invalid UTF-8 for ip")]
    MalformedIpEncoding,
    /// A param that takes a single value appears more than once. The message
    /// names the param and echoes no value.
    #[error("param {param_name} is repeated")]
    RepeatedParam { param_name: String },
}

impl From<RepeatedParamError> for ParseAnnounceQueryError {
    fn from(err: RepeatedParamError) -> Self {
        Self::RepeatedParam {
            param_name: err.param_name,
        }
    }
}

/// The event that the peer is reporting.
///
/// Accepted values of the `event` key: `started`, `completed`, `stopped`, the
/// word `empty`, and the empty string (`event=`). Anything else is refused.
///
/// BEP 3 says the key "maps to `started`, `completed`, or `stopped` (or
/// `empty`, which is the same as not being present)". The sentence is
/// ambiguous; the tracker reads it as allowing both the word `empty` and the
/// empty string, so both are specification-allowed (not a registered
/// tolerance). They parse to [`Event::Empty`], which means the same as an
/// absent key: the peer is just updating its status, one of the announcements
/// done at regular intervals. See issue #3187.
///
/// Refer to [BEP 03. The `BitTorrent Protocol` Specification](https://www.bittorrent.org/beps/bep_0003.html)
/// for more information.
#[derive(PartialEq, Eq, Debug, Clone)]
pub enum Event {
    /// Event sent when a download first begins.
    Started,

    /// Event sent when the downloader cease downloading.
    Stopped,

    /// Event sent when the download is complete.
    /// No `completed` is sent if the file was complete when started.
    Completed,

    /// The word `empty` or the empty string (`event=`). It is the same as not
    /// being present. If not present, this is one of the announcements done at
    /// regular intervals.
    Empty,
}

impl FromStr for Event {
    type Err = ParseAnnounceQueryError;

    fn from_str(raw_param: &str) -> Result<Self, Self::Err> {
        match raw_param {
            "started" => Ok(Self::Started),
            "stopped" => Ok(Self::Stopped),
            "completed" => Ok(Self::Completed),
            // BEP 3: "or `empty`, which is the same as not being present". Read as
            // allowing both the word and the empty string (`event=`); see issue #3187.
            "" | "empty" => Ok(Self::Empty),
            _ => Err(ParseAnnounceQueryError::InvalidParam {
                param_name: EVENT.to_owned(),
                param_value: raw_param.to_owned(),
            }),
        }
    }
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Started => write!(f, "started"),
            Self::Stopped => write!(f, "stopped"),
            Self::Completed => write!(f, "completed"),
            Self::Empty => write!(f, "empty"),
        }
    }
}

/// Whether the `announce` response should be in compact mode or not.
///
/// Depending on the value of this param, the tracker will return a different
/// response:
///
/// - [`Normal`](crate::v1::responses::announce::Normal), i.e. a `non-compact` response.
/// - [`Compact`](crate::v1::responses::announce::Compact) response.
///
/// Refer to [BEP 23. Tracker Returns Compact Peer Lists](https://www.bittorrent.org/beps/bep_0023.html)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Compact {
    /// The client advises the tracker that the client prefers compact format.
    Accepted = 1,
    /// The client advises the tracker that is prefers the original format
    /// described in [BEP 03. The BitTorrent Protocol Specification](https://www.bittorrent.org/beps/bep_0003.html)
    NotAccepted = 0,
}

impl fmt::Display for Compact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Accepted => write!(f, "1"),
            Self::NotAccepted => write!(f, "0"),
        }
    }
}

impl FromStr for Compact {
    type Err = ParseAnnounceQueryError;

    fn from_str(raw_param: &str) -> Result<Self, Self::Err> {
        match raw_param {
            "1" => Ok(Self::Accepted),
            "0" => Ok(Self::NotAccepted),
            _ => Err(ParseAnnounceQueryError::InvalidParam {
                param_name: COMPACT.to_owned(),
                param_value: raw_param.to_owned(),
            }),
        }
    }
}

impl From<ParseQueryError> for responses::error::Error {
    fn from(err: ParseQueryError) -> Self {
        Self {
            failure_reason: format!("Invalid request: {err}"),
        }
    }
}

impl From<ParseAnnounceQueryError> for responses::error::Error {
    fn from(err: ParseAnnounceQueryError) -> Self {
        Self {
            failure_reason: format!("Invalid announce request: {err}"),
        }
    }
}

impl TryFrom<Query> for Announce {
    type Error = ParseAnnounceQueryError;

    fn try_from(query: Query) -> Result<Self, Self::Error> {
        for param_name in SCALAR_PARAMS {
            query.get_param(param_name)?;
        }

        Ok(Self {
            info_hash: extract_info_hash(&query)?,
            peer_id: extract_peer_id(&query)?,
            port: extract_port(&query)?,
            downloaded: extract_downloaded(&query)?,
            uploaded: extract_uploaded(&query)?,
            left: extract_left(&query)?,
            event: extract_event(&query)?,
            compact: extract_compact(&query)?,
            numwant: extract_numwant(&query)?,
            ip: extract_ip(&query)?,
        })
    }
}

impl fmt::Display for Announce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut params = vec![];

        params.push(("info_hash", percent_encode_byte_array(&self.info_hash.bytes())));
        params.push(("peer_id", percent_encode_byte_array(&self.peer_id.0)));
        params.push(("port", self.port.to_string()));

        match &self.ip {
            PeerIp::Absent | PeerIp::DnsName | PeerIp::Invalid => {}
            PeerIp::Empty => params.push((IP, String::new())),
            PeerIp::Literal(ip) => params.push((IP, ip.to_string())),
        }
        if let Some(downloaded) = self.downloaded {
            params.push(("downloaded", downloaded.get().to_string()));
        }
        if let Some(uploaded) = self.uploaded {
            params.push(("uploaded", uploaded.get().to_string()));
        }
        if let Some(left) = self.left {
            params.push(("left", left.get().to_string()));
        }
        if let Some(event) = &self.event {
            params.push(("event", event.to_string()));
        }
        if let Some(compact) = &self.compact {
            params.push(("compact", compact.to_string()));
        }
        if let Some(numwant) = self.numwant {
            params.push(("numwant", numwant.to_string()));
        }

        let query = params
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<String>>()
            .join("&");

        write!(f, "{query}")
    }
}

/// Builder for constructing an [`Announce`] request for client-side use.
///
/// Provides ergonomic construction with sensible defaults. The resulting
/// [`Announce`] can be serialized to a URL query string via its `Display` impl.
///
/// ```rust
/// use std::net::{IpAddr, Ipv4Addr};
/// use std::str::FromStr;
/// use torrust_tracker_http_protocol::v1::requests::announce::{AnnounceBuilder, Event, Compact};
/// use torrust_info_hash::InfoHash;
///
/// let announce = AnnounceBuilder::default()
///     .with_info_hash(&InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap())
///     .query();
///
/// let query_string = announce.to_string();
/// ```
#[derive(Clone, Debug)]
pub struct AnnounceBuilder {
    announce: Announce,
}

impl Default for AnnounceBuilder {
    fn default() -> Self {
        Self::with_default_values()
    }
}

impl AnnounceBuilder {
    /// Creates a builder with default test values.
    ///
    /// # Panics
    ///
    /// Will panic if the default info-hash value is not a valid info-hash.
    #[must_use]
    pub fn with_default_values() -> Self {
        let default_announce = Announce {
            info_hash: InfoHash::from_str("9c38422213e30bff212b30c360d26f9a02136422").unwrap(), // DevSkim: ignore DS173237
            peer_id: PeerId(*b"-qB00000000000000001"),
            port: 17548,
            ip: PeerIp::Absent,
            downloaded: None,
            uploaded: None,
            left: None,
            event: Some(Event::Started),
            compact: Some(Compact::NotAccepted),
            numwant: None,
        };
        Self {
            announce: default_announce,
        }
    }

    #[must_use]
    pub const fn with_info_hash(mut self, info_hash: &InfoHash) -> Self {
        self.announce.info_hash = *info_hash;
        self
    }

    #[must_use]
    pub const fn with_peer_id(mut self, peer_id: &PeerId) -> Self {
        self.announce.peer_id = *peer_id;
        self
    }

    #[must_use]
    pub const fn with_port(mut self, port: u16) -> Self {
        self.announce.port = port;
        self
    }

    #[must_use]
    pub const fn with_ip(mut self, ip: IpAddr) -> Self {
        self.announce.ip = PeerIp::Literal(ip);
        self
    }

    #[must_use]
    pub const fn with_event(mut self, event: Event) -> Self {
        self.announce.event = Some(event);
        self
    }

    #[must_use]
    pub const fn with_downloaded(mut self, downloaded: u64) -> Self {
        self.announce.downloaded = Some(NumberOfBytes::new(downloaded));
        self
    }

    #[must_use]
    pub const fn with_uploaded(mut self, uploaded: u64) -> Self {
        self.announce.uploaded = Some(NumberOfBytes::new(uploaded));
        self
    }

    #[must_use]
    pub const fn with_left(mut self, left: u64) -> Self {
        self.announce.left = Some(NumberOfBytes::new(left));
        self
    }

    #[must_use]
    pub const fn with_compact(mut self, compact: Compact) -> Self {
        self.announce.compact = Some(compact);
        self
    }

    #[must_use]
    pub const fn without_compact(mut self) -> Self {
        self.announce.compact = None;
        self
    }

    #[must_use]
    pub const fn with_numwant(mut self, numwant: u32) -> Self {
        self.announce.numwant = Some(numwant);
        self
    }

    /// Consumes the builder and returns the constructed [`Announce`].
    #[must_use]
    pub const fn query(self) -> Announce {
        self.announce
    }
}

// Mandatory params

fn extract_info_hash(query: &Query) -> Result<InfoHash, ParseAnnounceQueryError> {
    let Some(raw_param) = query.get_param(INFO_HASH)? else {
        return Err(ParseAnnounceQueryError::MissingParam {
            param_name: INFO_HASH.to_owned(),
        });
    };

    percent_decode_info_hash(&raw_param).map_err(|err| match err {
        InfoHashDecodeError::InvalidLength(source) => ParseAnnounceQueryError::InvalidInfoHashParam {
            param_name: INFO_HASH.to_owned(),
            param_value: raw_param.clone(),
            source,
        },
        InfoHashDecodeError::MalformedPercentEncoding(source) => ParseAnnounceQueryError::MalformedPercentEncoding {
            param_name: INFO_HASH.to_owned(),
            param_value: raw_param.clone(),
            source,
        },
    })
}

fn extract_peer_id(query: &Query) -> Result<PeerId, ParseAnnounceQueryError> {
    let Some(raw_param) = query.get_param(PEER_ID)? else {
        return Err(ParseAnnounceQueryError::MissingParam {
            param_name: PEER_ID.to_owned(),
        });
    };

    percent_decode_peer_id(&raw_param).map_err(|err| match err {
        PeerIdConversionError::MalformedPercentEncoding(source) => ParseAnnounceQueryError::MalformedPercentEncoding {
            param_name: PEER_ID.to_owned(),
            param_value: raw_param.clone(),
            source,
        },
        source => ParseAnnounceQueryError::InvalidPeerIdParam {
            param_name: PEER_ID.to_owned(),
            param_value: raw_param.clone(),
            source,
        },
    })
}

fn extract_port(query: &Query) -> Result<u16, ParseAnnounceQueryError> {
    match query.get_param(PORT)? {
        Some(raw_param) => Ok(u16::from_str(&raw_param).map_err(|_e| ParseAnnounceQueryError::InvalidParam {
            param_name: PORT.to_owned(),
            param_value: raw_param.clone(),
        })?),
        None => Err(ParseAnnounceQueryError::MissingParam {
            param_name: PORT.to_owned(),
        }),
    }
}

// Optional params

fn extract_downloaded(query: &Query) -> Result<Option<NumberOfBytes>, ParseAnnounceQueryError> {
    extract_number_of_bytes_from_param(DOWNLOADED, query)
}

fn extract_uploaded(query: &Query) -> Result<Option<NumberOfBytes>, ParseAnnounceQueryError> {
    extract_number_of_bytes_from_param(UPLOADED, query)
}

fn extract_left(query: &Query) -> Result<Option<NumberOfBytes>, ParseAnnounceQueryError> {
    extract_number_of_bytes_from_param(LEFT, query)
}

fn extract_number_of_bytes_from_param(param_name: &str, query: &Query) -> Result<Option<NumberOfBytes>, ParseAnnounceQueryError> {
    match query.get_param(param_name)? {
        Some(raw_param) => {
            let number_of_bytes = u64::from_str(&raw_param).map_err(|_e| ParseAnnounceQueryError::InvalidParam {
                param_name: param_name.to_owned(),
                param_value: raw_param.clone(),
            })?;

            Ok(Some(NumberOfBytes::new(number_of_bytes)))
        }
        None => Ok(None),
    }
}

fn extract_ip(query: &Query) -> Result<PeerIp, ParseAnnounceQueryError> {
    PeerIp::from_raw(query.get_param(IP)?)
}

fn extract_event(query: &Query) -> Result<Option<Event>, ParseAnnounceQueryError> {
    match query.get_param(EVENT)? {
        Some(raw_param) => Ok(Some(Event::from_str(&raw_param)?)),
        None => Ok(None),
    }
}

fn extract_compact(query: &Query) -> Result<Option<Compact>, ParseAnnounceQueryError> {
    match query.get_param(COMPACT)? {
        Some(raw_param) => Ok(Some(Compact::from_str(&raw_param)?)),
        None => Ok(None),
    }
}

fn extract_numwant(query: &Query) -> Result<Option<u32>, ParseAnnounceQueryError> {
    query.get_param(NUMWANT)?.map_or(Ok(None), |raw_param| {
        u32::from_str(&raw_param)
            .map(Some)
            .map_err(|_| ParseAnnounceQueryError::InvalidParam {
                param_name: NUMWANT.to_owned(),
                param_value: raw_param.clone(),
            })
    })
}

#[cfg(test)]
mod tests {

    mod announce_request {

        use torrust_info_hash::InfoHash;
        use torrust_peer_id::PeerId;

        use crate::v1::query::Query;
        use crate::v1::requests::announce::{
            Announce, AnnounceBuilder, COMPACT, Compact, DOWNLOADED, EVENT, Event, INFO_HASH, IP, LEFT, NUMWANT, NumberOfBytes,
            PEER_ID, PORT, PeerIp, UPLOADED, is_dns_name, percent_decode_ip_parameter,
        };

        #[test]
        fn it_should_recognize_supported_dns_name_syntax() {
            for value in ["localhost", "tracker", "example.com", "a-b.example"] {
                assert!(is_dns_name(value), "{value}");
            }
        }

        #[test]
        fn it_should_reject_invalid_dns_name_syntax() {
            for value in ["", "-example", "example-", "example..com", "example_com", "999.999.999.999"] {
                assert!(!is_dns_name(value), "{value}");
            }
        }

        #[test]
        fn it_should_percent_decode_a_valid_peer_ip_parameter() {
            for (encoded, decoded) in [("192.0.2.1", "192.0.2.1"), ("2001%3Adb8%3A%3A1", "2001:db8::1")] {
                assert_eq!(percent_decode_ip_parameter(encoded).unwrap(), decoded);
            }
        }

        #[test]
        fn it_should_reject_invalid_peer_ip_parameter_encoding() {
            for value in ["%", "%ZZ", "%FF"] {
                assert!(matches!(
                    percent_decode_ip_parameter(value),
                    Err(crate::v1::requests::announce::ParseAnnounceQueryError::MalformedIpEncoding)
                ));
            }
        }

        #[test]
        fn it_should_be_instantiated_from_the_url_query_with_only_the_mandatory_params() {
            let raw_query = Query::from(vec![
                (INFO_HASH, "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0"),
                (PEER_ID, "-RC3000-000000000001"),
                (PORT, "17548"),
            ])
            .to_string();

            let query = raw_query.parse::<Query>().unwrap();

            let announce_request = Announce::try_from(query).unwrap();

            assert_eq!(
                announce_request,
                Announce {
                    info_hash: "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0".parse::<InfoHash>().unwrap(), // DevSkim: ignore DS173237
                    peer_id: PeerId(*b"-RC3000-000000000001"),
                    port: 17548,
                    ip: PeerIp::Absent,
                    downloaded: None,
                    uploaded: None,
                    left: None,
                    event: None,
                    compact: None,
                    numwant: None,
                }
            );
        }

        #[test]
        fn it_should_serialize_an_empty_peer_ip_parameter() {
            // Arrange
            let mut announce = AnnounceBuilder::default().query();
            announce.ip = PeerIp::Empty;

            // Act
            let query = announce.to_string();

            // Assert
            assert!(query.contains("ip="));
            assert_eq!(Announce::try_from(query.parse::<Query>().unwrap()).unwrap().ip, PeerIp::Empty);
        }

        #[test]
        fn it_should_be_instantiated_from_the_url_query_params() {
            let raw_query = Query::from(vec![
                (INFO_HASH, "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0"),
                (PEER_ID, "-RC3000-000000000001"),
                (PORT, "17548"),
                (DOWNLOADED, "1"),
                (UPLOADED, "2"),
                (LEFT, "3"),
                (EVENT, "started"),
                (COMPACT, "0"),
                (NUMWANT, "50"),
            ])
            .to_string();

            let query = raw_query.parse::<Query>().unwrap();

            let announce_request = Announce::try_from(query).unwrap();

            assert_eq!(
                announce_request,
                Announce {
                    info_hash: "3b245504cf5f11bbdbe1201cea6a6bf45aee1bc0".parse::<InfoHash>().unwrap(), // DevSkim: ignore DS173237
                    peer_id: PeerId(*b"-RC3000-000000000001"),
                    port: 17548,
                    ip: PeerIp::Absent,
                    downloaded: Some(NumberOfBytes::new(1)),
                    uploaded: Some(NumberOfBytes::new(2)),
                    left: Some(NumberOfBytes::new(3)),
                    event: Some(Event::Started),
                    compact: Some(Compact::NotAccepted),
                    numwant: Some(50),
                }
            );
        }

        #[test]
        fn it_should_read_an_empty_event_value_and_the_word_empty_as_the_empty_event() {
            // Arrange
            let mandatory_params = vec![
                (INFO_HASH, "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0"),
                (PEER_ID, "-RC3000-000000000001"),
                (PORT, "17548"),
            ];

            // Act / Assert
            for (event, expected) in [
                (None, None),
                (Some(""), Some(Event::Empty)),
                (Some("empty"), Some(Event::Empty)),
                (Some("started"), Some(Event::Started)),
            ] {
                let mut params = mandatory_params.clone();
                if let Some(event) = event {
                    params.push((EVENT, event));
                }
                let raw_query = Query::from(params).to_string();

                let announce = Announce::try_from(raw_query.parse::<Query>().unwrap()).unwrap();

                assert_eq!(announce.event, expected, "event param {event:?}");
            }
        }

        #[test]
        fn it_should_preserve_all_peer_ip_parameter_states() {
            // Arrange
            let mandatory_params = vec![
                (INFO_HASH, "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0"),
                (PEER_ID, "-RC3000-000000000001"),
                (PORT, "17548"),
            ];

            // Act / Assert
            for (ip, expected) in [
                (None, PeerIp::Absent),
                (Some(""), PeerIp::Empty),
                (Some("192.0.2.1"), PeerIp::Literal("192.0.2.1".parse().unwrap())),
                (Some("2001%3Adb8%3A%3A1"), PeerIp::Literal("2001:db8::1".parse().unwrap())),
                (Some("localhost"), PeerIp::DnsName),
                (Some("tracker"), PeerIp::DnsName),
                (Some("example.com"), PeerIp::DnsName),
                (Some("999.999.999.999"), PeerIp::Invalid),
                (Some("invalid_ip"), PeerIp::Invalid),
            ] {
                let mut params = mandatory_params.clone();
                if let Some(ip) = ip {
                    params.push((IP, ip));
                }

                let announce = Announce::try_from(Query::from(params)).unwrap();

                assert_eq!(announce.ip, expected);
            }
        }

        #[test]
        fn it_should_reject_malformed_encoding_or_invalid_utf8_in_the_peer_ip_parameter() {
            for peer_ip in ["%ZZ", "%FF"] {
                // Arrange
                let raw_query = format!(
                    "{INFO_HASH}=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&{PEER_ID}=-RC3000-000000000001&{PORT}=17548&{IP}={peer_ip}"
                );

                // Act
                let error = Announce::try_from(raw_query.parse::<Query>().unwrap()).unwrap_err();

                // Assert
                assert!(matches!(
                    error,
                    crate::v1::requests::announce::ParseAnnounceQueryError::MalformedIpEncoding
                ));
                assert_eq!(error.to_string(), "malformed percent encoding or invalid UTF-8 for ip");
            }
        }

        mod when_it_is_instantiated_from_the_url_query_params {

            use rstest::rstest;
            use torrust_info_hash::InfoHash;

            use crate::test_helpers::assert_names_no_source_path;
            use crate::v1::query::{ParseQueryError, Query};
            use crate::v1::requests::announce::{
                Announce, COMPACT, Compact, DOWNLOADED, EVENT, Event, INFO_HASH, LEFT, NUMWANT, PEER_ID, PORT,
                ParseAnnounceQueryError, UPLOADED,
            };

            const VALID_INFO_HASH: &str = "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0";
            const VALID_PEER_ID: &str = "-RC3000-000000000001";

            fn parse_announce(raw_query: &str) -> Result<Announce, ParseAnnounceQueryError> {
                Announce::try_from(raw_query.parse::<Query>().unwrap())
            }

            #[rstest]
            #[case::info_hash(INFO_HASH, "peer_id=-RC3000-000000000001&port=17548")]
            #[case::peer_id(PEER_ID, "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&port=17548")]
            #[case::port(
                PORT,
                "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-RC3000-000000000001"
            )]
            fn it_should_fail_naming_the_mandatory_param_that_is_missing(#[case] missing_param: &str, #[case] raw_query: &str) {
                let error = parse_announce(raw_query).unwrap_err();

                assert!(matches!(
                    &error,
                    ParseAnnounceQueryError::MissingParam { param_name } if param_name == missing_param
                ));
            }

            #[test]
            fn it_should_fail_if_the_info_hash_param_does_not_decode_to_20_bytes() {
                let error = parse_announce(&format!(
                    "info_hash=INVALID_INFO_HASH_VALUE&peer_id={VALID_PEER_ID}&port=17548"
                ))
                .unwrap_err();

                assert!(matches!(
                    &error,
                    ParseAnnounceQueryError::InvalidInfoHashParam { param_name, param_value, .. }
                        if param_name == INFO_HASH && param_value == "INVALID_INFO_HASH_VALUE"
                ));
            }

            #[test]
            fn it_should_fail_if_the_peer_id_param_does_not_decode_to_20_bytes() {
                let error = parse_announce(&format!(
                    "info_hash={VALID_INFO_HASH}&peer_id=INVALID_PEER_ID_VALUE&port=17548"
                ))
                .unwrap_err();

                assert!(matches!(
                    &error,
                    ParseAnnounceQueryError::InvalidPeerIdParam { param_name, param_value, .. }
                        if param_name == PEER_ID && param_value == "INVALID_PEER_ID_VALUE"
                ));
            }

            #[test]
            fn it_should_fail_if_the_port_param_is_not_a_16_bit_unsigned_integer() {
                let error = parse_announce(&format!(
                    "info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port=INVALID_PORT_VALUE"
                ))
                .unwrap_err();

                assert!(matches!(
                    &error,
                    ParseAnnounceQueryError::InvalidParam { param_name, param_value }
                        if param_name == PORT && param_value == "INVALID_PORT_VALUE"
                ));
            }

            #[rstest]
            #[case::downloaded(DOWNLOADED, "INVALID_DOWNLOADED_VALUE")]
            #[case::uploaded(UPLOADED, "INVALID_UPLOADED_VALUE")]
            #[case::left(LEFT, "INVALID_LEFT_VALUE")]
            #[case::event(EVENT, "INVALID_EVENT_VALUE")]
            #[case::compact(COMPACT, "INVALID_COMPACT_VALUE")]
            fn it_should_fail_naming_the_optional_param_and_the_value_that_is_invalid(
                #[case] invalid_param: &str,
                #[case] invalid_value: &str,
            ) {
                let error = parse_announce(&format!(
                    "info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port=17548&{invalid_param}={invalid_value}"
                ))
                .unwrap_err();

                assert!(matches!(
                    &error,
                    ParseAnnounceQueryError::InvalidParam { param_name, param_value }
                        if param_name == invalid_param && param_value == invalid_value
                ));
            }

            #[rstest]
            #[case::started("started", Event::Started)]
            #[case::stopped("stopped", Event::Stopped)]
            #[case::completed("completed", Event::Completed)]
            fn it_should_parse_each_event_word_as_its_event(#[case] event_word: &str, #[case] expected: Event) {
                let announce = parse_announce(&format!(
                    "info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port=17548&event={event_word}"
                ))
                .unwrap();

                assert_eq!(announce.event, Some(expected));
            }

            #[rstest]
            #[case::one_accepts_a_compact_response("1", Compact::Accepted)]
            #[case::zero_does_not_accept_it("0", Compact::NotAccepted)]
            fn it_should_parse_the_compact_param(#[case] compact_value: &str, #[case] expected: Compact) {
                let announce = parse_announce(&format!(
                    "info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port=17548&compact={compact_value}"
                ))
                .unwrap();

                assert_eq!(announce.compact, Some(expected));
            }

            // Leading `+` signs and leading zeros are accepted as is (maintainer decision Q3 of issue #3192,
            // finding F5): `u16::from_str` allows both.
            #[rstest]
            #[case::a_leading_plus_sign("+6881")]
            #[case::leading_zeros("06881")]
            fn it_should_accept_a_port_with_a_leading_plus_sign_or_leading_zeros(#[case] raw_port: &str) {
                let announce = parse_announce(&format!(
                    "info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port={raw_port}"
                ))
                .unwrap();

                assert_eq!(announce.port, 6881);
            }

            // A `+` in a query value is the byte `0x2b`, not a space (maintainer decision Q3 of issue #3192,
            // finding F5).
            #[test]
            fn it_should_read_a_plus_sign_in_the_info_hash_param_as_the_byte_0x2b() {
                let announce =
                    parse_announce(&format!("info_hash=aaaaaaaaaaaaaaaaaaa+&peer_id={VALID_PEER_ID}&port=17548")).unwrap();

                assert_eq!(
                    announce.info_hash,
                    "616161616161616161616161616161616161612b".parse::<InfoHash>().unwrap()
                );
            }

            #[test]
            fn it_should_fail_if_the_numwant_param_is_invalid() {
                let raw_query = Query::from(vec![
                    (INFO_HASH, "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0"),
                    (PEER_ID, "-RC3000-000000000001"),
                    (PORT, "17548"),
                    (NUMWANT, "-1"),
                ])
                .to_string();

                assert!(matches!(
                    Announce::try_from(raw_query.parse::<Query>().unwrap()),
                    Err(ParseAnnounceQueryError::InvalidParam {
                        param_name,
                        param_value,
                        ..
                    }) if param_name == NUMWANT && param_value == "-1"
                ));
            }

            // Number of peers wanted (`numwant`), issue #3173.
            //
            // This is the HTTP wire layer. `numwant` is a de facto parameter (BEP 3 does not define it) and it is
            // parsed as a `u32`, so every negative value is refused here, `-1` included (decision D4). UDP is
            // different: its wire type is a signed 32-bit integer that follows BEP 15, so the sign reaches the
            // application layer and `packages/udp-core/src/services/announce.rs` refuses the values below `-1`
            // (`it_should_reject_a_number_of_peers_wanted_below_the_default_sentinel_and_not_register_the_peer`).
            // The parity test of the root crate, `tests/num_want_parity.rs`, compares both protocols.

            fn announce_query_with_numwant(numwant: &str) -> Query {
                format!(
                    "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-RC3000-000000000001&port=17548&numwant={numwant}"
                )
                .parse::<Query>()
                .unwrap()
            }

            #[rstest]
            #[case::zero("0", 0)]
            #[case::one("1", 1)]
            #[case::above_the_default_cap("75", 75)]
            #[case::the_largest_value("4294967295", u32::MAX)]
            #[case::a_leading_plus_sign("+5", 5)]
            #[case::leading_zeros("005", 5)]
            fn it_should_parse_zero_and_a_count_as_the_numwant_param(#[case] raw_value: &str, #[case] expected: u32) {
                let announce = Announce::try_from(announce_query_with_numwant(raw_value)).unwrap();

                assert_eq!(announce.numwant, Some(expected));
            }

            // A repeated param is refused (issue #3234), whatever its values hold. The repeated-param
            // tests of `when_a_scalar_param_is_repeated` cover every scalar param; these cases keep the
            // `numwant` pairs that the earlier first-value rule pinned.
            #[rstest]
            #[case::a_valid_value_first_and_an_invalid_one("numwant=1&numwant=abc")]
            #[case::a_valid_value_first_and_a_negative_one("numwant=0&numwant=-1")]
            #[case::an_invalid_value_first_and_a_valid_one("numwant=abc&numwant=1")]
            fn it_should_refuse_a_repeated_numwant_param_whatever_its_values_hold(#[case] repeated: &str) {
                let query = format!(
                    "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-RC3000-000000000001&port=17548&{repeated}"
                )
                .parse::<Query>()
                .unwrap();

                let error = Announce::try_from(query).unwrap_err();

                assert!(matches!(
                    &error,
                    ParseAnnounceQueryError::RepeatedParam { param_name } if param_name == NUMWANT
                ));
            }

            // The query as a whole must still be well formed: a pair without exactly one `=` is refused by
            // `Query::from_str`, before `Announce::try_from` runs and so before any repeat is looked at.
            #[rstest]
            #[case::a_later_value_with_two_equal_signs("numwant=1&numwant=a=b")]
            #[case::a_later_bare_param_without_equal_sign("numwant=1&numwant")]
            fn it_should_refuse_a_query_with_a_malformed_later_numwant_pair(#[case] repeated: &str) {
                let query = format!(
                    "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-RC3000-000000000001&port=17548&{repeated}"
                )
                .parse::<Query>();

                assert!(matches!(query, Err(ParseQueryError::InvalidParam { .. })));
            }

            #[test]
            fn it_should_leave_the_numwant_param_empty_when_the_query_does_not_have_it() {
                let query =
                    "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-RC3000-000000000001&port=17548"
                        .parse::<Query>()
                        .unwrap();

                let announce = Announce::try_from(query).unwrap();

                assert_eq!(announce.numwant, None);
            }

            #[rstest]
            #[case::the_udp_default_sentinel("-1")]
            #[case::just_below_the_udp_default_sentinel("-2")]
            #[case::the_smallest_i32("-2147483648")]
            #[case::a_decimal("1.1")]
            #[case::not_a_number("a")]
            #[case::above_u32_max("4294967296")]
            fn it_should_fail_if_the_numwant_param_is_not_an_unsigned_32_bit_integer(#[case] raw_value: &str) {
                let error = Announce::try_from(announce_query_with_numwant(raw_value)).unwrap_err();

                assert!(matches!(
                    &error,
                    ParseAnnounceQueryError::InvalidParam { param_name, param_value, .. }
                        if param_name == NUMWANT && param_value == raw_value
                ));
                assert_names_no_source_path(&error.to_string());
            }
        }

        /// The text of a rejected announce query reaches the client as the
        /// `failure reason` of the response, so it must name what failed and
        /// hold no source path (see
        /// `docs/adrs/20261118045443_errors_do_not_record_source_locations.md`).
        mod describing_a_rejected_query {
            use rstest::rstest;

            use crate::test_helpers::assert_names_no_source_path;
            use crate::v1::query::Query;
            use crate::v1::requests::announce::{Announce, Event, ParseAnnounceQueryError};
            use crate::v1::responses;

            const VALID_INFO_HASH: &str = "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0";
            const VALID_PEER_ID: &str = "-qB00000000000000001";

            fn rejection_message(raw_query: &str) -> String {
                Announce::try_from(raw_query.parse::<Query>().unwrap())
                    .unwrap_err()
                    .to_string()
            }

            #[test]
            fn it_should_give_a_malformed_query_the_failure_reason_of_an_invalid_request() {
                let error = "info_hash=a=b".parse::<Query>().unwrap_err();
                let reason = error.to_string();

                let response = responses::error::Error::from(error);

                assert_eq!(response.failure_reason, format!("Invalid request: {reason}"));
            }

            #[test]
            fn it_should_give_a_rejected_announce_the_failure_reason_of_an_invalid_announce_request() {
                let error = ParseAnnounceQueryError::MissingParams;

                let response = responses::error::Error::from(error);

                assert_eq!(
                    response.failure_reason,
                    "Invalid announce request: missing query params for announce request: the URL has no query string"
                );
            }

            /// Each value has a line break and is longer than the 64 characters a
            /// reply may repeat. Only the repeated value is checked, not the text
            /// around it.
            #[rstest]
            #[case::an_invalid_param(
                format!("info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port=\n{}", "v".repeat(100)),
                format!(" \\n{}... ", "v".repeat(63))
            )]
            #[case::an_info_hash_of_the_wrong_length(
                format!("info_hash=\n{}&peer_id={VALID_PEER_ID}&port=17548", "v".repeat(100)),
                format!(" \\n{}... ", "v".repeat(63))
            )]
            #[case::a_peer_id_of_the_wrong_length(
                format!("info_hash={VALID_INFO_HASH}&peer_id=\n{}&port=17548", "v".repeat(100)),
                format!(" \\n{}... ", "v".repeat(63))
            )]
            #[case::a_malformed_percent_escape(
                format!("info_hash=%zz\n{}&peer_id={VALID_PEER_ID}&port=17548", "v".repeat(100)),
                format!(" %zz\\n{}... ", "v".repeat(60))
            )]
            fn it_should_cut_and_escape_the_value_that_a_message_repeats(
                #[case] raw_query: String,
                #[case] repeated_value: String,
            ) {
                let message = rejection_message(&raw_query);

                assert!(message.contains(&repeated_value), "{message}");
            }

            #[test]
            fn it_should_name_a_missing_mandatory_param_and_no_source_path() {
                let message = rejection_message(&format!("peer_id={VALID_PEER_ID}&port=17548"));

                assert_names_no_source_path(&message);
                assert_eq!(message, "missing param info_hash");
            }

            #[test]
            fn it_should_name_an_invalid_param_and_its_value_and_no_source_path() {
                let message = rejection_message(&format!(
                    "info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port=17548&numwant=x"
                ));

                assert_names_no_source_path(&message);
                assert_eq!(message, "invalid param value x for numwant");
            }

            #[test]
            fn it_should_name_an_invalid_event_and_no_source_path_when_the_event_is_parsed_on_its_own() {
                let message = "x".parse::<Event>().unwrap_err().to_string();

                assert_names_no_source_path(&message);
                assert_eq!(message, "invalid param value x for event");
            }

            #[test]
            fn it_should_name_a_short_info_hash_and_the_expected_length_and_no_source_path() {
                let message = rejection_message(&format!("info_hash=0123456789&peer_id={VALID_PEER_ID}&port=17548"));

                assert_names_no_source_path(&message);
                assert_eq!(
                    message,
                    "invalid param value 0123456789 for info_hash: it must percent-decode to exactly 20 bytes"
                );
            }

            #[test]
            fn it_should_name_a_malformed_percent_escape_in_the_info_hash_and_echo_the_value_and_no_source_path() {
                let message = rejection_message(&format!("info_hash=%zzaaaaaaaaaaaaaaaaa&peer_id={VALID_PEER_ID}&port=17548"));

                assert_names_no_source_path(&message);
                assert_eq!(
                    message,
                    "invalid param value %zzaaaaaaaaaaaaaaaaa for info_hash: a '%' must be followed by two hexadecimal digits"
                );
            }

            #[test]
            fn it_should_name_a_malformed_percent_escape_in_the_peer_id_and_echo_the_value_and_no_source_path() {
                let message = rejection_message(&format!(
                    "info_hash={VALID_INFO_HASH}&peer_id=aaaaaaaaaaaaaaaaaaa%&port=17548"
                ));

                assert_names_no_source_path(&message);
                assert_eq!(
                    message,
                    "invalid param value aaaaaaaaaaaaaaaaaaa% for peer_id: a '%' must be followed by two hexadecimal digits"
                );
            }

            #[test]
            fn it_should_name_a_short_peer_id_and_the_expected_length_and_no_source_path() {
                let message = rejection_message(&format!("info_hash={VALID_INFO_HASH}&peer_id=-qB0000000000000000&port=17548"));

                assert_names_no_source_path(&message);
                assert_eq!(
                    message,
                    "invalid param value -qB0000000000000000 for peer_id: it must percent-decode to exactly 20 bytes"
                );
            }
        }

        /// The query string a client sends. The examples expect literal texts, so
        /// an error shared by the builder and the parser cannot hide here.
        mod writing_the_query_string {

            use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

            use quickcheck::{Arbitrary, Gen};
            use quickcheck_macros::quickcheck;
            use rstest::rstest;
            use torrust_info_hash::InfoHash;
            use torrust_peer_id::PeerId;

            use crate::v1::query::Query;
            use crate::v1::requests::announce::{Announce, AnnounceBuilder, Compact, Event, NumberOfBytes, PeerIp};

            #[test]
            fn it_should_write_every_param_the_builder_was_given() {
                let announce = AnnounceBuilder::default()
                    .with_info_hash(&InfoHash([0xAA; 20]))
                    .with_peer_id(&PeerId(*b"-RC3000-000000000001"))
                    .with_port(6881)
                    .with_ip(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)))
                    .with_downloaded(1)
                    .with_uploaded(2)
                    .with_left(3)
                    .with_event(Event::Completed)
                    .with_compact(Compact::Accepted)
                    .with_numwant(50)
                    .query();

                let query_string = announce.to_string();

                assert_eq!(
                    query_string,
                    "info_hash=%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA\
                     &peer_id=%2DRC3000%2D000000000001&port=6881&ip=192.0.2.1\
                     &downloaded=1&uploaded=2&left=3&event=completed&compact=1&numwant=50"
                );
            }

            #[test]
            fn it_should_write_only_the_mandatory_params_when_the_optional_ones_are_absent() {
                let announce = Announce {
                    info_hash: InfoHash([0xAA; 20]),
                    peer_id: PeerId(*b"-RC3000-000000000001"),
                    port: 6881,
                    ip: PeerIp::Absent,
                    downloaded: None,
                    uploaded: None,
                    left: None,
                    event: None,
                    compact: None,
                    numwant: None,
                };

                let query_string = announce.to_string();

                assert_eq!(
                    query_string,
                    "info_hash=%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA\
                     &peer_id=%2DRC3000%2D000000000001&port=6881"
                );
            }

            #[test]
            fn it_should_remove_the_compact_param_that_the_builder_already_holds() {
                let builder = AnnounceBuilder::default().with_compact(Compact::Accepted);

                let announce = builder.without_compact().query();

                assert_eq!(announce.compact, None);
            }

            #[rstest]
            #[case::started(Event::Started, "started")]
            #[case::stopped(Event::Stopped, "stopped")]
            #[case::completed(Event::Completed, "completed")]
            #[case::empty(Event::Empty, "empty")]
            fn it_should_write_each_event_as_its_word(#[case] event: Event, #[case] expected: &str) {
                assert_eq!(event.to_string(), expected);
            }

            #[rstest]
            #[case::accepted(Compact::Accepted, "1")]
            #[case::not_accepted(Compact::NotAccepted, "0")]
            fn it_should_write_the_compact_preference_as_one_or_zero(#[case] compact: Compact, #[case] expected: &str) {
                assert_eq!(compact.to_string(), expected);
            }

            /// Any announce a client can send. `PeerIp::DnsName` and
            /// `PeerIp::Invalid` are left out: they do not keep the text they
            /// were read from, so they cannot be written back.
            #[derive(Clone, Debug)]
            struct SendableAnnounce(Announce);

            impl Arbitrary for SendableAnnounce {
                fn arbitrary(g: &mut Gen) -> Self {
                    let ips = [
                        PeerIp::Absent,
                        PeerIp::Empty,
                        PeerIp::Literal(IpAddr::V4(Ipv4Addr::arbitrary(g))),
                        PeerIp::Literal(IpAddr::V6(Ipv6Addr::arbitrary(g))),
                        PeerIp::Literal(IpAddr::V6(Ipv4Addr::arbitrary(g).to_ipv6_mapped())),
                    ];
                    let events = [
                        None,
                        Some(Event::Started),
                        Some(Event::Stopped),
                        Some(Event::Completed),
                        Some(Event::Empty),
                    ];
                    let compacts = [None, Some(Compact::Accepted), Some(Compact::NotAccepted)];

                    Self(Announce {
                        info_hash: InfoHash(std::array::from_fn(|_| u8::arbitrary(g))),
                        peer_id: PeerId(std::array::from_fn(|_| u8::arbitrary(g))),
                        port: u16::arbitrary(g),
                        ip: g.choose(&ips).unwrap().clone(),
                        downloaded: Option::<u64>::arbitrary(g).map(NumberOfBytes::new),
                        uploaded: Option::<u64>::arbitrary(g).map(NumberOfBytes::new),
                        left: Option::<u64>::arbitrary(g).map(NumberOfBytes::new),
                        event: g.choose(&events).unwrap().clone(),
                        compact: g.choose(&compacts).unwrap().clone(),
                        numwant: Option::<u32>::arbitrary(g),
                    })
                }
            }

            #[quickcheck]
            fn it_should_be_read_back_by_the_parser_as_the_same_announce(sendable: SendableAnnounce) -> bool {
                let SendableAnnounce(announce) = sendable;

                let read_back = Announce::try_from(announce.to_string().parse::<Query>().unwrap()).unwrap();

                read_back == announce
            }
        }

        mod when_a_scalar_param_is_repeated {

            use rstest::rstest;

            use crate::v1::query::Query;
            use crate::v1::requests::announce::{
                Announce, COMPACT, DOWNLOADED, EVENT, INFO_HASH, IP, LEFT, NUMWANT, PEER_ID, PORT, ParseAnnounceQueryError,
                SCALAR_PARAMS, UPLOADED,
            };

            const VALID_INFO_HASH: &str = "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0";
            const OTHER_VALID_INFO_HASH: &str = "%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA%AA";
            const VALID_PEER_ID: &str = "-qB00000000000000001";

            /// A valid announce query that carries every scalar param once.
            const ALL_PARAMS_ONCE: &str = "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0\
                &peer_id=-qB00000000000000001&port=17548&downloaded=1&uploaded=2&left=3&event=started&compact=1&numwant=5&ip=192.0.2.1";

            fn parse(raw_query: &str) -> Result<Announce, ParseAnnounceQueryError> {
                Announce::try_from(raw_query.parse::<Query>().unwrap())
            }

            fn assert_refused_naming(result: &Result<Announce, ParseAnnounceQueryError>, expected_param: &str) {
                match result {
                    Err(ParseAnnounceQueryError::RepeatedParam { param_name }) => assert_eq!(param_name, expected_param),
                    other => panic!("expected a repeated param error for {expected_param}, got {other:?}"),
                }
            }

            /// A valid query that carries `param_name` twice, with the first
            /// and the second value given, and every other mandatory param once.
            fn query_repeating(param_name: &str, first: &str, second: &str) -> String {
                let others = [(INFO_HASH, VALID_INFO_HASH), (PEER_ID, VALID_PEER_ID), (PORT, "17548")]
                    .iter()
                    .filter(|(name, _)| *name != param_name)
                    .map(|(name, value)| format!("{name}={value}"))
                    .collect::<Vec<String>>()
                    .join("&");

                format!("{others}&{param_name}={first}&{param_name}={second}")
            }

            #[rstest]
            #[case::info_hash(INFO_HASH, VALID_INFO_HASH, OTHER_VALID_INFO_HASH)]
            #[case::peer_id(PEER_ID, VALID_PEER_ID, "-qB00000000000000002")]
            #[case::port(PORT, "1111", "2222")]
            #[case::downloaded(DOWNLOADED, "1", "2")]
            #[case::uploaded(UPLOADED, "1", "2")]
            #[case::left(LEFT, "1", "2")]
            #[case::event(EVENT, "started", "stopped")]
            #[case::compact(COMPACT, "1", "0")]
            #[case::numwant(NUMWANT, "1", "50")]
            #[case::ip(IP, "192.0.2.1", "192.0.2.2")]
            fn it_should_refuse_a_param_that_appears_twice_with_different_values(
                #[case] param_name: &str,
                #[case] first: &str,
                #[case] second: &str,
            ) {
                let result = parse(&query_repeating(param_name, first, second));

                assert_refused_naming(&result, param_name);
            }

            #[rstest]
            #[case::info_hash(INFO_HASH, VALID_INFO_HASH)]
            #[case::peer_id(PEER_ID, VALID_PEER_ID)]
            #[case::port(PORT, "1111")]
            #[case::downloaded(DOWNLOADED, "1")]
            #[case::uploaded(UPLOADED, "1")]
            #[case::left(LEFT, "1")]
            #[case::event(EVENT, "started")]
            #[case::compact(COMPACT, "1")]
            #[case::numwant(NUMWANT, "1")]
            #[case::ip(IP, "192.0.2.1")]
            fn it_should_refuse_a_param_that_appears_twice_with_identical_values(#[case] param_name: &str, #[case] value: &str) {
                let result = parse(&query_repeating(param_name, value, value));

                assert_refused_naming(&result, param_name);
            }

            #[test]
            fn it_should_name_the_param_and_echo_no_value_in_the_message() {
                let error = parse(&query_repeating(PORT, "SENTINEL-1", "SENTINEL-2")).unwrap_err();

                assert_eq!(error.to_string(), "param port is repeated");
            }

            #[test]
            fn it_should_refuse_the_repeat_before_it_parses_an_invalid_first_value() {
                let result = parse(&query_repeating(PORT, "x", "1"));

                assert_refused_naming(&result, PORT);
            }

            #[test]
            fn it_should_refuse_the_repeat_when_only_the_second_value_is_invalid() {
                let result = parse(&query_repeating(PORT, "1", "x"));

                assert_refused_naming(&result, PORT);
            }

            #[test]
            fn it_should_refuse_the_repeat_when_every_value_is_invalid() {
                let result = parse(&query_repeating(PORT, "x", "y"));

                assert_refused_naming(&result, PORT);
            }

            #[test]
            fn it_should_name_the_first_repeated_param_in_the_order_of_the_scalar_set() {
                let raw_query = format!("info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port=1&port=2&left=1&left=2");

                assert_refused_naming(&parse(&raw_query), PORT);
            }

            #[test]
            fn it_should_name_the_first_repeated_param_of_the_scalar_set_whatever_the_order_in_the_query() {
                let raw_query = format!("left=1&left=2&info_hash={VALID_INFO_HASH}&peer_id={VALID_PEER_ID}&port=1&port=2");

                assert_refused_naming(&parse(&raw_query), PORT);
            }

            #[test]
            fn it_should_refuse_the_repeat_before_it_reports_a_missing_mandatory_param() {
                let raw_query = format!("info_hash={VALID_INFO_HASH}&port=1&port=2");

                assert_refused_naming(&parse(&raw_query), PORT);
            }

            #[test]
            fn it_should_refuse_a_repeated_info_hash_when_one_value_is_not_twenty_bytes() {
                let raw_query = format!("info_hash={VALID_INFO_HASH}&info_hash=0123456789&peer_id={VALID_PEER_ID}&port=17548");

                assert_refused_naming(&parse(&raw_query), INFO_HASH);
            }

            #[test]
            fn it_should_accept_an_unknown_param_that_appears_twice() {
                let raw_query = format!("{ALL_PARAMS_ONCE}&foo=1&foo=2");

                assert!(parse(&raw_query).is_ok());
            }

            #[test]
            fn it_should_accept_every_scalar_param_when_each_appears_once() {
                assert!(parse(ALL_PARAMS_ONCE).is_ok());
            }

            #[test]
            fn it_should_refuse_every_param_of_the_scalar_set_when_it_is_repeated() {
                for param_name in SCALAR_PARAMS {
                    let result = parse(&format!("{param_name}=1&{param_name}=2"));

                    assert_refused_naming(&result, param_name);
                }
            }

            #[test]
            fn it_should_have_exactly_the_ten_params_the_announce_reads_in_the_scalar_set() {
                let mut expected = vec![
                    "info_hash",
                    "peer_id",
                    "port",
                    "downloaded",
                    "uploaded",
                    "left",
                    "event",
                    "compact",
                    "numwant",
                    "ip",
                ];
                let mut actual = SCALAR_PARAMS.to_vec();
                expected.sort_unstable();
                actual.sort_unstable();

                assert_eq!(actual, expected);
            }
        }

        mod when_a_number_of_bytes_param_is_parsed {

            use rstest::rstest;

            use crate::v1::query::Query;
            use crate::v1::requests::announce::{
                Announce, DOWNLOADED, INFO_HASH, LEFT, NumberOfBytes, PEER_ID, PORT, ParseAnnounceQueryError, UPLOADED,
            };

            /// Parses a valid announce query plus one byte-count param.
            fn announce_with(param_name: &str, param_value: &str) -> Result<Announce, ParseAnnounceQueryError> {
                let raw_query = Query::from(vec![
                    (INFO_HASH, "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0"),
                    (PEER_ID, "-RC3000-000000000001"),
                    (PORT, "17548"),
                    (param_name, param_value),
                ])
                .to_string();

                Announce::try_from(raw_query.parse::<Query>().unwrap())
            }

            fn number_of_bytes_in(announce: &Announce, param_name: &str) -> Option<NumberOfBytes> {
                match param_name {
                    DOWNLOADED => announce.downloaded,
                    UPLOADED => announce.uploaded,
                    LEFT => announce.left,
                    other => panic!("`{other}` is not a byte-count param"),
                }
            }

            #[rstest]
            #[case::downloaded(DOWNLOADED)]
            #[case::uploaded(UPLOADED)]
            #[case::left(LEFT)]
            fn it_should_reject_a_negative_value(#[case] param_name: &str) {
                let result = announce_with(param_name, "-1");

                assert!(matches!(
                    result,
                    Err(ParseAnnounceQueryError::InvalidParam {
                        param_name: rejected_param,
                        param_value,
                        ..
                    }) if rejected_param == param_name && param_value == "-1"
                ));
            }

            #[rstest]
            #[case::downloaded(DOWNLOADED)]
            #[case::uploaded(UPLOADED)]
            #[case::left(LEFT)]
            fn it_should_accept_zero(#[case] param_name: &str) {
                let announce = announce_with(param_name, "0").unwrap();

                assert_eq!(number_of_bytes_in(&announce, param_name), Some(NumberOfBytes::new(0)));
            }

            #[rstest]
            #[case::downloaded(DOWNLOADED)]
            #[case::uploaded(UPLOADED)]
            #[case::left(LEFT)]
            fn it_should_accept_the_largest_unsigned_64_bit_value(#[case] param_name: &str) {
                let announce = announce_with(param_name, "18446744073709551615").unwrap();

                assert_eq!(number_of_bytes_in(&announce, param_name), Some(NumberOfBytes::new(u64::MAX)));
            }

            #[rstest]
            #[case::downloaded(DOWNLOADED)]
            #[case::uploaded(UPLOADED)]
            #[case::left(LEFT)]
            fn it_should_reject_a_value_above_the_largest_unsigned_64_bit_value(#[case] param_name: &str) {
                let result = announce_with(param_name, "18446744073709551616");

                assert!(matches!(
                    result,
                    Err(ParseAnnounceQueryError::InvalidParam {
                        param_name: rejected_param,
                        param_value,
                        ..
                    }) if rejected_param == param_name && param_value == "18446744073709551616"
                ));
            }

            // Leading `+` signs and leading zeros are accepted as is (maintainer decision Q3 of issue #3192,
            // finding F5): `u64::from_str` allows both.
            #[rstest]
            #[case::downloaded(DOWNLOADED)]
            #[case::uploaded(UPLOADED)]
            #[case::left(LEFT)]
            fn it_should_accept_a_leading_plus_sign(#[case] param_name: &str) {
                let announce = announce_with(param_name, "+16384").unwrap();

                assert_eq!(number_of_bytes_in(&announce, param_name), Some(NumberOfBytes::new(16_384)));
            }

            #[rstest]
            #[case::downloaded(DOWNLOADED)]
            #[case::uploaded(UPLOADED)]
            #[case::left(LEFT)]
            fn it_should_accept_leading_zeros(#[case] param_name: &str) {
                let announce = announce_with(param_name, "0016384").unwrap();

                assert_eq!(number_of_bytes_in(&announce, param_name), Some(NumberOfBytes::new(16_384)));
            }

            #[rstest]
            #[case::downloaded(DOWNLOADED)]
            #[case::uploaded(UPLOADED)]
            #[case::left(LEFT)]
            fn it_should_reject_a_non_numeric_value(#[case] param_name: &str) {
                let result = announce_with(param_name, "ten");

                assert!(matches!(
                    result,
                    Err(ParseAnnounceQueryError::InvalidParam {
                        param_name: rejected_param,
                        param_value,
                        ..
                    }) if rejected_param == param_name && param_value == "ten"
                ));
            }
        }
    }
}
