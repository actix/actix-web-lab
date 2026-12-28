//! Forwarded typed header.
//!
//! See [`Forwarded`] docs.

use std::{convert::Infallible, str};

use actix_http::{
    HttpMessage,
    error::ParseError,
    header::{self, Header, HeaderName, HeaderValue, TryIntoHeaderValue},
};
use itertools::Itertools as _;

// TODO: implement typed parsing of Node identifiers as per:
// https://www.rfc-editor.org/info/rfc7239/#section-6

/// The `Forwarded` header, defined in [RFC 7239].
///
/// Also see the [Forwarded header's MDN docs][mdn] for field semantics.
///
/// [RFC 7239]: https://www.rfc-editor.org/info/rfc7239
/// [mdn]: https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Forwarded
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(test, derive(Default))]
pub struct Forwarded {
    /// The interface where the request came in to the proxy server. The identifier can be:
    ///
    /// - an obfuscated identifier (such as "hidden" or "secret"). This should be treated as the
    ///   default.
    /// - an IP address (v4 or v6, optionally with a port. IPv6 address are quoted and enclosed in
    ///   square brackets)
    /// - "unknown" when the preceding entity is not known (and you still want to indicate that
    ///   forwarding of the request was made)
    by: Option<String>,

    /// The client that initiated the request and subsequent proxies in a chain of proxies. The
    /// identifier has the same possible values as the by directive.
    r#for: Vec<String>,

    /// The `Host` request header field as received by the proxy.
    host: Option<String>,

    /// Indicates which protocol was used to make the request (typically "http" or "https").
    proto: Option<String>,
}

impl Forwarded {
    /// Constructs new `Forwarded` header from parts.
    pub fn new(
        by: impl Into<Option<String>>,
        r#for: impl Into<Vec<String>>,
        host: impl Into<Option<String>>,
        proto: impl Into<Option<String>>,
    ) -> Self {
        Self {
            by: by.into(),
            r#for: r#for.into(),
            host: host.into(),
            proto: proto.into(),
        }
    }

    /// Constructs new `Forwarded` header from a single "for" identifier.
    pub fn new_for(r#for: impl Into<String>) -> Self {
        Self {
            by: None,
            r#for: vec![r#for.into()],
            host: None,
            proto: None,
        }
    }

    /// Returns first "for" parameter which is typically the client's identifier.
    pub fn for_client(&self) -> Option<&str> {
        // Taking the first value for each property is correct because spec states that first "for"
        // value is client and rest are proxies. We collect them in the order they are read.
        //
        // ```plain
        // > In a chain of proxy servers where this is fully utilized, the first
        // > "for" parameter will disclose the client where the request was first
        // > made, followed by any subsequent proxy identifiers.
        // - https://www.rfc-editor.org/info/rfc7239/#section-5.2
        // ```

        self.r#for.first().map(String::as_str)
    }

    /// Returns iterator over the "for" chain.
    ///
    /// The first item yielded will match [`for_client`](Self::for_client) and the rest will be
    /// proxy identifiers, in the order the request passed through them.
    pub fn for_chain(&self) -> impl Iterator<Item = &'_ str> {
        self.r#for.iter().map(|r#for| r#for.as_str())
    }

    /// Returns the "by" identifier, if set.
    ///
    /// The interface where the request came in to the proxy server.
    pub fn by(&self) -> Option<&str> {
        self.by.as_deref()
    }

    /// Returns the "host" identifier, if set.
    ///
    /// Should equal the `Host` request header field as received by the proxy.
    pub fn host(&self) -> Option<&str> {
        self.host.as_deref()
    }

    /// Returns the "proto" identifier, if set.
    ///
    /// Indicates which protocol was used to make the request (typically "http" or "https").
    pub fn proto(&self) -> Option<&str> {
        self.proto.as_deref()
    }

    /// Adds an identifier to the "for" chain.
    ///
    /// Useful when re-forwarding a request and needing to update the request headers with previous
    /// proxy's address.
    pub fn push_for(&mut self, identifier: impl Into<String>) {
        self.r#for.push(identifier.into())
    }

    /// Returns true if all of the fields are empty.
    fn has_no_info(&self) -> bool {
        self.by.is_none() && self.r#for.is_empty() && self.host.is_none() && self.proto.is_none()
    }

    // TODO: parse with trusted IP ranges fn
}

impl str::FromStr for Forwarded {
    type Err = Infallible;

    #[inline]
    fn from_str(val: &str) -> Result<Self, Self::Err> {
        let mut by = None;
        let mut host = None;
        let mut proto = None;
        let mut r#for = vec![];

        // "for=1.2.3.4, for=5.6.7.8; scheme=https"
        for (name, val) in split_forwarded_pairs(val).flat_map(|pair| {
            let (name, val) = pair.trim().split_once('=')?;
            let val = header::parse_parameter_value(val.trim())?;
            Some((name.trim(), val))
        }) {
            // [(name , val      ), ...                                    ]
            // [("for", "1.2.3.4"), ("for", "5.6.7.8"), ("scheme", "https")]

            match name.to_lowercase().as_str() {
                "by" => {
                    // multiple values on other properties have no defined semantics
                    by.get_or_insert_with(|| val.into_owned());
                }
                "for" => {
                    // parameter order is defined to be client first and last proxy last
                    r#for.push(val.into_owned());
                }
                "host" => {
                    // multiple values on other properties have no defined semantics
                    host.get_or_insert_with(|| val.into_owned());
                }
                "proto" => {
                    // multiple values on other properties have no defined semantics
                    proto.get_or_insert_with(|| val.into_owned());
                }
                _ => continue,
            };
        }

        Ok(Self {
            by,
            r#for,
            host,
            proto,
        })
    }
}

impl TryIntoHeaderValue for Forwarded {
    type Error = header::InvalidHeaderValue;

    fn try_into_value(self) -> Result<HeaderValue, Self::Error> {
        if self.has_no_info() {
            return Ok(HeaderValue::from_static(""));
        }

        if let Some(by) = &self.by {
            validate_forwarded_value(by)?;
        }

        for ident in &self.r#for {
            validate_forwarded_value(ident)?;
        }

        if let Some(host) = &self.host {
            validate_forwarded_value(host)?;
        }

        if let Some(proto) = &self.proto {
            validate_forwarded_value(proto)?;
        }

        let r#for = if self.r#for.is_empty() {
            None
        } else {
            let value = self
                .r#for
                .into_iter()
                .map(|ident| format!("for=\"{ident}\""))
                .join(", ");

            Some(value)
        };

        // Quote all values to avoid checking whether each value needs quotes (for example, IPv6
        // addresses). Values are validated above so they cannot break out of quotes or inject
        // extra parameters.

        self.by
            .map(|by| format!("by=\"{by}\""))
            .into_iter()
            .chain(r#for)
            .chain(self.host.map(|host| format!("host=\"{host}\"")))
            .chain(self.proto.map(|proto| format!("proto=\"{proto}\"")))
            .join("; ")
            .try_into_value()
    }
}

impl Header for Forwarded {
    fn name() -> HeaderName {
        header::FORWARDED
    }

    fn parse<M: HttpMessage>(msg: &M) -> Result<Self, ParseError> {
        let combined = msg
            .headers()
            .get_all(Self::name())
            .filter_map(|hdr| hdr.to_str().ok())
            .filter_map(|hdr_str| match hdr_str.trim() {
                "" => None,
                val => Some(val),
            })
            .collect::<Vec<_>>();

        if combined.is_empty() {
            return Err(ParseError::Header);
        }

        // pass to FromStr impl as if it were one concatenated header with semicolon joiners
        // https://www.rfc-editor.org/info/rfc7239/#section-7.1
        combined.join(";").parse().map_err(|_| ParseError::Header)
    }
}

/// Rejects characters that can break quoted-string framing or inject `Forwarded` parameters.
fn validate_forwarded_value(val: &str) -> Result<(), header::InvalidHeaderValue> {
    if val
        .bytes()
        .any(|b| matches!(b, b'"' | b'\\' | b';' | b',') || b.is_ascii_control())
    {
        return Err(HeaderValue::from_bytes(b"\0").unwrap_err());
    }

    Ok(())
}

/// Splits a `Forwarded` header string on `;` and `,` outside quoted strings.
fn split_forwarded_pairs(input: &str) -> impl Iterator<Item = &str> {
    let mut start = 0;
    let mut in_quotes = false;
    let mut escaped = false;
    let mut indices = input.char_indices();
    let mut finished = false;

    std::iter::from_fn(move || {
        if finished {
            return None;
        }

        for (idx, ch) in indices.by_ref() {
            if in_quotes {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_quotes = false;
                }
            } else if ch == '"' {
                in_quotes = true;
            } else if ch == ';' || ch == ',' {
                let part = &input[start..idx];
                start = idx + 1;
                return Some(part);
            }
        }

        finished = true;
        Some(&input[start..])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::{assert_parse_eq, assert_parse_fail};

    #[test]
    fn missing_header() {
        assert_parse_fail::<Forwarded, _, _>([""; 0]);
        assert_parse_fail::<Forwarded, _, _>([""]);
    }

    #[test]
    fn parsing_header_parts() {
        assert_parse_eq::<Forwarded, _, _>([";"], Forwarded::default());

        assert_parse_eq::<Forwarded, _, _>(
            ["for=192.0.2.60; proto=https; by=203.0.113.43; host=rust-lang.org"],
            Forwarded {
                host: Some("rust-lang.org".to_owned()),
                proto: Some("https".to_owned()),
                r#for: vec!["192.0.2.60".to_owned()],
                by: Some("203.0.113.43".to_owned()),
            },
        );

        assert_parse_eq::<Forwarded, _, _>(
            ["for=192.0.2.60; proto=https", "host=rust-lang.org"],
            Forwarded {
                by: None,
                host: Some("rust-lang.org".to_owned()),
                r#for: vec!["192.0.2.60".to_owned()],
                proto: Some("https".to_owned()),
            },
        );
    }

    #[test]
    fn serializing() {
        let fwd = Forwarded {
            by: Some("203.0.113.43".to_owned()),
            r#for: vec!["192.0.2.60".to_owned()],
            host: Some("rust-lang.org".to_owned()),
            proto: Some("https".to_owned()),
        };

        assert_eq!(
            fwd.try_into_value().unwrap(),
            r#"by="203.0.113.43"; for="192.0.2.60"; host="rust-lang.org"; proto="https""#
        );
    }

    #[test]
    fn case_sensitivity() {
        assert_parse_eq::<Forwarded, _, _>(
            ["For=192.0.2.60"],
            Forwarded {
                r#for: vec!["192.0.2.60".to_owned()],
                ..Forwarded::default()
            },
        );
    }

    #[test]
    fn weird_whitespace() {
        assert_parse_eq::<Forwarded, _, _>(
            ["for= 1.2.3.4; proto= https"],
            Forwarded {
                r#for: vec!["1.2.3.4".to_owned()],
                proto: Some("https".to_owned()),
                ..Forwarded::default()
            },
        );

        assert_parse_eq::<Forwarded, _, _>(
            ["  for = 1.2.3.4  "],
            Forwarded {
                r#for: vec!["1.2.3.4".to_owned()],
                ..Forwarded::default()
            },
        );
    }

    #[test]
    fn for_quoted() {
        assert_parse_eq::<Forwarded, _, _>(
            [r#"for="192.0.2.60:8080""#],
            Forwarded {
                r#for: vec!["192.0.2.60:8080".to_owned()],
                ..Forwarded::default()
            },
        );
    }

    #[test]
    fn for_ipv6() {
        assert_parse_eq::<Forwarded, _, _>(
            [r#"for="[2001:db8:cafe::17]:4711""#],
            Forwarded {
                r#for: vec!["[2001:db8:cafe::17]:4711".to_owned()],
                ..Forwarded::default()
            },
        );
    }

    #[test]
    fn for_multiple() {
        let fwd = Forwarded {
            r#for: vec!["192.0.2.60".to_owned(), "198.51.100.17".to_owned()],
            ..Forwarded::default()
        };

        assert_eq!(fwd.for_client().unwrap(), "192.0.2.60");

        assert_parse_eq::<Forwarded, _, _>(["for=192.0.2.60, for=198.51.100.17"], fwd);
    }

    #[test]
    fn reject_parameter_injection_on_serialize() {
        let payloads = [
            "1.2.3.4\"; host=\"evil.example",
            "1.2.3.4; host=evil.example",
            "1.2.3.4, for=5.6.7.8",
            "1.2.3.4\\",
            "1.2.3.4\r\nX-Injected: 1",
            "1.2.3.4\t",
            "1.2.3.4\x7f",
        ];

        for payload in payloads {
            // `for` parameter (single and multi-hop)
            let fwd = Forwarded::new(
                None,
                vec![payload.to_owned()],
                Some("example.com".to_owned()),
                Some("https".to_owned()),
            );
            assert!(fwd.try_into_value().is_err(), "for payload: {payload:?}");

            let fwd = Forwarded::new(
                None,
                vec!["192.0.2.60".to_owned(), payload.to_owned()],
                Some("example.com".to_owned()),
                Some("https".to_owned()),
            );
            assert!(
                fwd.try_into_value().is_err(),
                "multi-for payload: {payload:?}"
            );

            // `by` parameter
            let fwd = Forwarded::new(Some(payload.to_owned()), vec![], None, None);
            assert!(fwd.try_into_value().is_err(), "by payload: {payload:?}");

            // `host` parameter
            let fwd = Forwarded::new(None, vec![], Some(payload.to_owned()), None);
            assert!(fwd.try_into_value().is_err(), "host payload: {payload:?}");

            // `proto` parameter
            let fwd = Forwarded::new(None, vec![], None, Some(payload.to_owned()));
            assert!(fwd.try_into_value().is_err(), "proto payload: {payload:?}");
        }
    }

    #[test]
    fn parse_quoted_delimiters_and_escapes() {
        assert_parse_eq::<Forwarded, _, _>(
            [r#"for="1.2.3.4\"; host=\"evil.example"; host="example.com"; proto="https""#],
            Forwarded {
                by: None,
                r#for: vec![r#"1.2.3.4"; host="evil.example"#.to_owned()],
                host: Some("example.com".to_owned()),
                proto: Some("https".to_owned()),
            },
        );

        assert_parse_eq::<Forwarded, _, _>(
            [r#"ext="a; host=evil.example, for=9.9.9.9"; for=1.2.3.4; host=example.com"#],
            Forwarded {
                by: None,
                r#for: vec!["1.2.3.4".to_owned()],
                host: Some("example.com".to_owned()),
                proto: None,
            },
        );

        assert_parse_eq::<Forwarded, _, _>(
            [r#"for="a\\b""#],
            Forwarded {
                r#for: vec![r#"a\b"#.to_owned()],
                ..Forwarded::default()
            },
        );

        // Malformed parameter values are skipped.
        assert_parse_eq::<Forwarded, _, _>([r#"for="unterminated"#], Forwarded::default());
        assert_parse_eq::<Forwarded, _, _>(
            [r#"for="a"b; host=example.com"#],
            Forwarded {
                host: Some("example.com".to_owned()),
                ..Forwarded::default()
            },
        );
    }
}
