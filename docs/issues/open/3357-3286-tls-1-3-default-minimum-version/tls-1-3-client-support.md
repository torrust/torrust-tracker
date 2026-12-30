# Who Is Cut Off by a TLS 1.3-Only Tracker Listener

Evidence for the [issue specification](ISSUE.md), sections D4 and D5. Gathered on 2026-12-11 by a subagent of
Claude Code (Claude Fable 5.2) from public pages and source files. Nothing here was tested against a tracker.

The "Read" column says how each line reached this file, so a reader knows how much to trust it:

- **Read**: the page or source file was fetched and read.
- **Snippet**: only a search-result excerpt was seen; the page refused automated access.
- **Inferred**: a conclusion from other rows, with no source of its own.
- **Not found**: no source was found. Nothing is filled in from memory.

Source files were read on the branch or tag named in the URL.

## Summary

Cut off by a listener that accepts only TLS 1.3:

1. **aria2, official Windows builds.** They use the Windows TLS backend, whose code enables TLS 1.2 at most, on
   every Windows version.
2. **Any client that uses the Windows system TLS (Schannel) on Windows 10 or Windows Server 2016 or 2019.**
   Schannel has TLS 1.3 only from Windows 11 and Windows Server 2022.
3. **Clients linked against OpenSSL older than 1.1.1.** That is the system OpenSSL of Ubuntu 16.04, Debian 8 and
   9, and CentOS 7, so the distribution packages of libtorrent-based clients, Transmission, rTorrent and Python
   tools there.
4. **libtorrent 1.2 built with Boost older than 1.64**, which asks for TLS 1.2 only.
5. **Java 8 clients (BiglyBT, Vuze) on an old Java 8 runtime.** Evidence at snippet level only.
6. **nginx older than 1.23.4 as a reverse proxy that talks TLS to the tracker**, with its default
   `proxy_ssl_protocols`.

Not cut off: qBittorrent 5.0 or later (it needs OpenSSL 3.0.2 or later), the official Windows builds of
Transmission 3.00 or later, clients built with Go 1.13 or later (the first release with TLS 1.3 on by default),
clients for Node.js, Prometheus, Uptime Kuma, and current nginx, Apache httpd, Caddy and HAProxy built with
OpenSSL 1.1.1 or later.

Unknown: µTorrent and BitTorrent (mainline), Tixati, KTorrent, old macOS applications, the OpenSSL version
inside the official Windows installers of qBittorrent 4.x, aria2 builds with GnuTLS or OpenSSL older than 1.35.0,
and clients built with Go older than 1.13.

No source gives the share of tracker announces that use TLS 1.2 today. Nobody measured it.

## BitTorrent clients and libraries

| Client | TLS library | TLS 1.3 when | No TLS 1.3 when | Source | Read |
| ------ | ----------- | ------------ | --------------- | ------ | ---- |
| libtorrent (arvidn) 2.0 | OpenSSL through Boost.Asio | Built with OpenSSL 1.1.1 or later. It uses the generic `tls_client` context and sets no minimum or maximum version | OpenSSL older than 1.1.1 | [`session_impl.cpp`, `RC_2_0`](https://raw.githubusercontent.com/arvidn/libtorrent/RC_2_0/src/session_impl.cpp) | Read |
| libtorrent (arvidn) 1.2 | OpenSSL through Boost.Asio | Built with Boost 1.64 or later and OpenSSL 1.1.1 or later | Built with Boost older than 1.64: it uses `tlsv12_client` | [`session_impl.cpp`, `RC_1_2`](https://raw.githubusercontent.com/arvidn/libtorrent/RC_1_2/src/session_impl.cpp) | Read |
| qBittorrent | libtorrent and OpenSSL | 5.0 or later: the minimum OpenSSL is 3.0.2 | 4.x on a distribution with an old OpenSSL. The OpenSSL of the official Windows installers of 4.x was not found | [qBittorrent news](https://www.qbittorrent.org/news) | Read |
| Deluge | libtorrent | As libtorrent | As libtorrent | None of its own | Inferred |
| Transmission, official Windows builds | libcurl and OpenSSL, bundled | 3.00 (curl 7.70.0, OpenSSL 1.1.1g) and later | Not found for versions before 3.00 | [`build-openssl.ps1`, tag `4.0.6`](https://raw.githubusercontent.com/transmission/transmission/4.0.6/release/windows/build-openssl.ps1) and the same file at tag `3.00` | Read |
| Transmission, Linux and macOS | The system libcurl | The system libcurl and its TLS library support it | An old distribution or an old macOS | [`project.pbxproj`](https://raw.githubusercontent.com/transmission/transmission/main/Transmission.xcodeproj/project.pbxproj) | Read |
| rTorrent (libtorrent-rakshasa) | The system libcurl; it sets no TLS version | The system libcurl and its TLS library support it | An old distribution | [`curl_get.cc`](https://raw.githubusercontent.com/rakshasa/libtorrent/master/src/net/curl_get.cc) | Read |
| aria2, GnuTLS or OpenSSL builds | GnuTLS or OpenSSL | 1.35.0 or later, when the library it is built with has TLS 1.3 (OpenSSL 1.1.1 or later, GnuTLS 3.6.4 or later; see the library table below): its notes say TLS 1.3 support is added for GnuTLS and OpenSSL | 1.35.0 or later built with an older library. Not verified for builds older than 1.35.0: the notes do not say what they negotiate | [`NEWS`, release 1.35.0](https://raw.githubusercontent.com/aria2/aria2/release-1.35.0/NEWS) | Read |
| aria2, official Windows build | Windows TLS (Schannel): built without GnuTLS and OpenSSL | Never: the code enables the TLS 1.1 and 1.2 flags only | Always | [`mingw-config`](https://raw.githubusercontent.com/aria2/aria2/master/mingw-config), [`WinTLSContext.cc`](https://raw.githubusercontent.com/aria2/aria2/master/src/WinTLSContext.cc) | Read |
| BiglyBT, Vuze | Java (JSSE); BiglyBT targets Java 8 | Java 11 or later. Java 8: available from 8u261 but off by default for clients, on by default from about 8u341 | Java 8 before those updates | [BiglyBT `pom.xml`](https://raw.githubusercontent.com/BiglySoftware/BiglyBT/master/pom.xml) (read); [Oracle 8u261 notes](https://www.oracle.com/java/technologies/javase/8u261-relnotes.html), [Oracle 8u341 notes](https://www.oracle.com/java/technologies/javase/8u341-relnotes.html) (snippet) | Snippet for the Java versions |
| anacrolix/torrent | Go `crypto/tls` | Go 1.13 or later, by default | Never for a current build. Not on by default in a build with Go older than 1.13; what such a build can negotiate was not read | [Go 1.13 release notes](https://go.dev/doc/go1.13) | Read |
| WebTorrent `bittorrent-tracker` | Node.js; it needs Node.js 16 or later | Node.js 12 or later | Never for a supported version | [Node.js 12.0.0 release](https://nodejs.org/en/blog/release/v12.0.0), [`package.json`](https://raw.githubusercontent.com/webtorrent/bittorrent-tracker/master/package.json) | Read |
| µTorrent, BitTorrent (mainline) | Unknown | Unknown | Unknown | None | Not found |
| Tixati | Unknown | Unknown | Unknown | None | Not found |
| KTorrent | Qt Network | Unknown; the Qt page does not say | Unknown | [Qt, Secure Sockets Layer](https://doc.qt.io/qt-6/ssl.html) | Read, inconclusive |

## Platform TLS libraries

Most clients take their answer from the TLS library of the system they run on.

| Library | TLS 1.3 from | No TLS 1.3 | Source | Read |
| ------- | ------------ | ---------- | ------ | ---- |
| OpenSSL | 1.1.1 (2018-09-11), on by default | 1.0.x and 1.1.0 | [`NEWS`, 1.1.1 branch](https://raw.githubusercontent.com/openssl/openssl/OpenSSL_1_1_1-stable/NEWS) | Read |
| Distributions with an older OpenSSL | Not applicable | Ubuntu 16.04 (1.0.2g), Debian 8 (1.0.1t), Debian 9 (1.1.0l), CentOS 7.9 (1.0.2k) | [Debian sources](https://sources.debian.org/src/openssl/), [CentOS 7.9 vault](https://vault.centos.org/7.9.2009/os/x86_64/Packages/), the Launchpad API for Ubuntu | Read |
| Windows Schannel | Windows 11 and Windows Server 2022 | Every Windows 10 version, Windows Server 2016 and 2019 | [Microsoft Learn, Protocols in TLS/SSL (Schannel SSP)](https://learn.microsoft.com/en-us/windows/win32/secauthn/protocols-in-tls-ssl--schannel-ssp-) | Read |
| curl with Schannel | Windows 11 and Windows Server 2022 | Windows 10 or older; the code has an error text for it | [`schannel.c`](https://raw.githubusercontent.com/curl/curl/master/lib/vtls/schannel.c) | Read |
| curl and libcurl | 7.61.0: the default maximum is TLS 1.3, when the TLS backend supports it | A backend without TLS 1.3 | [`CURLOPT_SSLVERSION`](https://raw.githubusercontent.com/curl/curl/master/docs/libcurl/opts/CURLOPT_SSLVERSION.md) | Read |
| GnuTLS | 3.6.4 (2018-09-24) | Before 3.6 | [`NEWS`](https://gitlab.com/gnutls/gnutls/-/raw/master/NEWS) | Read |
| LibreSSL | Client support arrived in the 3.1 and 3.2 releases; the first client version was not pinned down | 2.x and 3.0 | [`ChangeLog`](https://raw.githubusercontent.com/libressl/portable/master/ChangeLog) | Read, partial |
| macOS Secure Transport | No TLS 1.3. curl removed this backend in 8.15.0 | Always | [curl `DEPRECATE.md`](https://raw.githubusercontent.com/curl/curl/master/docs/DEPRECATE.md) | Read for the removal; snippet for "no TLS 1.3" |

## Reverse proxies

This is the connection from the proxy to the tracker, and only when the tracker listener has a `tls_config`.

| Proxy | Default towards the upstream | TLS 1.3 by default | Setting to change | Source | Read |
| ----- | ---------------------------- | ------------------ | ----------------- | ------ | ---- |
| nginx | `proxy_ssl_protocols TLSv1.2 TLSv1.3;` since 1.23.4. Before it, TLS 1.3 was not in the default | Yes from 1.23.4 | `proxy_ssl_protocols` | [nginx proxy module](https://nginx.org/en/docs/http/ngx_http_proxy_module.html) | Read |
| Apache httpd | `SSLProxyProtocol all -SSLv3`; TLS 1.3 with OpenSSL 1.1.1 or later | Yes with OpenSSL 1.1.1 or later | `SSLProxyProtocol` | [`mod_ssl`](https://httpd.apache.org/docs/2.4/mod/mod_ssl.html) | Read |
| HAProxy 3.2 | The server side has no documented default minimum; the range comes from OpenSSL | Yes with OpenSSL 1.1.1 or later | `ssl-min-ver`, `ssl-max-ver` on the `server` line | [HAProxy 3.2 configuration](https://docs.haproxy.org/3.2/configuration.html) | Read; the conclusion is inferred |
| Caddy | No version option on the transport; the Go defaults apply (minimum 1.2, maximum 1.3) | Yes | None needed | [`reverse_proxy`](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy), [Go `crypto/tls`](https://raw.githubusercontent.com/golang/go/master/src/crypto/tls/common.go) | Read; the conclusion is inferred |
| Traefik | `minVersion` and `maxVersion` exist on the servers transport; their defaults were not read | Yes if the Go defaults apply | `minVersion`, `maxVersion` | [`http_config.go`](https://raw.githubusercontent.com/traefik/traefik/master/pkg/config/dynamic/http_config.go) | Read for the fields only |

## Monitoring tools

These matter for the REST API listener.

| Tool | Statement | Source | Read |
| ---- | --------- | ------ | ---- |
| Prometheus | With nothing set, the Go defaults apply: minimum TLS 1.2, maximum TLS 1.3 | [Prometheus configuration](https://raw.githubusercontent.com/prometheus/prometheus/main/docs/configuration/configuration.md) | Read |
| curl | See the platform table | As above | Read |
| Python `requests` and `urllib3` | TLS 1.3 when Python is linked with OpenSSL 1.1.1 or later | [Python `ssl`](https://raw.githubusercontent.com/python/cpython/main/Doc/library/ssl.rst) | Read |
| Uptime Kuma | It needs a Node.js version that has TLS 1.3 | [`package.json`](https://raw.githubusercontent.com/louislam/uptime-kuma/master/package.json) | Read |

## Standards and `rustls`

| Statement | Source | Read |
| --------- | ------ | ---- |
| TLS 1.3 was published in August 2018 | [RFC 8446](https://www.rfc-editor.org/info/rfc8446) | Read |
| RFC 9325 (BCP 195, November 2022), section 3.1.1: implementations must support TLS 1.2 (MUST), should support TLS 1.3 (SHOULD) and, if they implement it, must prefer it over earlier versions (MUST). **A TLS 1.3-only default goes further than the RFC**; the opt-in is what keeps the tracker able to follow it | [RFC 9325](https://www.rfc-editor.org/rfc/rfc9325.html) | Read |
| NIST SP 800-52 revision 2 (August 2019) requires support for TLS 1.3 by 2024-01-01 | [NIST SP 800-52r2](https://csrc.nist.gov/pubs/sp/800/52/r2/final) | Read |
| `rustls` does not implement cipher suites without forward secrecy or MAC-then-encrypt cipher suites. So its TLS 1.2 has no RSA key exchange and no CBC suites; those two names are a conclusion, the page does not use them | [`rustls` manual, features](https://docs.rs/rustls/latest/rustls/manual/_04_features/index.html) | Read |
| Of the top one million domains that answered, 10.51% lack TLS 1.3 and 1.11% accept only TLS 1.3 (2026-09-22). This is about servers, not about clients | [F5 Labs](https://www.f5.com/labs/articles/2026-state-of-pqc-on-the-web) | Read |

## Not verified

- Every "Snippet", "Inferred" and "Not found" row above.
- The exact Java 8 update that turns TLS 1.3 on for clients by default (Oracle says 8u341; an OpenJDK ticket
  names 8u352).
- What aria2 builds with GnuTLS or OpenSSL older than 1.35.0 negotiate, and what a client built with Go older than
  1.13 negotiates. Their rows give the version that adds TLS 1.3 or turns it on by default, and nothing about
  earlier builds.
- The share of TLS 1.2 in real tracker traffic.
