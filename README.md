# SamuelDB
modern database

## Developer preview — local implementation candidate

SamuelDB is an independent Rust database project. The current candidate is suitable for development, reproducible demonstrations and disposable-data integration testing. It is **not a production release**. In particular, do not put real financial records, credentials, personal records or other irreplaceable data in this preview. Production encryption, qualified writer restoration, independent history admission and hosted release/CI gates remain separate obligations. The default feature set intentionally enables no runtime.

### Start from the right source

Use a fresh separate development checkout at the base revision named in the accompanying verified-files register; verify the cumulative overlay ZIP's SHA-256 and apply its repository-relative paths to that checkout. The ZIP is an overlay, not a complete standalone Git repository. Do not overwrite a checkout with unrelated edits or bypass protected main. The verified register identifies all changed paths, exact source tree and actual test scopes.

The workspace declares Rust 1.97.1. Install the approved matching toolchain and ensure the locked Cargo dependencies are available locally before running these commands. The reviewed lock includes the pinned external dependency used by the selected durable encoding profile. Where initial fetching is authorized, `cargo fetch --locked` can prepare the local cache; execution thereafter may be offline. Do not change the lockfile or enable an unreviewed dependency merely to make an example build.

### Run the local embedded demonstration

From the repository root, with the qualified local toolchain and populated cache:

```sh
cargo run -p samueldb-example-embedded --bin embedded --no-default-features --features g1-v --locked --offline
cargo run -p samueldb-example-arbitrary-precision --bin arbitrary_precision --no-default-features --features g1-v --locked --offline
```

The embedded binary creates synthetic local in-memory data, exercises the actual Core/Transaction/Storage Memory owners, reads exact typed values and then closes. This is not a persistent database server or interactive SQL shell. Its finite demonstration budgets are fixture configuration, not a semantic database limit. An expected line from the synthetic embedded run is `exact key=9007199254740993, normalized decimal=12.3; old reader absent`. The console explicitly reports durability and networking unsupported in this volatile profile.

Selected query profiles are independent, not one universal query capability. Run only one optional profile at a time; for example:

```sh
cargo run -p samueldb-example-embedded --bin embedded --no-default-features --features sql0-q0 --locked --offline
cargo run -p samueldb-example-embedded --bin embedded --no-default-features --features sdl0-q0 --locked --offline
cargo run -p samueldb-example-embedded --bin embedded --no-default-features --features sqlj1-local --locked --offline
cargo run -p samueldb-example-embedded --bin embedded --no-default-features --features agg0-grouped --locked --offline
```

These exercise specific local exact query contracts, not arbitrary SQL/SDL syntax or distributed execution. Additional selected reference profiles have their own owner contracts. See [embedded example](examples/embedded/src/main.contract.md) and [its exact feature manifest](examples/embedded/Cargo.toml).

### Verify transactional and archive behavior

The durable D1C-ID1 path remains a separately selected private Linux fixture. Run actual tests in a disposable environment rather than treat the example as a production writable instance:

```sh
cargo test -p samueldb-example-embedded --no-default-features --features g1-v-verify --locked --offline
cargo test -p samueldb-example-embedded --no-default-features --features d1c-fixture-verify --test transaction_boundaries --locked --offline
cargo test -p samueldb-example-embedded --no-default-features --features d1c-crash-recovery-verify --test crash_recovery --locked --offline
cargo run -p samueldb-example-backup-restore --bin backup_restore --no-default-features --features archive-id1-fixture --locked --offline
```

The durable tests provision their own private synthetic roots and exercise actual typed operations, WAL and recovery. Archive verification is not a writer promotion or production restoration command. Read [restore and promotion](docs/implementation/79-d1c-restore-and-promotion.md) and the [temporal design](crates/samueldb-temporal/SAMUELDB-TEMPORAL.md) for the strict boundaries.

For embedding development, start with the existing [embedded source](examples/embedded/src/main.rs) and the corresponding Core, Registry, Transaction, Security and Storage contracts instead of bypassing their admission or resource custody. Alter only synthetic demonstration data in a separate checkout. Production availability is determined by independently qualified profiles and accepted repository/CI/release evidence, not the presence of a source file or success of one example.
