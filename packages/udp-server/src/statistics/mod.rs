//! UDP tracker server statistics.
//!
//! Tracker metrics are collected using a Publisher-Subscribe pattern.
//!
//! [`UdpTrackerServerServices::initialize`](crate::container::UdpTrackerServerServices::initialize)
//! builds the two structs involved:
//!
//! - A statistics event [`Sender`](crate::event::sender::Sender), taken from the services' event bus
//! - A statistics [`Repository`](repository::Repository)
//!
//! The statistics repository is responsible for storing the metrics in memory.
//! The statistics event sender allows sending events related to metrics.
//! There is an event listener that is receiving all the events and processing them with an event handler.
//! Then, the event handler updates the metrics depending on the received event.
//!
//! For example, when a connect request is accepted, the server sends
//! [`Event::UdpRequestAccepted`](crate::event::Event::UdpRequestAccepted) with
//! [`UdpRequestKind::Connect`](crate::event::UdpRequestKind::Connect):
//!
//! ```rust,ignore
//! let result = event_sender.send(Event::UdpRequestAccepted { .. }).await;
//! ```
//!
//! Eventually the counter for accepted UDP connect requests from IPv4 peers will be increased.
//! [`Metrics::udp4_connect_requests_accepted_total`] reads that counter.
pub mod event;
pub mod metrics;
pub mod repository;

use metrics::Metrics;
use torrust_metrics::metric::description::MetricDescription;
use torrust_metrics::metric_name;
use torrust_metrics::unit::Unit;

pub const UDP_TRACKER_SERVER_REQUESTS_ABORTED_TOTAL: &str = "udp_tracker_server_requests_aborted_total";
pub const UDP_TRACKER_SERVER_REQUESTS_BANNED_TOTAL: &str = "udp_tracker_server_requests_banned_total";
pub const UDP_TRACKER_SERVER_REQUESTS_DISCARDED_TOTAL: &str = "udp_tracker_server_requests_discarded_total";
pub const UDP_TRACKER_SERVER_IPS_BANNED_TOTAL: &str = "udp_tracker_server_ips_banned_total";
pub const UDP_TRACKER_SERVER_CONNECTION_ID_ERRORS_TOTAL: &str = "udp_tracker_server_connection_id_errors_total";
pub const UDP_TRACKER_SERVER_REQUESTS_RECEIVED_TOTAL: &str = "udp_tracker_server_requests_received_total";
pub const UDP_TRACKER_SERVER_REQUESTS_ACCEPTED_TOTAL: &str = "udp_tracker_server_requests_accepted_total";
pub const UDP_TRACKER_SERVER_RESPONSES_SENT_TOTAL: &str = "udp_tracker_server_responses_sent_total";
pub const UDP_TRACKER_SERVER_ERRORS_TOTAL: &str = "udp_tracker_server_errors_total";
pub const UDP_TRACKER_SERVER_PERFORMANCE_AVG_PROCESSING_TIME_NS: &str = "udp_tracker_server_performance_avg_processing_time_ns";
pub const UDP_TRACKER_SERVER_PERFORMANCE_AVG_PROCESSED_REQUESTS_TOTAL: &str =
    "udp_tracker_server_performance_avg_processed_requests_total";

#[must_use]
pub fn describe_metrics() -> Metrics {
    let mut metrics = Metrics::default();

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_REQUESTS_ABORTED_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new("Total number of UDP requests aborted")),
    );

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_REQUESTS_DISCARDED_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new(
            "Total number of UDP requests discarded at admission (source port zero or connection ID service refusal)",
        )),
    );

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_REQUESTS_BANNED_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new("Total number of UDP requests banned")),
    );

    metrics.metric_collection.describe_gauge(
        &metric_name!(UDP_TRACKER_SERVER_IPS_BANNED_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new(
            "Number of IPs whose connection ID errors exceed the limit (banned unless connection ID validation is disabled)",
        )),
    );

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_CONNECTION_ID_ERRORS_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new("Total number of requests with connection ID errors")),
    );

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_REQUESTS_RECEIVED_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new("Total number of UDP requests received")),
    );

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_REQUESTS_ACCEPTED_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new("Total number of UDP requests accepted")),
    );

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_RESPONSES_SENT_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new("Total number of UDP responses sent")),
    );

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_ERRORS_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new("Total number of errors processing UDP requests")),
    );

    metrics.metric_collection.describe_gauge(
        &metric_name!(UDP_TRACKER_SERVER_PERFORMANCE_AVG_PROCESSING_TIME_NS),
        Some(Unit::Nanoseconds),
        Some(MetricDescription::new("Average time to process a UDP request in nanoseconds")),
    );

    metrics.metric_collection.describe_counter(
        &metric_name!(UDP_TRACKER_SERVER_PERFORMANCE_AVG_PROCESSED_REQUESTS_TOTAL),
        Some(Unit::Count),
        Some(MetricDescription::new(
            "Total number of UDP requests processed for the average performance metrics",
        )),
    );

    metrics
}
