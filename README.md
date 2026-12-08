# buf-rs

[![buf-tools crate version][badge-buf-tools]][crates-buf-tools]
[![buf-toolchain crate version][badge-buf-toolchain]][crates-buf-toolchain]

[badge-buf-tools]: https://img.shields.io/crates/v/buf-tools.svg
[badge-buf-toolchain]: https://img.shields.io/crates/v/buf-toolchain.svg
[crates-buf-tools]: https://crates.io/crates/buf-tools
[crates-buf-toolchain]: https://crates.io/crates/buf-toolchain

This repository can publish from an automated Buf-release trigger.
Decide whether that pipeline fits your requirements.

Rust workspace distributing the official [Buf][buf-github] CLI plus
`protoc-gen-buf-breaking` and `protoc-gen-buf-lint` via two crates:

- [buf-tools][crates-buf-tools] for Rust dependency integration
- [buf-toolchain][crates-buf-toolchain] for `cargo install buf-toolchain`

Build-time download is required: official Buf binaries are too large for the
crates.io package size limit (~10 MiB), so `buf-tools` does not vendor them like
smaller binary crates.

Repository: [github.com/canardleteer/buf-rs][repo-github]

[buf-github]: https://github.com/bufbuild/buf
[repo-github]: https://github.com/canardleteer/buf-rs

## Crate version tracks Buf

The published crate semver core is the upstream Buf release. After a
stable `X.Y.Z` is on crates.io, buf-rs-only follow-ups ship as
`{core}-hotfix.N`. Check for a hotfix if a build fails against a Buf
version you already pinned.

`1.70.0-hotfix.1` repairs `buf-tools` under `cargo install` when it is
a build dependency. The same Buf core is published for `buf-toolchain`.

See [crates.io publish channels](#cratesio-publish-channels-manual-workflow).

## Usage

Use `buf-tools` when Rust code needs resolved paths to the binaries, or
`buf-toolchain` when you want `cargo install` (or a `[build-dependencies]` hook)
to place `buf` and `protoc-gen-buf-*` in your bin directory.

### `buf-tools` (Cargo.toml dependency)

```toml
[dependencies]
# Example only: match Buf release to root Cargo.toml [workspace.package].version.
buf-tools = "1.40.0"
```

```rust
use std::process::Command;

let buf = buf_tools::buf_bin_path();
let _ = Command::new(buf).arg("--version").status();
```

### `buf-toolchain` (`cargo install` or build dependency)

Primary workflow:

```bash
cargo install buf-toolchain
```

The `build.rs` shares `buf-tools`’ `build_support` (verify, lock, targets) and
installs `buf` and `protoc-gen-buf-*` with plain names (`*.exe` on Windows). By
default those binaries go to `$CARGO_HOME/bin` (atomic install). `cargo install`
also installs `validate-cargo-buf-toolchain`. Run it after install for local
checks plus GitHub / crates.io checks, or set `BUF_RS_VALIDATE_OFFLINE=1` to skip
network I/O. Pass `--yaml` for a machine-readable triage report.

Alternatively, add `buf-toolchain` under `[build-dependencies]` so `cargo build`
runs the same `build.rs` without `cargo install`:

```toml
[build-dependencies]
# Example only: match root [workspace.package].version or your pin.
# Set default-features = false if you only need VERSION and the installer.
buf-toolchain = "1.40.0"
```

- `BUF_RS_TOOLCHAIN_BIN_DIR` (optional): install into this directory
  instead of `$CARGO_HOME/bin`.
- `CARGO_INSTALL_ROOT` (optional): if `BUF_RS_TOOLCHAIN_BIN_DIR` is
  unset, install under `<CARGO_INSTALL_ROOT>/bin`. `cargo install --root`
  does not reach `build.rs`.
- Otherwise binaries go to `$CARGO_HOME/bin` (or `~/.cargo/bin`).
- `BUF_RS_CACHE_DIR` (optional) overrides the download cache root.
- `BUF_RS_CACHE_LOCK_TIMEOUT_SECS` (optional, both crates) sets the maximum
  wait for another cache writer in positive whole seconds. The default is
  `120`. See [Cache lock wait timeout](#cache-lock-wait-timeout).
- `BUF_RS_RELEASE_BASE_URL` (optional) overrides the release asset base URL for
  both crates (and runtime validation in `validate-cargo-buf-toolchain`).
- `BUF_RS_VALIDATE_OFFLINE` (optional, `validate-cargo-buf-toolchain`): set to
  `1` to skip GitHub / crates.io (local checks only).
- `BUF_RS_SOURCE_BASE_URL` (optional, `buf-tools` only) overrides optional
  upstream source tarball base URL.
- `BUF_RS_BUILD_LOG` (optional, `buf-tools` only) controls build-script logging
  policy (`warn`, `verbose`, `silent`).
- `buf-tools` also supports source-controlled defaults in
  `[workspace.metadata.buf-tools.config]` and
  `[package.metadata.buf-tools.config]` (env vars still take precedence).

See [buf-toolchain/README.md](buf-toolchain/README.md) for full env-var
precedence and examples.

### Additional information

For crate-specific variants (including source bundle behavior), see
[buf-tools/README.md](buf-tools/README.md) and
[buf-toolchain/README.md](buf-toolchain/README.md).

### CI prewarm then offline builds

Use a shared cache directory in CI to prewarm online, then run offline:

```bash
BUF_RS_CACHE_DIR="$PWD/target/buf-rs-cache" \
  cargo build -p buf-tools -p buf-toolchain
BUF_RS_CACHE_DIR="$PWD/target/buf-rs-cache" CARGO_NET_OFFLINE=true \
  cargo build -p buf-tools -p buf-toolchain
```

### Cache lock wait timeout

Both crates hold a cache-slot lock during downloads and verification. A second
build waits up to 120 seconds by default. Increase
`BUF_RS_CACHE_LOCK_TIMEOUT_SECS` when a slow connection makes another build
hold that lock longer:

```bash
BUF_RS_CACHE_LOCK_TIMEOUT_SECS=300 cargo build -p buf-tools -p buf-toolchain
BUF_RS_CACHE_LOCK_TIMEOUT_SECS=300 cargo install buf-toolchain
```

Set it when building or installing the consumer crate. The value must be a
positive whole number of seconds that fits in a 64-bit unsigned integer.
Empty, zero, negative, fractional, nonnumeric, and out-of-range values fail the
build with an error naming the variable. Leaving it unset keeps the 120-second
default. Changing it reruns both crates' build scripts.

You can keep the setting in your project's `.cargo/config.toml`:

```toml
[env]
BUF_RS_CACHE_LOCK_TIMEOUT_SECS = "300"
```

This setting is environment-only; Cargo.toml metadata does not configure it.
It limits waiting for a peer, not the duration of your own HTTP requests.
Stale-lock recovery is separate: a lock can be removed when its owner is
detected as dead or its modification time is at least 600 seconds old.
Increasing the wait timeout does not change that rule, so stale recovery may
end a longer wait early.

## Which Buf version does this repo pin?

Authoritative: [Cargo.toml](Cargo.toml) `[workspace.package].version` (plain
`X.Y.Z`) and the matching `=X.Y.Z` pins on `buf-tools` / `buf-toolchain` under
`[workspace.dependencies]`. Each crate’s `build.rs` downloads the `bufbuild/buf`
tag `vX.Y.Z` from that core.

Examples in this file use a concrete version for copy-paste only. If they
drift from the manifest, trust `Cargo.toml`.

Reading the pinned core:

```bash
cargo xtask expected-buf-version
```

That prints `X.Y.Z` from `[workspace.package].version` (same rule as tests via
`BUF_EXPECT_VERSION`).

### `cargo xtask workspace set-buf-version`

Maintainers use this to set which upstream Buf release the workspace tracks
(plain `X.Y.Z` in the root `Cargo.toml`: `[workspace.package].version` plus
`=X.Y.Z` pins on `buf-tools` and `buf-toolchain`). You can pin an older
or a newer Buf release.

It is not the same as `cargo xtask publish apply-version`, which the publish
workflow uses on CI to apply `-dev.*` / `-rc.*` / `-hotfix.*` crate pre-release
suffixes for `dev` / `rc` / `hotfix` channels.

### Crates.io publish channels (manual workflow)

All channels use [publish-crates.yml](.github/workflows/publish-crates.yml)
(`workflow_dispatch` only). Maintainer detail: [`AGENTS.md`](AGENTS.md).

| Channel | Published version | When to use |
|---------|-------------------|-------------|
| `dev` | `{core}-dev.<run_id>` | CI pipeline validation (default) |
| `rc` | `{core}-rc.N` | Pre-stable testing with others |
| `hotfix` | `{core}-hotfix.N` | Post-stable buf-rs fix; same Buf `v{core}` |
| `stable` | committed `X.Y.Z` | Intentional stable crates.io release |

`hotfix` dispatches from `main` by default (`allow_hotfix_non_main` for
exceptional non-main refs). Do not bump workspace `X.Y.Z` to ship a buf-rs-only
fix when upstream Buf is unchanged — use `-hotfix.N` instead.

Change the pin (maintainers, outside CI): confirm the release exists on
[bufbuild/buf releases][buf-releases], then:

```bash
cargo xtask workspace set-buf-version X.Y.Z
cargo generate-lockfile
cargo xtask check
```

`cargo xtask check` injects `BUF_EXPECT_VERSION` from
`cargo xtask expected-buf-version` when you have not already set it.

[buf-releases]: https://github.com/bufbuild/buf/releases

## Supported targets

`buf-tools`’s `build.rs` resolves the compilation target to one of the official
`bufbuild/buf` release asset suffixes and downloads three binaries (`buf`,
`protoc-gen-buf-lint`, `protoc-gen-buf-breaking`). If the crate’s pinned Buf
version predates a target’s introduction, the build fails fast before any HTTP
fetch with a clear error.

| Asset suffix      | Rust target triples                                        | Min Buf |
| ----------------- | ---------------------------------------------------------- | ------- |
| `Linux-x86_64`    | `x86_64-unknown-linux-{gnu,musl}`                          | 1.0.0   |
| `Linux-aarch64`   | `aarch64-unknown-linux-{gnu,musl}`                         | 1.0.0   |
| `Linux-armv7`     | `arm-unknown-linux-{gnueabihf,musleabihf}`                 | 1.47.0  |
| `Linux-ppc64le`   | `powerpc64le-unknown-linux-gnu`                            | 1.54.0  |
| `Linux-riscv64`   | `riscv64gc-unknown-linux-gnu`, `riscv64-unknown-linux-gnu` | 1.54.0  |
| `Linux-s390x`     | `s390x-unknown-linux-gnu`                                  | 1.56.0  |
| `Darwin-x86_64`   | `x86_64-apple-darwin`                                      | 1.0.0   |
| `Darwin-arm64`    | `aarch64-apple-darwin`                                     | 1.0.0   |
| `Windows-x86_64`  | `x86_64-pc-windows-{gnu,msvc}`                             | 1.0.0   |
| `Windows-arm64`   | `aarch64-pc-windows-{gnu,msvc}`                            | 1.0.0   |
| `FreeBSD-x86_64`  | `x86_64-unknown-freebsd`                                   | 1.67.0  |
| `FreeBSD-arm64`   | `aarch64-unknown-freebsd`                                  | 1.67.0  |
| `OpenBSD-x86_64`  | `x86_64-unknown-openbsd`                                   | 1.67.0  |
| `OpenBSD-arm64`   | `aarch64-unknown-openbsd`                                  | 1.67.0  |

Tooling can read the same data from:

```bash
cargo metadata --format-version 1 -p buf-tools
```

Look under `packages[].metadata."buf-tools".targets`.

### Examples

Run these from the repository root (examples use [`examples/`](examples/) as
cwd so paths like `proto/` resolve).

[`buf_lint`](examples/buf_lint.rs) runs `buf lint` on the sample under
[`examples/proto/`](examples/proto/):

```bash
cargo run -p buf-tools-examples --example buf_lint
```

First build downloads Buf binaries (HTTPS to GitHub). Optional cache pin:

```bash
BUF_RS_CACHE_DIR="$PWD/target/buf-rs-cache" \
  cargo run -p buf-tools-examples --example buf_lint
```

[`protoc_with_buf_plugins`](examples/protoc_with_buf_plugins.rs) runs `protoc`
from `protoc-bin-vendored` (see [`examples/Cargo.toml`](examples/Cargo.toml)) and
wires `protoc-gen-buf-lint` and `protoc-gen-buf-breaking` from `buf-tools`. It
checks [`weather.proto`](examples/proto/acme/weather/v1/weather.proto) with lint
and breaking detection against a Buf binary image baseline.

Generate that baseline once under [`examples/proto/`](examples/proto/). The
locator builds `buf-tools` and uses `jq` to read the executable path reported by
Cargo. This works with the build directory layouts before and since Cargo 1.100.

```bash
BUF="$(bash .github/ci-scripts/find-built-buf.sh)"
( cd examples/proto && "$BUF" build -o breaking_against.binpb . )
```

Then:

```bash
cargo run -p buf-tools-examples --example protoc_with_buf_plugins
```

Use the same optional `BUF_RS_CACHE_DIR` as above to keep Buf artifacts under the
workspace.

## Tests

Local quality loop (`fmt`, `check`, `clippy`, `test`):

```bash
cargo xtask check
```

`cargo xtask ci` is the same command. `cargo xtask check --only fmt,test`
narrows the set. When `BUF_EXPECT_VERSION` is unset, `check` injects the
workspace Buf core into the test step.

`cargo xtask coverage` (default `llvm-cov`) writes
`target/coverage/llvm-cov/html/index.html`. `coverage --open` and
`coverage-open` generate a fresh report first.

After the quality loop, run the examples the same way CI does. This command
uses the same locator and requires `jq`.

```bash
bash .github/ci-scripts/run-examples.sh
```

To choose where `buf-tools` exposes the binaries, set `BUF_RS_LAYOUT_MODE`
when running the locator or the examples. [Buf artifact layouts](buf-tools/README.md#layout-mode-buf_rs_layout_mode)

```bash
BUF_RS_LAYOUT_MODE=cache-link bash .github/ci-scripts/run-examples.sh
```

Integration images (Debian slim + Alpine) are not part of `check`. Build
and run them locally with a Docker or Buildah engine (network required):

```bash
cargo xtask image all
```

`image debian` / `image alpine` build one base. That path-preinstalls
`buf-toolchain` from this worktree and prints `validate-cargo-buf-toolchain --yaml`
before the examples. Registry-mode smoke (published crate on crates.io):

```bash
TEST_CRATE_VERSION=1.73.0-dev.<run_id> bash .github/ci-scripts/run-integration-docker.sh
```

Equivalent Cargo-only test run:

```bash
BUF_RS_CACHE_DIR="$PWD/target/buf-rs-cache"
BUF_EXPECT_VERSION="$(cargo xtask expected-buf-version)"
echo "Expected Buf Version: ${BUF_EXPECT_VERSION}"
cargo test --workspace --locked
```

- `BUF_EXPECT_VERSION` must match the workspace Buf core `X.Y.Z`.
- `cargo xtask expected-buf-version` reads `[workspace.package].version` in the
  root `Cargo.toml`.
- You can set `BUF_EXPECT_VERSION` manually instead if you prefer.
- Workspace tests include a nested `DOCS_RS=1` rustdoc smoke for both
  crates (no network). See [buf-tools/README.md](buf-tools/README.md)
  (Documentation builds) and
  [buf-toolchain/README.md](buf-toolchain/README.md).

### Post-publish testing

After a version is on crates.io, you can run the same registry-only smoke
the manual publish workflow uses (minimal Docker context, no workspace `path`
deps). [`.github/ci-scripts/run-integration-docker.sh`](.github/ci-scripts/run-integration-docker.sh)
stages [`rust-toolchain.toml`](rust-toolchain.toml), the integration
manifest under [`.github/ci/integration/`](.github/ci/integration/), and
mirrored [`examples/`](examples/) sources. It builds the Debian and Alpine
images and runs the entrypoint (`cargo add buf-tools`, `cargo install
buf-toolchain`, `buf --version` vs crate semver core, `buf build` for
the example baseline, both examples).

`TEST_CRATE_VERSION` must be a published semver (whatever you shipped),
not only the value in `Cargo.toml`:

```bash
TEST_CRATE_VERSION=1.41.0-rc.1 bash .github/ci-scripts/run-integration-docker.sh
TEST_CRATE_VERSION=1.41.0-hotfix.1 bash .github/ci-scripts/run-integration-docker.sh
```

Or pass the same string as the first argument. Requires Docker (default) or set
`DOCKER=podman`. More detail: [`.github/ci/integration/README.md`](.github/ci/integration/README.md).

Set `TEST_RUST_TOOLCHAIN` on either local integration command to test a
specific Rust version. The container uses it for dependency resolution, installs,
and example builds. The default comes from `rust-toolchain.toml`.

```bash
TEST_RUST_TOOLCHAIN=1.89.0 cargo xtask image all
TEST_RUST_TOOLCHAIN=1.89.0 TEST_CRATE_VERSION=1.76.0-rc.1 \
  bash .github/ci-scripts/run-integration-docker.sh
```

## GitHub workflows

Workflow YAML files live under [`.github/workflows/`](.github/workflows/).
Each file's header comments cover repository settings and tokens. Those
notes are not duplicated here.

| Workflow | Role |
|----------|------|
| [rust-tests.yml](.github/workflows/rust-tests.yml) | On push / pull_request to main: `cargo xtask check`, then examples, then `cargo publish --dry-run` for both crates (matrix: Linux amd64/arm64, macOS arm64, Windows amd64), plus an `audit` job (`cargo deny` licenses/sources, `cargo audit`). |
| [publish-crates.yml](.github/workflows/publish-crates.yml) | Manual workflow_dispatch for crates.io dev / rc / hotfix / stable; includes post-publish integration (Docker) after a successful upload. |
| [buf-upstream-watch.yml](.github/workflows/buf-upstream-watch.yml) | Schedule (every 2 days), workflow_dispatch, repository_dispatch: proposes a bump PR when [bufbuild/buf](https://github.com/bufbuild/buf) releases/latest is newer than the workspace pin. Opens that PR with a GitHub App (or collaborator PAT), not `GITHUB_TOKEN`, so required `pull_request` checks attach. |

Maintainer-oriented detail: [`AGENTS.md`](AGENTS.md).

## License

Rust sources in this repository are licensed under the MIT license. See
[LICENSE](LICENSE).

The workspace does not vendor Buf binaries inside crates.io packages. The
official [Buf][buf-github] CLI and `protoc-gen-buf-*` plugins are downloaded at
build time from upstream `bufbuild/buf` GitHub releases (Apache-2.0) on the
consumer machine and verified via `sha256.txt` + minisign. See
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
