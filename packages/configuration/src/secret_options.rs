//! A configuration error must not print the value of a secret option.
//!
//! `figment` reports a value of the wrong type with the value itself: a database password written
//! as `987654321` makes TOML read an integer, and the error says
//! ``invalid type: found signed int `987654321`, expected a string``. The error reaches stderr and
//! the log. [`redact_secret_values`] replaces the value in such an error by a fixed text and keeps
//! the option path, the expected type and the source of the value, so the user still learns what to
//! fix.
//!
//! It fails closed: the kinds of error that hold no value are named, and any other kind on a secret
//! option is replaced, also one that `figment` adds later. The rest of a `figment` error holds the
//! option path and metadata of the source (its name, its profile and where it was added), not values.
//!
//! Two things are out of its reach. The path and an unknown option name are always shown, so a secret
//! written as a key is shown. The value of an option that is not a secret is shown too, so a DSN with
//! a password that is written in `core.database.driver`, for example, is shown.
//!
//! A TOML syntax error is different: it has no option path and quotes the whole source line, which
//! can be the line of a secret. Its location is kept and the line is dropped. The loaders report
//! a syntax error as a missing mandatory option today, so this text does not reach a user yet; the
//! redaction keeps it safe when that changes.
use figment::error::{Actual, Kind};

/// The options that hold secrets, as paths in the configuration tree.
///
/// Add an option here when it becomes a `SecretString`. The tests of this module load an invalid
/// value for each entry.
const SECRET_OPTIONS: [&[&str]; 2] = [
    // The database password.
    &["core", "database", "password"],
    // The REST API access tokens, a map of labels to tokens.
    &["http_api", "access_tokens"],
];

/// The database table.
const DATABASE_TABLE: [&str; 2] = ["core", "database"];

/// The options of the database table that are not secrets, as paths below the table.
///
/// Anything else below the table is treated as a secret, also what is below one of these options and
/// is not named here, such as a table written in `driver` or an unknown option of `tls`.
const DATABASE_OPTIONS_THAT_ARE_NOT_SECRETS: [&[&str]; 9] = [
    &["driver"],
    &["path"],
    &["host"],
    &["port"],
    &["user"],
    &["database"],
    &["tls"],
    &["tls", "mode"],
    &["tls", "ca_cert_path"],
];

/// What replaces the value of a secret option in an error.
const NOT_SHOWN: &str = "a value that is not shown because the option is a secret";

/// What replaces an error that can hold the value of a secret option in a way this module does not
/// take apart.
const INVALID_VALUE_NOT_SHOWN: &str = "invalid value, not shown because the option is a secret";

/// What follows the location of a TOML syntax error instead of the source line.
const SOURCE_LINE_NOT_SHOWN: &str = " (the line is not shown: it can hold a secret)";

/// The first line of a TOML syntax error (`TOML parse error at line 2, column 37`).
///
/// The parser quotes the whole offending source line after it, and a syntax error has no option
/// path, so the line can be the one that holds a password or a token. Only the location is kept.
fn toml_syntax_error_location(message: &str) -> Option<&str> {
    message
        .starts_with("TOML parse error")
        .then(|| message.lines().next())
        .flatten()
}

/// Whether the value at `path` is a secret or can contain one.
///
/// An empty path is not one: the error is not about an option, and hiding it would hide every message
/// that has no path.
fn can_hold_a_secret(path: &[String]) -> bool {
    !path.is_empty() && (SECRET_OPTIONS.iter().any(|secret_path| can_reach(path, secret_path)) || is_other_database_option(path))
}

/// Whether the value at `path` can contain the secret at `secret_path`, or be a part of it.
///
/// It can in three cases: `path` is a table that contains the option, and the table was written as
/// something else, such as a string; `path` is the option or is below it; or `path` leaves the way to
/// the option at an array index, because a table can be written as an array of its options in order.
fn can_reach(path: &[String], secret_path: &[&str]) -> bool {
    path.iter()
        .zip(secret_path)
        .find(|(key, secret_key)| key != secret_key)
        .is_none_or(|(key, _)| key.parse::<usize>().is_ok())
}

/// Whether `path` is below the database table and is not one of its options that are not secrets.
fn is_other_database_option(path: &[String]) -> bool {
    let Some((table, option)) = path.split_at_checked(DATABASE_TABLE.len()) else {
        return false;
    };

    table == DATABASE_TABLE
        && !option.is_empty()
        && !DATABASE_OPTIONS_THAT_ARE_NOT_SECRETS
            .iter()
            .any(|not_a_secret| option == *not_a_secret)
}

/// Replaces, in every error of `error`, the value of a secret option with a fixed text.
///
/// The option path, the expected type and the source of the value stay.
#[must_use]
pub fn redact_secret_values(error: figment::Error) -> figment::Error {
    // An error can hold several errors, one per source that failed. Iterating yields them
    // newest first, with the links between them removed, so they are chained again in the same
    // order, starting from the oldest.
    error
        .into_iter()
        .map(redact_one)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .reduce(figment::Error::chain)
        .expect("an error always yields at least itself")
}

fn redact_one(mut error: figment::Error) -> figment::Error {
    if let Kind::Message(message) = &error.kind
        && let Some(location) = toml_syntax_error_location(message)
    {
        error.kind = Kind::Message(format!("{location}{SOURCE_LINE_NOT_SHOWN}"));
        return error;
    }

    if !can_hold_a_secret(&error.path) {
        return error;
    }

    let redacted_kind = match &error.kind {
        Kind::InvalidType(_, expected) => Kind::InvalidType(Actual::Other(NOT_SHOWN.to_string()), expected.clone()),
        Kind::InvalidValue(_, expected) => Kind::InvalidValue(Actual::Other(NOT_SHOWN.to_string()), expected.clone()),
        Kind::Unsupported(_) => Kind::Unsupported(Actual::Other(NOT_SHOWN.to_string())),
        Kind::UnsupportedKey(_, expected) => Kind::UnsupportedKey(Actual::Other(NOT_SHOWN.to_string()), expected.clone()),
        Kind::UnknownVariant(_, expected) => Kind::UnknownVariant(NOT_SHOWN.to_string(), expected),
        // These hold a length, a key name or a file path, not the value.
        Kind::InvalidLength(..)
        | Kind::UnknownField(..)
        | Kind::MissingField(_)
        | Kind::DuplicateField(_)
        | Kind::FileNotFound(_) => return error,
        // The messages about the database table itself are fixed texts of this package, and they tell
        // the user what to fix.
        Kind::Message(_) if error.path == DATABASE_TABLE => return error,
        // Any other kind, also one that `figment` adds later, can hold the value.
        _ => Kind::Message(INVALID_VALUE_NOT_SHOWN.to_string()),
    };
    error.kind = redacted_kind;

    error
}

#[cfg(test)]
mod tests {
    use figment::Figment;
    use figment::error::{Actual, Kind};
    use figment::providers::{Format, Toml};
    use rstest::rstest;

    use super::redact_secret_values;
    use crate::v3_0_0::Configuration;
    use crate::{Error, Info};

    const BASE: &str = r#"
        [metadata]
        schema_version = "3.0.0"

        [logging]
        trace_filter = "info"
    "#;

    const MYSQL_WITHOUT_PASSWORD: &str = r#"
        [core]
        listed = false
        private = false

        [core.database]
        driver = "mysql"
        host = "127.0.0.1"
        user = "db_user"
        database = "torrust"
    "#;

    /// The error of loading `BASE` followed by `options_toml`, without environment overrides.
    fn load_error_for(options_toml: &str) -> Error {
        load_error_with_overrides(options_toml, &[])
    }

    /// The error of loading `BASE` followed by `options_toml`, with only these environment overrides.
    #[allow(
        clippy::result_large_err,
        reason = "figment::Jail::expect_with requires the framework Result callback type"
    )]
    fn load_error_with_overrides(options_toml: &str, overrides: &[(&str, &str)]) -> Error {
        let config_toml = format!("{BASE}\n{options_toml}");
        let mut load_error = None;

        figment::Jail::expect_with(|jail| {
            jail.clear_env();
            for (option, value) in overrides {
                jail.set_env(format!("TORRUST_TRACKER_CONFIG_OVERRIDE_{option}"), value);
            }
            let info = Info {
                config_toml: Some(config_toml),
                config_toml_path: String::new(),
                explicit_config_toml_path: None,
            };
            load_error = Some(Configuration::load(&info).expect_err("the invalid option should be rejected"));
            Ok(())
        });

        load_error.expect("the jail should have run the load")
    }

    /// The `figment` error inside a loading error.
    fn figment_error_in(error: &Error) -> &figment::Error {
        let Error::ConfigError { source } = error else {
            panic!("the error should come from figment: {error}");
        };
        source.downcast_ref().expect("the source should be a figment error")
    }

    #[rstest]
    #[case::a_numeric_database_password(
        "[core]\nlisted = false\nprivate = false\n[core.database]\ndriver = \"mysql\"\nhost = \"127.0.0.1\"\nport = 3306\nuser = \"db_user\"\ndatabase = \"torrust\"\npassword = 987654321\n",
        "987654321",
        "core.database.password"
    )]
    #[case::a_numeric_access_token(
        "[core]\nlisted = false\nprivate = false\n[http_api.access_tokens]\nadmin = 424242\n",
        "424242",
        "http_api.access_tokens.admin"
    )]
    #[case::the_access_tokens_written_as_a_string(
        "[core]\nlisted = false\nprivate = false\n[http_api]\naccess_tokens = \"TestTokenWrittenAsAString01\"\n",
        "TestTokenWrittenAsAString01",
        "http_api.access_tokens"
    )]
    #[case::the_database_written_as_a_dsn(
        "[core]\nlisted = false\nprivate = false\ndatabase = \"mysql://db_user:TestPasswordInTheDsn01@127.0.0.1:3306/torrust\"\n",
        "TestPasswordInTheDsn01",
        "core.database"
    )]
    #[case::the_database_written_as_an_array(
        "[core]\nlisted = false\nprivate = false\ndatabase = [\"mysql://db_user:TestPasswordInTheDsn02@127.0.0.1:3306/torrust\"]\n",
        "TestPasswordInTheDsn02",
        "core.database"
    )]
    #[case::a_table_in_a_database_option_that_is_not_a_secret(
        "[core]\nlisted = false\nprivate = false\n[core.database]\ndriver = { mysql = \"TestPasswordInTheDriver01\" }\n",
        "TestPasswordInTheDriver01",
        "core.database.driver"
    )]
    #[case::a_table_in_the_tls_mode(
        "[core]\nlisted = false\nprivate = false\n[core.database]\ndriver = \"mysql\"\ntls = { mode = { required = \"TestPasswordInTheTlsMode01\" } }\n",
        "TestPasswordInTheTlsMode01",
        "core.database.tls.mode"
    )]
    fn it_should_name_the_option_and_the_expected_type_and_not_print_the_value_of_a_secret_option(
        #[case] options_toml: &str,
        #[case] secret_value: &str,
        #[case] option_path: &str,
    ) {
        let error = load_error_for(options_toml);

        let displayed = error.to_string();
        let debugged = format!("{error:?}");
        assert!(!displayed.contains(secret_value), "the error text holds the secret value");
        assert!(!debugged.contains(secret_value), "the error Debug holds the secret value");
        assert!(
            displayed.contains(option_path),
            "the error should name the option {option_path}: {displayed}"
        );
        assert!(
            displayed.contains("expected"),
            "the error should say what was expected: {displayed}"
        );
    }

    #[test]
    fn it_should_not_print_the_value_of_a_boolean_access_token() {
        let secret_value = "true";

        let error = load_error_for(&format!(
            "[core]\nlisted = false\nprivate = false\n[http_api.access_tokens]\nadmin = {secret_value}\n"
        ));

        let displayed = error.to_string();
        assert!(!displayed.contains(secret_value), "the error text holds the secret value");
        assert!(
            displayed.contains("http_api.access_tokens.admin"),
            "the error should name the option: {displayed}"
        );
        // The full Debug also prints metadata of the provider, such as `emitted: Some(true)`, which a
        // boolean cannot be told apart from. Only the kind can hold the value.
        assert!(
            !format!("{:?}", figment_error_in(&error).kind).contains(secret_value),
            "the kind of the error holds the secret value"
        );
    }

    #[rstest]
    #[case::a_numeric_database_password("CORE__DATABASE__PASSWORD", "987654329", "987654329", "core.database.password")]
    #[case::a_numeric_access_token("HTTP_API__ACCESS_TOKENS__ADMIN", "424249", "424249", "http_api.access_tokens.admin")]
    #[case::the_access_tokens_written_as_a_string(
        "HTTP_API__ACCESS_TOKENS",
        "TestTokenInAnOverride01",
        "TestTokenInAnOverride01",
        "http_api.access_tokens"
    )]
    #[case::the_database_written_as_a_dsn(
        "CORE__DATABASE",
        "mysql://db_user:TestPasswordInTheDsn03@127.0.0.1:3306/torrust",
        "TestPasswordInTheDsn03",
        "core.database"
    )]
    #[case::the_database_written_as_an_array(
        "CORE__DATABASE",
        "[\"mysql://db_user:TestPasswordInTheDsn04@127.0.0.1:3306/torrust\"]",
        "TestPasswordInTheDsn04",
        "core.database"
    )]
    #[case::the_rest_api_written_as_a_token("HTTP_API", "TestTokenInAnOverride02", "TestTokenInAnOverride02", "http_api")]
    #[case::the_rest_api_written_as_an_array(
        "HTTP_API",
        "[\"127.0.0.1:1212\", {ssl_cert_path=\"a\", ssl_key_path=\"b\"}, {admin=777123}]",
        "777123",
        "http_api"
    )]
    fn it_should_name_the_option_and_not_print_the_value_of_a_secret_option_that_comes_from_an_environment_override(
        #[case] overridden_option: &str,
        #[case] override_value: &str,
        #[case] secret_value: &str,
        #[case] option_path: &str,
    ) {
        let error = load_error_with_overrides(
            "[core]\nlisted = false\nprivate = false\n",
            &[(overridden_option, override_value)],
        );

        let displayed = error.to_string();
        assert!(!displayed.contains(secret_value), "the error text holds the secret value");
        assert!(
            !format!("{error:?}").contains(secret_value),
            "the error Debug holds the secret value"
        );
        // The environment source names the key in upper case.
        assert!(
            displayed.to_lowercase().contains(option_path),
            "the error should name the option {option_path}: {displayed}"
        );
    }

    #[test]
    fn it_should_not_print_the_values_of_a_secret_option_when_two_sources_set_it() {
        let toml_value = "987654321";
        let override_value = "987654329";

        let error = load_error_with_overrides(
            &format!("{MYSQL_WITHOUT_PASSWORD}\npassword = {toml_value}\n"),
            &[("CORE__DATABASE__PASSWORD", override_value)],
        );

        let shown = format!("{error}\n{error:?}");
        assert!(!shown.contains(toml_value), "the error holds the value of the TOML source");
        assert!(!shown.contains(override_value), "the error holds the value of the override");
    }

    #[rstest]
    #[case::the_toml_source("password = 987654321", &[], "TOML source string")]
    #[case::an_environment_override("", &[("CORE__DATABASE__PASSWORD", "987654329")], "environment variable")]
    fn it_should_say_which_source_the_invalid_value_of_a_secret_option_comes_from(
        #[case] password_toml: &str,
        #[case] overrides: &[(&str, &str)],
        #[case] source_name: &str,
    ) {
        let error = load_error_with_overrides(&format!("{MYSQL_WITHOUT_PASSWORD}\n{password_toml}\n"), overrides);

        let displayed = error.to_string();
        assert!(
            displayed.contains(source_name),
            "the error should name its source, {source_name}: {displayed}"
        );
    }

    #[test]
    fn it_should_redact_each_chained_error_and_keep_all_of_them_in_order() {
        let error_at = |option_path: &str, value: &str| {
            figment::Error::from(Kind::UnknownVariant(value.to_string(), &[])).with_path(option_path)
        };
        let chained = error_at("core.database.password", "TestSecret01")
            .chain(error_at("core.database.port", "not-a-port"))
            .chain(error_at("http_api.access_tokens.admin", "TestSecret02"));

        let redacted = redact_secret_values(chained);

        // Iterating yields the newest error first.
        let shown: Vec<(String, String)> = redacted
            .into_iter()
            .map(|error| (error.path.join("."), format!("{error} {error:?}")))
            .collect();
        let paths: Vec<&str> = shown.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(
            paths,
            ["http_api.access_tokens.admin", "core.database.port", "core.database.password"]
        );
        assert!(
            !shown[0].1.contains("TestSecret02"),
            "the newest error holds the secret value"
        );
        assert!(
            shown[1].1.contains("not-a-port"),
            "a non-secret value should stay in the chain"
        );
        assert!(
            !shown[2].1.contains("TestSecret01"),
            "the oldest error holds the secret value"
        );
    }

    // Loading cannot produce every kind today, so these errors are built by hand.
    #[rstest]
    #[case::an_invalid_type(Kind::InvalidType(Actual::Str("TestSecret01".to_string()), "a string".to_string()), "TestSecret01")]
    #[case::an_invalid_value(Kind::InvalidValue(Actual::Str("TestSecret02".to_string()), "a string".to_string()), "TestSecret02")]
    #[case::an_unsupported_type(Kind::Unsupported(Actual::Str("TestSecret03".to_string())), "TestSecret03")]
    #[case::an_unsupported_key(Kind::UnsupportedKey(Actual::Str("TestSecret04".to_string()), "a string".into()), "TestSecret04")]
    #[case::an_unknown_variant(Kind::UnknownVariant("TestSecret05".to_string(), &["mysql"]), "TestSecret05")]
    #[case::a_signed_integer_out_of_range(Kind::ISizeOutOfRange(-987_654_321), "987654321")]
    #[case::an_unsigned_integer_out_of_range(Kind::USizeOutOfRange(987_654_321), "987654321")]
    #[case::a_message_of_a_deserializer(Kind::Message("bad token TestSecret06".to_string()), "TestSecret06")]
    fn it_should_not_print_the_value_that_a_kind_holds_when_the_option_is_a_secret(
        #[case] kind: Kind,
        #[case] secret_value: &str,
        #[values("core.database.password", "http_api.access_tokens.admin")] option_path: &str,
    ) {
        let error = figment::Error::from(kind).with_path(option_path);

        let redacted = redact_secret_values(error);

        let displayed = redacted.to_string();
        assert!(!displayed.contains(secret_value), "the error text holds the secret value");
        assert!(
            !format!("{redacted:?}").contains(secret_value),
            "the error Debug holds the secret value"
        );
        assert!(
            displayed.contains("the option is a secret"),
            "the error should say why the value is not shown: {displayed}"
        );
        assert_eq!(redacted.path.join("."), option_path, "the error should keep the option path");
    }

    // The mandatory options of `core` are checked first, so loading does not report these errors today.
    #[rstest]
    #[case::the_core_table("core")]
    #[case::an_element_of_the_core_table_written_as_an_array("core.1")]
    fn it_should_not_print_the_value_of_a_table_that_contains_a_secret_option(#[case] table_path: &str) {
        let secret_value = "TestPasswordInTheDsn05";
        let dsn = format!("mysql://db_user:{secret_value}@127.0.0.1:3306/torrust");
        let error = figment::Error::from(Kind::InvalidType(Actual::Str(dsn), "a table".to_string())).with_path(table_path);

        let redacted = redact_secret_values(error);

        assert!(
            !format!("{redacted} {redacted:?}").contains(secret_value),
            "the error holds the secret value"
        );
    }

    #[rstest]
    #[case::an_invalid_length(Kind::InvalidLength(3, "one token".to_string()))]
    #[case::an_unknown_field(Kind::UnknownField("passphrase".to_string(), &["password"]))]
    #[case::a_missing_field(Kind::MissingField("password".into()))]
    #[case::a_duplicate_field(Kind::DuplicateField("password"))]
    #[case::a_missing_file(Kind::FileNotFound("tracker.toml".into()))]
    fn it_should_keep_a_kind_that_holds_no_value_when_the_option_is_a_secret(#[case] kind: Kind) {
        let error = figment::Error::from(kind.clone()).with_path("core.database.password");

        let redacted = redact_secret_values(error);

        assert_eq!(redacted.kind, kind);
    }

    #[test]
    fn it_should_keep_the_messages_that_this_package_writes_about_the_database_table() {
        let displayed = load_error_for(MYSQL_WITHOUT_PASSWORD).to_string();

        assert!(
            displayed.contains("network database configuration requires a `password` field"),
            "the error should say what to fix: {displayed}"
        );
    }

    #[test]
    fn it_should_still_print_the_value_of_a_rest_api_option_that_is_not_a_secret() {
        let displayed = load_error_for("[core]\nlisted = false\nprivate = false\n[http_api]\ntls_config = 1005\n").to_string();

        assert!(
            displayed.contains("1005"),
            "a non-secret value should stay in the error: {displayed}"
        );
    }

    #[test]
    fn it_should_keep_the_location_and_drop_the_source_line_of_a_toml_syntax_error() {
        // Arrange: a syntax error on the line of the password. The parser quotes the whole line.
        let secret_value = "TestDbPasswordOnABrokenLine01";
        let malformed = format!("[core.database]\npassword = \"{secret_value}\" extra\n");
        let syntax_error = Figment::from(Toml::string(&malformed))
            .extract::<Configuration>()
            .expect_err("the malformed TOML should be rejected");

        // Act
        let redacted = redact_secret_values(syntax_error);

        // Assert
        let displayed = redacted.to_string();
        assert!(!displayed.contains(secret_value), "the error text holds the secret value");
        assert!(
            !format!("{redacted:?}").contains(secret_value),
            "the error Debug holds the secret value"
        );
        assert!(
            displayed.contains("TOML parse error at line 2, column"),
            "the error should still say where the syntax error is: {displayed}"
        );
    }

    #[test]
    fn it_should_not_print_a_password_on_a_line_with_a_syntax_error_when_loading() {
        let secret_value = "TestDbPasswordOnABrokenLine02";

        let error = load_error_for(&format!(
            "[core]\nlisted = false\nprivate = false\n[core.database]\ndriver = \"mysql\"\npassword = \"{secret_value}\" extra\n"
        ));

        let displayed = error.to_string();
        let debugged = format!("{error:?}");
        assert!(!displayed.contains(secret_value), "the error text holds the secret value");
        assert!(!debugged.contains(secret_value), "the error Debug holds the secret value");
    }

    #[rstest]
    #[case::the_driver("driver = \"oracle\"", "oracle")]
    #[case::the_host("driver = \"mysql\"\nhost = 1001", "1001")]
    #[case::the_port("driver = \"mysql\"\nport = \"not-a-port\"", "not-a-port")]
    #[case::the_user("driver = \"mysql\"\nuser = 1002", "1002")]
    #[case::the_database_name("driver = \"mysql\"\ndatabase = 1003", "1003")]
    #[case::the_path("driver = \"sqlite3\"\npath = 1004", "1004")]
    #[case::the_tls_table("driver = \"mysql\"\ntls = \"verify_full\"", "verify_full")]
    #[case::the_tls_mode("driver = \"mysql\"\ntls = { mode = \"verify-full\" }", "verify-full")]
    #[case::the_ca_certificate_path("driver = \"mysql\"\ntls = { mode = \"verify_ca\", ca_cert_path = 1005 }", "1005")]
    fn it_should_still_print_the_value_of_a_database_option_that_is_not_a_secret(
        #[case] database_toml: &str,
        #[case] value: &str,
    ) {
        let displayed = load_error_for(&format!(
            "[core]\nlisted = false\nprivate = false\n[core.database]\n{database_toml}\n"
        ))
        .to_string();

        assert!(
            displayed.contains(value),
            "a non-secret value should stay in the error: {displayed}"
        );
    }
}
