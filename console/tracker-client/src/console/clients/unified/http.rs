use std::net::{IpAddr, SocketAddr};
use std::str::FromStr;
use std::time::Duration;

use anyhow::{Context, bail};
use bencode2json::try_bencode_to_json;
use clap::{Subcommand, ValueEnum};
use reqwest::Url;
use torrust_info_hash::InfoHash;
use torrust_peer_id::PeerId;
use torrust_tracker_client::http::client::Client;
use torrust_tracker_client::http::client::redaction::request_error_text;
use torrust_tracker_http_protocol::v1::requests::announce::{AnnounceBuilder, Compact, Event};
use torrust_tracker_http_protocol::v1::requests::scrape_builder;
use torrust_tracker_http_protocol::v1::responses::announce::deserialization::{
    CompactPeer, CompactPeersError, DeserializedCompact, DeserializedCompactParsed, DeserializedNormal,
};
use torrust_tracker_http_protocol::v1::responses::scrape::deserialization;

use super::app::OutputFormat;
use super::{output, scrape};
use crate::DEFAULT_NETWORK_TIMEOUT;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum CliEvent {
    Started,
    Stopped,
    Completed,
}

impl From<CliEvent> for Event {
    fn from(value: CliEvent) -> Self {
        match value {
            CliEvent::Started => Self::Started,
            CliEvent::Stopped => Self::Stopped,
            CliEvent::Completed => Self::Completed,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum CliCompact {
    #[value(name = "0")]
    NotAccepted,
    #[value(name = "1")]
    Accepted,
}

impl From<CliCompact> for Compact {
    fn from(value: CliCompact) -> Self {
        match value {
            CliCompact::NotAccepted => Self::NotAccepted,
            CliCompact::Accepted => Self::Accepted,
        }
    }
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Announce {
        tracker_url: String,
        info_hash: String,
        #[arg(long)]
        event: Option<CliEvent>,
        #[arg(long)]
        uploaded: Option<u64>,
        #[arg(long)]
        downloaded: Option<u64>,
        #[arg(long)]
        left: Option<u64>,
        #[arg(long, value_parser = parse_non_zero_port)]
        port: Option<u16>,
        #[arg(long = "ip")]
        ip: Option<IpAddr>,
        #[arg(long = "peer-id", value_parser = parse_peer_id)]
        peer_id: Option<PeerId>,
        #[arg(long, value_enum)]
        compact: Option<CliCompact>,
        #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
        format: OutputFormat,
    },
    Scrape {
        tracker_url: String,
        info_hashes: Vec<String>,
        #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
        format: OutputFormat,
    },
}

struct AnnounceOptions {
    tracker_url: String,
    info_hash: String,
    event: Option<CliEvent>,
    uploaded: Option<u64>,
    downloaded: Option<u64>,
    left: Option<u64>,
    port: Option<u16>,
    ip: Option<IpAddr>,
    peer_id: Option<PeerId>,
    compact: Option<CliCompact>,
    output_format: OutputFormat,
}

/// # Errors
///
/// Returns an error if the command fails.
pub async fn run(command: Command) -> anyhow::Result<()> {
    match command {
        Command::Announce {
            tracker_url,
            info_hash,
            event,
            uploaded,
            downloaded,
            left,
            port,
            ip,
            peer_id,
            compact,
            format,
        } => {
            announce_command(
                AnnounceOptions {
                    tracker_url,
                    info_hash,
                    event,
                    uploaded,
                    downloaded,
                    left,
                    port,
                    ip,
                    peer_id,
                    compact,
                    output_format: format,
                },
                DEFAULT_NETWORK_TIMEOUT,
            )
            .await?;
        }
        Command::Scrape {
            tracker_url,
            info_hashes,
            format,
        } => {
            scrape_command(&tracker_url, &info_hashes, format, DEFAULT_NETWORK_TIMEOUT).await?;
        }
    }

    Ok(())
}

async fn announce_command(options: AnnounceOptions, timeout: Duration) -> anyhow::Result<()> {
    let base_url = parse_and_validate_tracker_url(&options.tracker_url)?;
    let info_hash = InfoHash::from_str(&options.info_hash).map_err(|_| {
        anyhow::anyhow!(
            "invalid infohash `{}`. Example infohash: `9c38422213e30bff212b30c360d26f9a02136422`",
            options.info_hash
        )
    })?;

    let mut query_builder = AnnounceBuilder::with_default_values().with_info_hash(&info_hash);

    if let Some(event) = options.event {
        query_builder = query_builder.with_event(event.into());
    }
    if let Some(uploaded) = options.uploaded {
        query_builder = query_builder.with_uploaded(uploaded);
    }
    if let Some(downloaded) = options.downloaded {
        query_builder = query_builder.with_downloaded(downloaded);
    }
    if let Some(left) = options.left {
        query_builder = query_builder.with_left(left);
    }
    if let Some(port) = options.port {
        query_builder = query_builder.with_port(port);
    }
    if let Some(ip) = options.ip {
        query_builder = query_builder.with_ip(ip);
    }
    if let Some(peer_id) = options.peer_id {
        query_builder = query_builder.with_peer_id(&peer_id);
    }
    if let Some(compact) = options.compact {
        query_builder = query_builder.with_compact(compact.into());
    }

    let response = Client::new(base_url, timeout)?.announce(&query_builder.query()).await?;

    let body = read_body(response).await?;

    let json = if let Ok(announce_response) = serde_bencode::from_bytes::<DeserializedNormal>(&body) {
        serialize_json(&announce_response, options.output_format).context("failed to serialize announce response into JSON")?
    } else if let Ok(compact_response) = serde_bencode::from_bytes::<DeserializedCompact>(&body) {
        let decoded = match CompactAnnounceOutput::try_from(compact_response) {
            Ok(decoded) => decoded,
            Err(error) => {
                output::write_diagnostic(&undecodable_compact_peers_record(&error));

                bail!("invalid compact peer list in announce response from tracker")
            }
        };

        serialize_json(&decoded, options.output_format).context("failed to serialize compact announce response into JSON")?
    } else {
        output::write_diagnostic(&unrecognized_response_record("announce", &body));

        bail!("unrecognized announce response from tracker")
    };

    output::write_result(&json).context("failed to write the announce result to stdout")
}

/// The JSON printed for a compact announce response: the decoded peers as `ip:port` strings,
/// IPv4 peers first, then IPv6 peers (in bracket form).
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
struct CompactAnnounceOutput {
    complete: u32,
    incomplete: u32,
    interval: u32,
    #[serde(rename = "min interval")]
    min_interval: u32,
    peers: Vec<String>,
}

impl TryFrom<DeserializedCompact> for CompactAnnounceOutput {
    type Error = CompactPeersError;

    fn try_from(compact: DeserializedCompact) -> Result<Self, Self::Error> {
        let parsed = DeserializedCompactParsed::try_from(compact)?;

        Ok(Self {
            complete: parsed.complete,
            incomplete: parsed.incomplete,
            interval: parsed.interval,
            min_interval: parsed.min_interval,
            peers: parsed
                .peers
                .peers()
                .iter()
                .map(|peer| peer_address(peer).to_string())
                .collect(),
        })
    }
}

const fn peer_address(peer: &CompactPeer) -> SocketAddr {
    match peer {
        CompactPeer::V4(data) => SocketAddr::new(IpAddr::V4(data.ip), data.port),
        CompactPeer::V6(data) => SocketAddr::new(IpAddr::V6(data.ip), data.port),
    }
}

/// The stderr record for a compact response whose peer list ends with a partial entry. Stdout
/// stays empty: the command failed.
fn undecodable_compact_peers_record(error: &CompactPeersError) -> String {
    serde_json::json!({
        "kind": "invalid_compact_peers",
        "protocol": "http",
        "command": "announce",
        "error": error.to_string(),
    })
    .to_string()
}

async fn scrape_command(
    tracker_url: &str,
    info_hashes: &[String],
    output_format: OutputFormat,
    timeout: Duration,
) -> anyhow::Result<()> {
    let base_url = parse_and_validate_tracker_url(tracker_url)?;

    let query = scrape_builder::Query::try_from(info_hashes).context("failed to parse infohashes")?;

    let response = Client::new(base_url, timeout)?.scrape(&query).await?;

    let body = read_body(response).await?;

    let Ok(scrape_response) = deserialization::Response::try_from_bencoded(&body) else {
        output::write_diagnostic(&unrecognized_response_record("scrape", &body));

        bail!("unrecognized scrape response from tracker")
    };

    let json = serialize_json(&scrape_response, output_format).context("failed to serialize scrape response into JSON")?;

    if let Some(warning) = scrape::truncation_warning(scrape::distinct_count(&query.info_hash), scrape_response.files.len()) {
        output::write_diagnostic(&warning);
    }

    output::write_result(&json).context("failed to write the scrape result to stdout")
}

/// Reads the whole response body. A failed read is reported without the `reqwest` error text,
/// which carries the request URL with the tracker key.
async fn read_body(response: reqwest::Response) -> anyhow::Result<hyper::body::Bytes> {
    response
        .bytes()
        .await
        .map_err(|err| anyhow::anyhow!("Failed to read the response body: {}", request_error_text(&err)))
}

fn parse_peer_id(peer_id_str: &str) -> anyhow::Result<PeerId> {
    let bytes = peer_id_str.as_bytes();
    if bytes.len() != 20 {
        return Err(anyhow::anyhow!(
            "peer-id must be exactly 20 bytes, got {} bytes for `{peer_id_str}`",
            bytes.len()
        ));
    }

    let mut arr = [0_u8; 20];
    arr.copy_from_slice(bytes);

    Ok(PeerId(arr))
}

fn parse_non_zero_port(port_str: &str) -> anyhow::Result<u16> {
    let port = u16::from_str(port_str).with_context(|| format!("invalid port value: `{port_str}`"))?;

    if port == 0 {
        anyhow::bail!("port must be greater than zero")
    }

    Ok(port)
}

fn parse_and_validate_tracker_url(tracker_url: &str) -> anyhow::Result<Url> {
    let url = Url::parse(tracker_url).context("failed to parse HTTP tracker base URL")?;

    validate_tracker_url_parts(&url)?;

    Ok(url)
}

fn validate_tracker_url_parts(url: &Url) -> anyhow::Result<()> {
    if url.query().is_some() || url.fragment().is_some() {
        bail!(
            "invalid tracker URL input: include only scheme, host, optional port, and optional path. Do not include query or fragment. Pass tracker request params using dedicated CLI arguments"
        );
    }

    Ok(())
}

/// The stderr record for a response the client cannot decode. Stdout stays empty: the command
/// failed. The body is the bencoded response as JSON, or its raw bytes when it is not bencode.
fn unrecognized_response_record(command: &str, body: &[u8]) -> String {
    let body = try_bencode_to_json(body)
        .ok()
        .and_then(|json| serde_json::from_str::<serde_json::Value>(&json).ok())
        .unwrap_or_else(|| serde_json::json!({ "raw_bytes": body }));

    serde_json::json!({
        "kind": "unrecognized_response",
        "protocol": "http",
        "command": command,
        "body": body,
    })
    .to_string()
}

fn serialize_json<T: serde::Serialize>(value: &T, output_format: OutputFormat) -> anyhow::Result<String> {
    if output_format.is_pretty() {
        serde_json::to_string_pretty(value).context("failed to serialize pretty JSON")
    } else {
        serde_json::to_string(value).context("failed to serialize JSON")
    }
}

#[cfg(test)]
mod tests {
    use reqwest::Url;
    use serde::Serialize;

    use super::{
        CompactAnnounceOutput, DeserializedCompact, parse_and_validate_tracker_url, serialize_json,
        undecodable_compact_peers_record, validate_tracker_url_parts,
    };
    use crate::console::clients::unified::app::OutputFormat;

    #[derive(Serialize)]
    struct Sample {
        seeders: i32,
        leechers: i32,
    }

    #[test]
    fn it_should_serialize_json_output() {
        let data = Sample { seeders: 1, leechers: 2 };

        let json = serialize_json(&data, OutputFormat::Json).expect("it should serialize compact JSON");

        assert_eq!(json, "{\"seeders\":1,\"leechers\":2}");
    }

    #[test]
    fn it_should_serialize_text_output_as_pretty_json() {
        let data = Sample { seeders: 1, leechers: 2 };

        let json = serialize_json(&data, OutputFormat::Text).expect("it should serialize pretty JSON");

        assert!(json.contains('\n'));
        assert!(json.contains("  \"seeders\": 1"));
        assert!(json.contains("  \"leechers\": 2"));
    }

    #[test]
    fn it_accepts_tracker_url_with_path_and_without_query_or_fragment() {
        let parsed = parse_and_validate_tracker_url("https://tracker.example.com/announce");

        assert!(parsed.is_ok());
    }

    #[test]
    fn it_rejects_tracker_url_with_query() {
        let parsed = parse_and_validate_tracker_url("https://tracker.example.com/announce?info_hash=abc");

        assert!(parsed.is_err());
    }

    #[test]
    fn it_rejects_tracker_url_with_fragment() {
        let parsed = parse_and_validate_tracker_url("https://tracker.example.com/announce#details");

        assert!(parsed.is_err());
    }

    #[test]
    fn it_accepts_direct_validation_for_plain_base_url() {
        let url = Url::parse("https://tracker.example.com/").expect("url should parse");

        let result = validate_tracker_url_parts(&url);

        assert!(result.is_ok());
    }

    fn compact(peers: Vec<u8>, peers6: Vec<u8>) -> DeserializedCompact {
        DeserializedCompact {
            complete: 1,
            incomplete: 2,
            interval: 120,
            min_interval: 60,
            peers,
            peers6,
        }
    }

    #[test]
    fn it_should_print_the_decoded_compact_peers_as_socket_addresses_ipv4_first() {
        let mut peers6 = vec![0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        peers6.extend_from_slice(&8081u16.to_be_bytes());

        let output = CompactAnnounceOutput::try_from(compact(vec![126, 0, 0, 1, 0x1F, 0x90], peers6)).unwrap();

        assert_eq!(
            serialize_json(&output, OutputFormat::Json).unwrap(),
            r#"{"complete":1,"incomplete":2,"interval":120,"min interval":60,"peers":["126.0.0.1:8080","[2001:db8::1]:8081"]}"#
        );
    }

    #[test]
    fn it_should_print_an_empty_peer_list_for_a_compact_response_without_peers() {
        let output = CompactAnnounceOutput::try_from(compact(vec![], vec![])).unwrap();

        assert!(
            serialize_json(&output, OutputFormat::Json)
                .unwrap()
                .ends_with(r#""peers":[]}"#)
        );
    }

    #[test]
    fn it_should_fail_on_a_compact_response_with_a_partial_peer_entry() {
        let error = CompactAnnounceOutput::try_from(compact(vec![126, 0, 0, 1, 0x1F, 0x90, 1, 2, 3], vec![])).unwrap_err();

        let record: serde_json::Value = serde_json::from_str(&undecodable_compact_peers_record(&error)).unwrap();

        assert_eq!(record["kind"], "invalid_compact_peers");
        assert_eq!(
            record["error"],
            "Compact peer list `peers` has 9 bytes, which is not a multiple of 6"
        );
    }
}
