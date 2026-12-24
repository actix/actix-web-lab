# actix-hash

<!-- prettier-ignore-start -->

[![crates.io](https://img.shields.io/crates/v/actix-hash?label=latest)](https://crates.io/crates/actix-hash)
[![Documentation](https://docs.rs/actix-hash/badge.svg?version=0.5.2)](https://docs.rs/actix-hash/0.5.2)
![MIT or Apache 2.0 licensed](https://img.shields.io/crates/l/actix-hash.svg)
<br />
[![dependency status](https://deps.rs/crate/actix-hash/0.5.2/status.svg)](https://deps.rs/crate/actix-hash/0.5.2)
[![Download](https://img.shields.io/crates/d/actix-hash.svg)](https://crates.io/crates/actix-hash)

<!-- cargo-rdme start -->

Hashing utilities for Actix Web.

## Crate Features
All features are enabled by default.
- `blake2`: Blake2 types
- `blake3`: Blake3 types
- `md5`: MD5 types 🚩
- `md4`: MD4 types 🚩
- `sha1`: SHA-1 types 🚩
- `sha2`: SHA-2 types
- `sha3`: SHA-3 types

## Security Warning 🚩
The `md4`, `md5`, and `sha1` types are included for completeness and interoperability but they
are considered cryptographically broken by modern standards. For security critical use cases,
you should move to using the other algorithms.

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
