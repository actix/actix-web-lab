# proxyproto

<!-- prettier-ignore-start -->

<!-- cargo-rdme start -->

Parsing and serialization for versions 1 and 2 of the [PROXY protocol].

The crate contains the protocol data types and wire-format implementation without any
dependency on Actix. Use [`actix-proxy-protocol`] for Actix server integration. Enable the
`tokio` feature for async writer convenience methods.

[proxy protocol]: https://www.haproxy.org/download/1.8/doc/proxy-protocol.txt
[`actix-proxy-protocol`]: https://crates.io/crates/actix-proxy-protocol

<!-- cargo-rdme end -->

<!-- prettier-ignore-end -->

## Sponsors

<a href="https://www.blacksmith.sh/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/actix/actix-web-lab/main/.github/sponsors/blacksmith-logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/actix/actix-web-lab/main/.github/sponsors/blacksmith-logo-light.svg" />
    <img alt="CI powered by Blacksmith" src="https://raw.githubusercontent.com/actix/actix-web-lab/main/.github/sponsors/blacksmith-logo-light.svg" width="280" />
  </picture>
</a>
<a href="https://codspeed.io/?utm_source=oss-sponsorship&utm_medium=actix">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/actix/actix-web-lab/main/.github/sponsors/codspeed-logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/actix/actix-web-lab/main/.github/sponsors/codspeed-logo-light.svg" />
    <img alt="CodSpeed logo" src="https://raw.githubusercontent.com/actix/actix-web-lab/main/.github/sponsors/codspeed-logo-light.svg" width="280" />
  </picture>
</a>
