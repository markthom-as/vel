# Daemon command-line boundary

`veld` with no arguments retains the existing environment/configuration startup.
`-h`/`--help` and `-V`/`--version` print to stdout and return status 0 before
logging, config, storage, Tokio runtime creation, or integration/sync startup.
Unknown flags, positional arguments and non-Unicode arguments return status 2
with an error on stderr, even when mixed with help/version. Repeated flags are
accepted; help takes precedence over version. Output write failures return 1.

`src/cli.rs` uses only std and receives startup as a closure. `main.rs` calls
this synchronous boundary before calling the Tokio entry point. Keep all daemon
side effects inside that startup closure; do not restore an async main wrapper.

Focused pure tests (never launch a daemon):

```sh
cargo test --locked -p veld --test cli_flags
```

For a source snapshot or environment where full workspace dependencies cannot
build, compile the same production module and tests without dependencies:

```sh
CARGO_PKG_VERSION=0.1.0 rustc --edition=2021 --test \
  crates/veld/tests/cli_flags.rs -o /tmp/veld-cli-tests
/tmp/veld-cli-tests
```

The tests inject a startup closure that panics on all early-return paths, and
check stdout, stderr and status. The no-argument test uses a harmless fake
startup, verifying exactly one call and status propagation. They do not load
configuration, open storage, bind sockets or invoke live integrations.
