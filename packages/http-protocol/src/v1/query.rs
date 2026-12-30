//! The `Query` struct used to parse and store the URL query parameters.
//!
/// ```text
/// URI = scheme ":" ["//" authority] path ["?" query] ["#" fragment]
/// ```
use std::str::FromStr;

use multimap::MultiMap;
use thiserror::Error;

use crate::v1::echo::echo;

type ParamName = String;
type ParamValue = String;

/// It represents a URL query component.
///
/// ```text
/// URI = scheme ":" ["//" authority] path ["?" query] ["#" fragment]
/// ```
#[derive(Debug)]
pub struct Query {
    /* code-review:
        - Consider using a third-party crate.
        - Conversion from/to string is not deterministic. Params can be in a different order in the query string.
    */
    params: MultiMap<ParamName, NameValuePair>,
}

impl Query {
    /// It returns `Ok(Some(value))` for a URL query param that appears once,
    /// and `Ok(None)` when it does not appear. For example:
    ///
    /// ```rust
    /// use torrust_tracker_http_protocol::v1::query::Query;
    ///
    /// let raw_query = "param1=value1&param2=value2";
    ///
    /// let query = raw_query.parse::<Query>().unwrap();
    ///
    /// assert_eq!(query.get_param("param1").unwrap().unwrap(), "value1");
    /// assert_eq!(query.get_param("param2").unwrap().unwrap(), "value2");
    /// assert_eq!(query.get_param("param3").unwrap(), None);
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`RepeatedParamError`] when the param appears more than once,
    /// whether the values differ or not. It never returns one of several
    /// values: use [`get_param_vec`](Self::get_param_vec) for a param that may
    /// legitimately repeat, such as the `info_hash` of a scrape request.
    ///
    /// ```rust
    /// use torrust_tracker_http_protocol::v1::query::{Query, RepeatedParamError};
    ///
    /// let query = "param1=value1&param1=value1".parse::<Query>().unwrap();
    ///
    /// assert_eq!(
    ///     query.get_param("param1"),
    ///     Err(RepeatedParamError { param_name: "param1".to_string() })
    /// );
    /// ```
    pub fn get_param(&self, name: &str) -> Result<Option<String>, RepeatedParamError> {
        match self.params.get_vec(name) {
            None => Ok(None),
            Some(pairs) if pairs.len() > 1 => Err(RepeatedParamError {
                param_name: name.to_owned(),
            }),
            Some(pairs) => Ok(pairs.first().map(|pair| pair.value.clone())),
        }
    }

    /// Returns all the param values as a vector.
    ///
    /// ```rust
    /// use torrust_tracker_http_protocol::v1::query::Query;
    ///
    /// let query = "param1=value1&param1=value2".parse::<Query>().unwrap();
    ///
    /// assert_eq!(
    ///     query.get_param_vec("param1"),
    ///     Some(vec!["value1".to_string(), "value2".to_string()])
    /// );
    /// ```
    ///
    /// Returns all the param values as a vector even if it has only one value.
    ///
    /// ```rust
    /// use torrust_tracker_http_protocol::v1::query::Query;
    ///
    /// let query = "param1=value1".parse::<Query>().unwrap();
    ///
    /// assert_eq!(
    ///     query.get_param_vec("param1"), Some(vec!["value1".to_string()])
    /// );
    /// ```
    #[must_use]
    pub fn get_param_vec(&self, name: &str) -> Option<Vec<String>> {
        self.params.get_vec(name).map(|pairs| {
            let mut param_values = vec![];
            for pair in pairs {
                param_values.push(pair.value.clone());
            }
            param_values
        })
    }
}

/// The error of [`Query::get_param`] when a param appears more than once.
///
/// It names the param and carries no value: the message reaches the client
/// and the values are not echoed back.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[error("param {param_name} is repeated")]
pub struct RepeatedParamError {
    /// The name of the param that appears more than once.
    pub param_name: String,
}

/// This error can be returned when parsing a [`Query`]
/// from a string.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ParseQueryError {
    /// Invalid URL query param. For example: `"name=value=value"`. It contains
    /// an unescaped `=` character.
    #[error("malformed query param {}", echo(raw_param))]
    InvalidParam { raw_param: String },
}

impl FromStr for Query {
    type Err = ParseQueryError;

    fn from_str(raw_query: &str) -> Result<Self, Self::Err> {
        let mut params: MultiMap<ParamName, NameValuePair> = MultiMap::new();

        let raw_params = raw_query.trim().trim_start_matches('?').split('&').collect::<Vec<&str>>();

        for raw_param in raw_params {
            let pair: NameValuePair = raw_param.parse()?;
            let param_name = pair.name.clone();
            params.insert(param_name, pair);
        }

        Ok(Self { params })
    }
}

impl From<Vec<(&str, &str)>> for Query {
    fn from(raw_params: Vec<(&str, &str)>) -> Self {
        let mut params: MultiMap<ParamName, NameValuePair> = MultiMap::new();

        for raw_param in raw_params {
            params.insert(raw_param.0.to_owned(), NameValuePair::new(raw_param.0, raw_param.1));
        }

        Self { params }
    }
}

impl std::fmt::Display for Query {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let query = self
            .params
            .iter_all()
            .map(|param| format!("{}", FieldValuePairSet::from_vec(param.1)))
            .collect::<Vec<String>>()
            .join("&");

        write!(f, "{query}")
    }
}

#[derive(Debug, PartialEq, Clone)]
struct NameValuePair {
    name: ParamName,
    value: ParamValue,
}

impl NameValuePair {
    pub fn new(name: &str, value: &str) -> Self {
        Self {
            name: name.to_owned(),
            value: value.to_owned(),
        }
    }
}

impl FromStr for NameValuePair {
    type Err = ParseQueryError;

    fn from_str(raw_param: &str) -> Result<Self, Self::Err> {
        let pair = raw_param.split('=').collect::<Vec<&str>>();

        if pair.len() != 2 {
            return Err(ParseQueryError::InvalidParam {
                raw_param: raw_param.to_owned(),
            });
        }

        Ok(Self {
            name: pair[0].to_owned(),
            value: pair[1].to_owned(),
        })
    }
}

impl std::fmt::Display for NameValuePair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}={}", self.name, self.value)
    }
}

#[derive(Debug, PartialEq)]
struct FieldValuePairSet {
    pairs: Vec<NameValuePair>,
}

impl FieldValuePairSet {
    fn from_vec(pair_vec: &Vec<NameValuePair>) -> Self {
        let mut pairs: Vec<NameValuePair> = vec![];

        for pair in pair_vec {
            pairs.push(pair.clone());
        }

        Self { pairs }
    }
}

impl std::fmt::Display for FieldValuePairSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let query = self
            .pairs
            .iter()
            .map(|pair| format!("{pair}"))
            .collect::<Vec<String>>()
            .join("&");

        write!(f, "{query}")
    }
}

#[cfg(test)]
mod tests {

    mod url_query {
        use rstest::rstest;

        use crate::test_helpers::assert_names_no_source_path;
        use crate::v1::query::{ParseQueryError, Query};

        #[test]
        fn it_should_parse_the_query_params_from_an_url_query_string() {
            let raw_query =
                "info_hash=%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0&peer_id=-RC3000-000000000001&port=17548";

            let query = raw_query.parse::<Query>().unwrap();

            assert_eq!(
                query.get_param("info_hash").unwrap().unwrap(),
                "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0"
            );
            assert_eq!(query.get_param("peer_id").unwrap().unwrap(), "-RC3000-000000000001");
            assert_eq!(query.get_param("port").unwrap().unwrap(), "17548");
        }

        #[test]
        fn it_should_be_instantiated_from_a_string_pair_vector() {
            let query = Query::from(vec![("param1", "value1"), ("param2", "value2")]);

            assert_eq!(query.get_param("param1").unwrap(), Some("value1".to_string()));
            assert_eq!(query.get_param("param2").unwrap(), Some("value2".to_string()));
        }

        mod a_scalar_param {
            use crate::v1::query::{Query, RepeatedParamError};

            fn repeated(param_name: &str) -> RepeatedParamError {
                RepeatedParamError {
                    param_name: param_name.to_owned(),
                }
            }

            #[test]
            fn it_should_return_the_value_of_a_param_that_appears_once() {
                let query = "port=1111".parse::<Query>().unwrap();

                assert_eq!(query.get_param("port"), Ok(Some("1111".to_string())));
            }

            #[test]
            fn it_should_return_nothing_for_a_param_that_does_not_appear() {
                let query = "port=1111".parse::<Query>().unwrap();

                assert_eq!(query.get_param("left"), Ok(None));
            }

            #[test]
            fn it_should_refuse_a_param_that_appears_twice_with_different_values() {
                let query = "port=1111&port=2222".parse::<Query>().unwrap();

                assert_eq!(query.get_param("port"), Err(repeated("port")));
            }

            #[test]
            fn it_should_refuse_a_param_that_appears_twice_with_identical_values() {
                let query = "port=1111&port=1111".parse::<Query>().unwrap();

                assert_eq!(query.get_param("port"), Err(repeated("port")));
            }

            #[test]
            fn it_should_refuse_a_param_that_appears_three_times() {
                let query = "port=1&port=2&port=3".parse::<Query>().unwrap();

                assert_eq!(query.get_param("port"), Err(repeated("port")));
            }

            #[test]
            fn it_should_refuse_a_param_whose_repeats_are_not_adjacent() {
                let query = "a=1&b=2&a=3".parse::<Query>().unwrap();

                assert_eq!(query.get_param("a"), Err(repeated("a")));
            }

            #[test]
            fn it_should_still_return_a_single_param_next_to_a_repeated_one() {
                let query = "a=1&b=2&a=3".parse::<Query>().unwrap();

                assert_eq!(query.get_param("b"), Ok(Some("2".to_string())));
            }

            #[test]
            fn it_should_refuse_a_param_that_appears_twice_with_empty_values() {
                let query = "port=&port=".parse::<Query>().unwrap();

                assert_eq!(query.get_param("port"), Err(repeated("port")));
            }

            #[test]
            fn it_should_refuse_a_param_that_appears_twice_with_one_empty_and_one_non_empty_value() {
                let query = "port=&port=1111".parse::<Query>().unwrap();

                assert_eq!(query.get_param("port"), Err(repeated("port")));
            }

            #[test]
            fn it_should_not_treat_names_that_differ_only_in_case_as_the_same_param() {
                let query = "Port=1111&port=2222".parse::<Query>().unwrap();

                assert_eq!(query.get_param("port"), Ok(Some("2222".to_string())));
                assert_eq!(query.get_param("Port"), Ok(Some("1111".to_string())));
            }

            #[test]
            fn it_should_compare_param_names_as_written_without_percent_decoding_them() {
                // `po%72t` is `port` once percent-decoded. The query groups
                // names as written, so these are two different params.
                let query = "po%72t=1111&port=2222".parse::<Query>().unwrap();

                assert_eq!(query.get_param("port"), Ok(Some("2222".to_string())));
            }

            #[test]
            fn it_should_still_return_every_value_of_a_repeated_param_as_a_vector() {
                let query = "info_hash=a&info_hash=b&info_hash=c".parse::<Query>().unwrap();

                assert_eq!(
                    query.get_param_vec("info_hash"),
                    Some(vec!["a".to_string(), "b".to_string(), "c".to_string()])
                );
            }

            #[test]
            fn it_should_name_the_repeated_param_and_no_value_in_the_error_message() {
                let query = "port=SENTINEL-1&port=SENTINEL-2".parse::<Query>().unwrap();

                let message = query.get_param("port").unwrap_err().to_string();

                assert_eq!(message, "param port is repeated");
            }

            #[test]
            fn it_should_refuse_a_repeated_param_when_the_query_is_built_from_pairs() {
                let query = Query::from(vec![("port", "1111"), ("port", "2222")]);

                assert_eq!(query.get_param("port"), Err(repeated("port")));
            }
        }

        #[rstest]
        #[case::an_unescaped_equal_sign_in_the_value("name=value=value")]
        #[case::a_name_without_an_equal_sign("flag")]
        fn it_should_fail_naming_the_raw_param_that_is_not_one_name_and_one_value(#[case] raw_param: &str) {
            let error = format!("port=17548&{raw_param}").parse::<Query>().unwrap_err();

            assert!(matches!(
                &error,
                ParseQueryError::InvalidParam { raw_param: rejected } if rejected == raw_param
            ));
        }

        #[test]
        fn it_should_keep_an_empty_value_as_an_empty_string() {
            let query = "ip=".parse::<Query>().unwrap();

            assert_eq!(query.get_param("ip"), Ok(Some(String::new())));
        }

        #[test]
        fn it_should_describe_an_unparsable_param_by_its_raw_text_and_no_source_path() {
            let message = "name=value=value".parse::<Query>().unwrap_err().to_string();

            assert_names_no_source_path(&message);
            assert_eq!(message, "malformed query param name=value=value");
        }

        #[test]
        fn it_should_cut_and_escape_the_raw_param_that_a_message_repeats() {
            // Arrange: a param with an unescaped `=` and a line break, longer than the echo limit.
            let raw_param = format!("name=\n{}=x", "v".repeat(100));

            // Act
            let message = raw_param.parse::<Query>().unwrap_err().to_string();

            // Assert
            assert_eq!(message, format!("malformed query param name=\\n{}...", "v".repeat(58)));
        }

        #[test]
        fn it_should_ignore_the_preceding_question_mark_if_it_exists() {
            let raw_query = "?name=value";

            let query = raw_query.parse::<Query>().unwrap();

            assert_eq!(query.get_param("name").unwrap(), Some("value".to_string()));
        }

        #[test]
        fn it_should_trim_whitespaces() {
            let raw_query = " name=value ";

            let query = raw_query.parse::<Query>().unwrap();

            assert_eq!(query.get_param("name").unwrap(), Some("value".to_string()));
        }

        mod it_should_allow_more_than_one_value_for_the_same_param {
            use crate::v1::query::Query;

            #[test]
            fn when_instantiated_from_a_vector() {
                let query = Query::from(vec![("param1", "value1"), ("param1", "value2")]);

                assert_eq!(
                    query.get_param_vec("param1"),
                    Some(vec!["value1".to_string(), "value2".to_string()])
                );
            }
        }

        mod it_should_be_displayed {
            use crate::v1::query::Query;

            #[test]
            fn with_one_param() {
                assert_eq!("param1=value1".parse::<Query>().unwrap().to_string(), "param1=value1");
            }

            // The order of different names is not deterministic (the params are kept in a hash map), so the
            // displayed text is checked by parsing it back.
            #[test]
            fn with_multiple_params() {
                let displayed = "param1=value1&param2=value2".parse::<Query>().unwrap().to_string();

                let query = displayed.parse::<Query>().unwrap();

                assert_eq!(query.get_param("param1"), Ok(Some("value1".to_string())));
                assert_eq!(query.get_param("param2"), Ok(Some("value2".to_string())));
            }

            #[test]
            fn with_multiple_values_for_the_same_param_in_the_order_they_were_given() {
                let query = "param1=value1&param1=value2".parse::<Query>().unwrap().to_string();

                assert_eq!(query, "param1=value1&param1=value2");
            }
        }

        /// The query is the entry of every byte an unauthenticated client sends. This property stands in for
        /// a fuzz target (issue #3192, maintainer decision Q2): whatever the text, parsing it as a query, then
        /// as an announce and as a scrape, and describing any error, returns instead of panicking.
        mod whatever_the_text_of_the_query {
            use quickcheck::{Arbitrary, Gen};
            use quickcheck_macros::quickcheck;

            use crate::v1::query::Query;
            use crate::v1::requests::announce::Announce;
            use crate::v1::requests::scrape::Scrape;

            /// An announce in which every param is valid. The generator replaces one value of it, so that each
            /// param's own parser receives untrusted text instead of the query being refused before it.
            const VALID_ANNOUNCE: &[(&str, &str)] = &[
                ("info_hash", "%3B%24U%04%CF%5F%11%BB%DB%E1%20%1C%EAjk%F4Z%EE%1B%C0"),
                ("peer_id", "-RC3000-000000000001"),
                ("port", "17548"),
                ("downloaded", "0"),
                ("uploaded", "0"),
                ("left", "0"),
                ("event", "started"),
                ("compact", "1"),
                ("numwant", "50"),
                ("ip", "2.137.87.41"),
            ];

            const SEPARATORS: &[&str] = &["&", "=", "?"];

            /// Pieces that matter to the parsers of the values: escapes (valid, cut and invalid), signs, digits,
            /// letters, address characters, whitespace and non-ASCII characters.
            const PIECES: &[&str] = &[
                "%", "%4", "%41", "%zz", "%FF", "+", "-", "0", "9", "a", "Z", ".", ":", " ", "\n", "é", "✓",
            ];

            #[derive(Clone, Debug)]
            struct UntrustedQuery(String);

            /// Text that mixes the pieces above with any character at all.
            fn untrusted_text(g: &mut Gen) -> String {
                let length = usize::arbitrary(g) % 40;

                (0..length)
                    .map(|_| {
                        if bool::arbitrary(g) {
                            (*g.choose(PIECES).unwrap()).to_string()
                        } else {
                            char::arbitrary(g).to_string()
                        }
                    })
                    .collect()
            }

            /// Untrusted text with separators in any place, for the query parser itself.
            fn query_without_structure(g: &mut Gen) -> String {
                let length = usize::arbitrary(g) % 8;

                (0..length)
                    .flat_map(|_| [untrusted_text(g), (*g.choose(SEPARATORS).unwrap()).to_string()])
                    .collect()
            }

            /// A valid announce with untrusted text as the value of one param, for the parsers of the params.
            fn announce_with_one_untrusted_value(g: &mut Gen) -> String {
                let (untrusted_name, _) = *g.choose(VALID_ANNOUNCE).unwrap();
                let untrusted_value = untrusted_text(g);

                VALID_ANNOUNCE
                    .iter()
                    .map(|&(name, valid_value)| {
                        let value = if name == untrusted_name {
                            &untrusted_value
                        } else {
                            valid_value
                        };
                        format!("{name}={value}")
                    })
                    .collect::<Vec<_>>()
                    .join("&")
            }

            impl Arbitrary for UntrustedQuery {
                fn arbitrary(g: &mut Gen) -> Self {
                    if bool::arbitrary(g) {
                        Self(query_without_structure(g))
                    } else {
                        Self(announce_with_one_untrusted_value(g))
                    }
                }

                fn shrink(&self) -> Box<dyn Iterator<Item = Self>> {
                    Box::new(self.0.shrink().map(Self))
                }
            }

            #[quickcheck]
            fn it_should_never_panic(query: UntrustedQuery) -> bool {
                let UntrustedQuery(text) = query;

                match text.parse::<Query>() {
                    Ok(parsed) => {
                        let _announce = Announce::try_from(parsed).map_err(|error| error.to_string());
                        let _scrape = Scrape::try_from(text.parse::<Query>().unwrap()).map_err(|error| error.to_string());
                    }
                    Err(error) => {
                        let _message = error.to_string();
                    }
                }

                true
            }
        }

        mod param_name_value_pair {
            use crate::v1::query::NameValuePair;

            #[test]
            fn it_should_parse_a_single_query_param() {
                let raw_param = "name=value";

                let param = raw_param.parse::<NameValuePair>().unwrap();

                assert_eq!(
                    param,
                    NameValuePair {
                        name: "name".to_string(),
                        value: "value".to_string(),
                    }
                );
            }

            #[test]
            fn it_should_be_displayed() {
                assert_eq!("name=value".parse::<NameValuePair>().unwrap().to_string(), "name=value");
            }
        }
    }
}
