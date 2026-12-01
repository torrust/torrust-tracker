//! A whole error, from the outermost message to its root cause, for one log field.
//!
//! The text a client receives for a failure is a fixed sentence (the client error text ADR,
//! `docs/adrs/20261125175726_tell_clients_what_they_can_act_on_and_keep_failure_detail_on_the_server.md`),
//! so the server's event is the only place that can tell an operator why it failed. A `Display` of a
//! library error such as `reqwest::Error` names the kind of failure and the URL, and keeps the cause
//! (a refused connection, a TLS failure) in [`std::error::Error::source`]. [`error_chain`] walks that
//! chain, so the cause reaches the event.
use std::error::Error;

/// The message of `error` followed by the message of each of its sources, separated by `: `.
#[must_use]
pub fn error_chain(error: &(dyn Error + 'static)) -> String {
    let mut chain = error.to_string();
    let mut source = error.source();

    while let Some(cause) = source {
        chain.push_str(": ");
        chain.push_str(&cause.to_string());
        source = cause.source();
    }

    chain
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fmt;

    use super::error_chain;

    #[derive(Debug)]
    struct Layer {
        message: &'static str,
        cause: Option<Box<Self>>,
    }

    impl fmt::Display for Layer {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(self.message)
        }
    }

    impl Error for Layer {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            self.cause.as_deref().map(|cause| cause as &(dyn Error + 'static))
        }
    }

    #[test]
    fn it_should_give_the_message_alone_for_an_error_without_a_source() {
        let error = Layer {
            message: "error sending request",
            cause: None,
        };

        assert_eq!(error_chain(&error), "error sending request");
    }

    #[test]
    fn it_should_follow_every_source_down_to_the_root_cause() {
        let error = Layer {
            message: "error sending request for url (http://127.0.0.1:1/health_check)",
            cause: Some(Box::new(Layer {
                message: "client error (Connect)",
                cause: Some(Box::new(Layer {
                    message: "Connection refused (os error 111)",
                    cause: None,
                })),
            })),
        };

        assert_eq!(
            error_chain(&error),
            "error sending request for url (http://127.0.0.1:1/health_check): client error (Connect): Connection refused (os error 111)"
        );
    }
}
