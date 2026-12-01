//! Authentication keys API context.
//!
//! Authentication keys are used to authenticate HTTP tracker `announce` and
//! `scrape` requests.
//!
//! When the tracker is running in `private` mode, the authentication keys are
//! required to announce and scrape torrents.
//!
//! A sample `announce` request **without** authentication key:
//!
//! <http://0.0.0.0:7070/announce?info_hash=12345678901234567890&peer_id=ABCDEFGHIJKLMNOPQRST&ip=255.255.255.255&port=6881&downloaded=1234&left=98765&event=stopped>
//!
//! A sample `announce` request **with** authentication key:
//!
//! <http://0.0.0.0:7070/announce/YZSl4lMZupRuOpSRC3krIKR5BPB14nrJ?info_hash=12345678901234567890&peer_id=ABCDEFGHIJKLMNOPQRST&ip=255.255.255.255&port=6881&downloaded=1234&left=98765&event=stopped>
//!
//! # Endpoints
//!
//! - [Generate a new authentication key](#generate-a-new-authentication-key)
//! - [Delete an authentication key](#delete-an-authentication-key)
//! - [Reload authentication keys](#reload-authentication-keys)
//!
//! # Generate a new authentication key
//!
//! `POST /keys`
//!
//! It generates a new authentication key or upload a pre-generated key.
//!
//! **POST parameters**
//!
//! Name | Type | Description | Required | Example
//! ---|---|---|---|---
//! `key` | 32-char string (0-9, a-z, A-Z) or `null` | The optional pre-generated key. | Yes | `Xc1L4PbQJSFGlrgSRZl8wxSFAuMa21z7` or `null`
//! `seconds_valid` | positive integer or `null` | The number of seconds the key will be valid. | Yes | `3600` or `null`
//!
//! > **NOTICE**: the `key` and `seconds_valid` fields are optional. If `key` is not provided the tracker
//! > will generated a random one. If `seconds_valid` field is not provided the key will be permanent. You can use the `null` value.
//!
//! > **NOTICE**: a key cannot expire after `+262142-12-31 23:59:59 UTC`, the largest date the tracker handles
//! > (8210266876799 seconds since the Unix epoch). A `seconds_valid` that would end later is answered with
//! > `400` "invalid auth key duration" and no key is created.
//!
//! **Example request**
//!
//! ```bash
//! curl -H "Authorization: Bearer MyAccessToken" -X POST http://localhost:1212/api/v1/keys \
//!      -H "Content-Type: application/json" \
//!      -d '{
//!            "key": "xqD6NWH9TcKrOCwDmqcdH5hF5RrbL0A6",
//!            "seconds_valid": 7200
//!          }'
//! ```
//!
//! **Example response** `200`
//!
//! ```json
//! {
//!     "key": "xqD6NWH9TcKrOCwDmqcdH5hF5RrbL0A6",
//!     "valid_until": 1680009900,
//!     "expiry_time": "2023-03-28 13:25:00.058085050 UTC"
//! }
//! ```
//!
//! > **NOTICE**: `valid_until` and `expiry_time` represent the same time.
//! > `valid_until` is the number of seconds since the Unix epoch
//! > ([timestamp](https://en.wikipedia.org/wiki/Timestamp)), while `expiry_time`
//! > is the human-readable time ([ISO 8601](https://www.iso.org/iso-8601-date-and-time-format.html)).
//!
//! **Resource**
//!
//! Refer to the API [`AuthKey`](torrust_tracker_rest_api_protocol::v1::context::auth_key::resources::auth_key::AuthKey)
//! resource for more information about the response attributes.
//!
//! # Delete an authentication key
//!
//! `DELETE /key/:key`
//!
//! It deletes a previously generated authentication key.
//!
//! **Path parameters**
//!
//! Name | Type | Description | Required | Example
//! ---|---|---|---|---
//! `key` | 40-char string | The `key` to remove. | Yes | `xqD6NWH9TcKrOCwDmqcdH5hF5RrbL0A6`
//!
//! **Example request**
//!
//! ```bash
//! curl -H "Authorization: Bearer MyAccessToken" -X DELETE "http://127.0.0.1:1212/api/v1/key/xqD6NWH9TcKrOCwDmqcdH5hF5RrbL0A6"
//! ```
//!
//! **Example response** `200`
//!
//! ```json
//! {
//!     "status": "ok"
//! }
//! ```
//!
//! It you try to delete a non-existent key, the response will be an error with
//! a `500` status code.
//!
//! **Example error response** `500`
//!
//! ```text
//! Unhandled rejection: Err { reason: "failed to delete key: internal tracker error (request id: 6f1f4b0e-5c2a-4a53-9d5f-0a1b2c3d4e5f)" }
//! ```
//!
//! > **NOTICE**: a `500` status code will be returned and the body is not a
//! > valid JSON. It's a text body containing the serialized-to-display error
//! > message.
//!
//! # Reload authentication keys
//!
//! `GET /keys/reload`
//!
//! The tracker persists the authentication keys in a database. This endpoint
//! reloads the keys from the database.
//!
//! **Example request**
//!
//! ```bash
//! curl -H "Authorization: Bearer MyAccessToken" "http://127.0.0.1:1212/api/v1/keys/reload"
//! ```
//!
//! **Example response** `200`
//!
//! ```json
//! {
//!     "status": "ok"
//! }
//! ```
pub mod handlers;
pub mod responses;
pub mod routes;
