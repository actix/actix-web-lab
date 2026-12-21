# Performance benchmarks

The [CodSpeed workflow](.github/workflows/benchmark.yml) measures wall time and memory use on pull requests and pushes to `main` that change the `actix-web-lab` source or benchmarks, the crate or workspace manifest, the Cargo configuration, or the workflow itself. Changes to `Cargo.lock` alone trigger benchmarks only on pushes to `main`.

Run `just bench-test` to validate every workload once without collecting timings. Use `nix develop -c just bench-test` if local build tools are missing.

With `cargo-codspeed` installed, run `just bench-build` and `just bench-run` to check the instrumented benchmarks. Local runs do not produce CodSpeed performance measurements without the CodSpeed runner.

## Workloads

- Query extraction: parse a page number and repeated tags, including a percent-encoded value, into typed parameters.

Each workload checks the parsed values before measurement and rejects parse errors while measuring.

## Interpreting results

Use CPU profiles to locate work and memory profiles to assess allocation changes.

CPU simulation does not measure time spent in system calls. These workloads do not establish network latency, concurrent client throughput, or backpressure behavior. Use a representative walltime workload on a dedicated runner when those properties are the optimization target.
