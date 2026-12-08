# Agent / maintainer operations

Concise rules for coding agents. User-facing commands stay in
[`README.md`](README.md).

For work under [`xtask/`](xtask/), also read and follow
[`xtask/AGENTS.md`](xtask/AGENTS.md).

## Development tasks (`cargo xtask`)

- Canonical local quality command: `cargo xtask check`. `cargo xtask ci`
  is the same command. Registered steps are `fmt`, `check`, `clippy`, and
  `test`. [`.github/workflows/rust-tests.yml`](.github/workflows/rust-tests.yml)
  runs `cargo xtask check`, then examples via
  [`.github/ci-scripts/run-examples.sh`](.github/ci-scripts/run-examples.sh).
  Keep those callers aligned when the command changes. Do not make the
  xtask inspect a CI provider declaration.
- Also adopted: `cargo xtask coverage` and `coverage-open`, and
  `cargo xtask image` (`debian` / `alpine` / `all`).
- Intentionally omitted: `profile` / `profile-open`, and `mcp-test`.
  See [`xtask/AGENTS.md`](xtask/AGENTS.md) for why.
- Repository-specific handles stay: `expected-buf-version`,
  `publish resolve|apply-version|verify-summary`, and
  `workspace set-buf-version`.
- Prefer `cargo xtask` over new Python scripts for typed, cross-platform,
  Cargo-aware development orchestration. Inspect overlapping Python
  scripts and propose a migration, but obtain user approval before
  replacing a mature script or changing callers. Retain Python where its
  ecosystem or data-processing strengths materially fit better. The
  upstream-watch semver compare in
  [`.github/ci-scripts/bufsemver_upstream_is_newer.py`](.github/ci-scripts/bufsemver_upstream_is_newer.py)
  is one such retained helper.
- When an xtask command needs async I/O or concurrency, `tokio` and
  `tracing` are appropriate. Leave synchronous commands synchronous.

## Two different “versions”

Authoritative Buf pin: `[workspace.package].version` and the `version = "=…"`
pins on `buf-tools` / `buf-toolchain` in the root [`Cargo.toml`](Cargo.toml).
That plain `X.Y.Z` core selects the upstream GitHub tag `vX.Y.Z`. Any concrete
version called out elsewhere in this file or in [`README.md`](README.md) is an
example unless it matches that manifest. Always trust the workspace
`Cargo.toml` when they disagree.

Set the Buf pin locally (outside CI): after confirming
[`bufbuild/buf`](https://github.com/bufbuild/buf/releases) has tag `vX.Y.Z`:

1. `cargo xtask workspace set-buf-version X.Y.Z`
2. `cargo generate-lockfile`
3. `cargo xtask check`

`cargo xtask check` injects `BUF_EXPECT_VERSION` from
`cargo xtask expected-buf-version` when you have not already set it.

Read the current core with `cargo xtask expected-buf-version` (from
`[workspace.package].version` in the root `Cargo.toml`, same `X.Y.Z` as tests
expect via `BUF_EXPECT_VERSION`).

Those fields track two related notions:

- Upstream Buf release: GitHub tag `vX.Y.Z` (illustrative example: `v1.40.0`),
  assets under `bufbuild/buf` releases. The `buf` binary’s `--version` reports
  this line (no crate pre-release suffix).
- Crate semver: the workspace manifest fields above, and what you publish to
  crates.io.

For canary publishes, crate semver must not equal the final stable slot
(e.g. `1.40.0`) until you intentionally ship stable. The manual publish
workflow defaults to `dev`: `{core}-dev.<github.run_id>` (pipeline validation).
Use `rc` with `rc_number` for `{core}-rc.N` when testing with others. After
stable `X.Y.Z` is on crates.io, use `hotfix` with `hotfix_number` for
`{core}-hotfix.N` when buf-rs packaging needs a follow-up fix without changing the
upstream Buf pin. Never burn the stable slot until you intentionally ship
`stable`.

Crate semver tracks the Buf binary, not an independent series. The core semver
(before any `-` pre-release) MUST match the upstream Buf release that
`buf --version` corresponds to. Never invent a crates-only semver patch bump
such as `1.40.1` when Buf is still shipping `1.40.0`. If stable is burned or
needs a buf-rs-only follow-up, recover with **`-hotfix`** pre-release identifiers
(e.g. `1.40.0-hotfix.1`) so the published version still reflects the same Buf
release, not a fabricated crate lineage.

## `buf-tools` packaging (download at build + crates.io cap)

- Published `.crate`: Rust sources, `build.rs`, and `build_support/**` only. No
  Buf executables ship in the tarball; they exceed crates.io’s ~10 MiB upload
  limit. Consumers’ `build.rs` downloads official release assets, verifies
  minisign + `sha256.txt`, and caches under `BUF_RS_CACHE_DIR` or
  `~/.cache/buf-tools/` (see [`buf-tools/README.md`](buf-tools/README.md)).

### Maintainer note: buf-tools configuration sources

When changing `buf-tools` configuration behavior, keep all related config
sites, call sites, and docs aligned:

1. Environment variables (highest precedence): `BUF_RS_LAYOUT_MODE`,
   `BUF_RS_BUILD_LOG`, `BUF_RS_CACHE_DIR`, `BUF_RS_RELEASE_BASE_URL`,
   `BUF_RS_SOURCE_BASE_URL`, `BUF_RS_CACHE_LOCK_TIMEOUT_SECS`.
2. Workspace metadata defaults:
   `[workspace.metadata.buf-tools.config]` in the consumer `Cargo.toml`.
3. Package metadata overrides:
   `[package.metadata.buf-tools.config]` in the consumer `Cargo.toml`.
4. Optional env injection via `.cargo/config.toml` `[env]`.

`BUF_RS_CACHE_LOCK_TIMEOUT_SECS` is shared by both crates and is
environment-only (no metadata key). It accepts positive whole seconds,
defaults to `120`, and leaves the existing 600-second stale-lock rule intact.
Keep `buf-tools/build_support/lock.rs`, both `build.rs` env-rerun lists,
the validator's environment snapshot, and all three READMEs aligned when
changing it.

Primary config resolution/consumption call sites:

- [`buf-tools/build.rs`](buf-tools/build.rs) (effective value resolution and
  usage).
- [`buf-tools/build_support/config.rs`](buf-tools/build_support/config.rs)
  (metadata parsing + precedence merge).

Documentation that must stay in sync when keys/preference/precedence change:

- [`buf-tools/README.md`](buf-tools/README.md)
- workspace [`README.md`](README.md)

Consumer-facing hotfix section titled **Crate version tracks Buf** (crate
version tracks Buf; post-stable buf-rs fixes ship as `{core}-hotfix.N`;
illustrative example line). Keep these three aligned when the message or
example changes:

- workspace [`README.md`](README.md)
- [`buf-tools/README.md`](buf-tools/README.md) (ships on crates.io / docs.rs)
- [`buf-toolchain/README.md`](buf-toolchain/README.md) (ships on crates.io /
  docs.rs)

The root README uses a repo-local anchor for publish channels; crate READMEs
link `[repo-publish-channels]` to the same section on GitHub.

## Documentation Style Guide (markdown files)

Write like you are explaining something to a colleague. Be direct, specific,
and concise.

### Voice and Tone

- Use active voice. "protobuf-mdbook will generate markdown from `proto`" not
  "markdown from `proto` is created by protobuf-mdbook."
- Use second person ("you") when addressing the reader.
- Use present tense. "The command returns an error" not "The command will
  return an error."
- State facts. Do not hedge with "simply," "just," "easily," or "of course."

### Things to Avoid

These patterns are common in hard-to-read text and erode trust with technical
readers. Remove them during review.

| Pattern | Problem | Fix |
|---|---|---|
| Unnecessary bold | "This is a **critical** step" on routine instructions. | Reserve bold for UI labels, parameter names, and genuine warnings. |
| Em dashes everywhere | "The protoc-gen-mdbook — which runs in Docker — creates markdown." | Use commas or split into two sentences. Em dashes are fine sparingly but should not appear multiple times per paragraph. |
| Superlatives | "protobuf-markdown provides a powerful, robust, seamless experience." | Say what it does, not how great it is. |
| Hedge words | "Simply run the command" or "You can easily configure..." | Drop the adverb. "Run the command." |
| Emoji in prose | "🚀 Let's get started!" | No emoji in documentation prose. |
| Rhetorical questions | "Want to secure your agents? Look no further!" | State the purpose directly. |

## Publishing

Publishable crates: `buf-tools` and `buf-toolchain` (see root
[`Cargo.toml`](Cargo.toml) `[workspace.package]` and `[workspace.dependencies]`
pins; keep them in sync when changing the pinned Buf version).

- `cargo publish --dry-run` does not consume a version on crates.io (safe
  rehearsal).
- **Stable `X.Y.Z` is irreversible:** a first successful publish of that
  version cannot be replaced with different crate contents; yank does not free
  the semver slot. Double-check Buf upstream alignment and run `rust-tests`
  (includes dry-run) before shipping stable.

### Manual publish workflow

See [`.github/workflows/publish-crates.yml`](.github/workflows/publish-crates.yml).

- Trigger: `workflow_dispatch` only (no automatic upload).
- Jobs: `verify` runs packaging `cargo publish --dry-run` for both crates;
  `upload` runs `cargo publish` for both crates. Both jobs use environment
  `crates-io-publish` so environment-scoped `CRATES_IO_TOKEN` is visible
  (GitHub does not expose environment secrets to jobs that omit
  `environment:`). `upload` runs after `verify` only if `verify`’s token gate
  sees `CRATES_IO_TOKEN` (repository secret or environment secret). While the
  repo stays private, leave that secret unset so `upload` never runs; after the
  repo is public, add the secret and optionally **Required reviewers** on
  `crates-io-publish` (Free/Pro/Team: [public repos
  only](https://docs.github.com/en/actions/reference/deployments-and-environments#required-reviewers)).
  Note: **Required reviewers** (if enabled) apply to every job that references
  the environment, so `verify` may wait for approval before dry-run and
  `upload` may wait again. Tune environment rules or use a repository-level
  token if you want lighter gating.
- Channels: `dev` (default) → `{core}-dev.<run_id>`; `rc` →
  `{core}-rc.<rc_number>` (`rc_number` input, integer > 0); `hotfix` →
  `{core}-hotfix.<hotfix_number>` (`hotfix_number` input, integer > 0); `stable`
  → committed `X.Y.Z` only. `dev` / `rc` / `hotfix` run
  `cargo xtask publish apply-version`, `cargo generate-lockfile`, then
  `cargo publish --allow-dirty --locked` (ephemeral `Cargo.toml` / `Cargo.lock`,
  not committed).
- Crate READMEs before publish: read [`buf-tools/README.md`](buf-tools/README.md)
  and [`buf-toolchain/README.md`](buf-toolchain/README.md) in those crate
  directories. Each published crate shows its own `README.md` on crates.io,
  not the workspace root README. Confirm the heading is the crate name,
  **Crate version tracks Buf** is present, and the crates.io, docs.rs, and
  GitHub publish-channel links resolve.
- Stable: requires `channel=stable`, dispatch from `main`, `inputs.ref` set to
  `main`, and `confirm_stable_version` matching
  `[workspace.package].version`; no `--allow-dirty`; no in-runner ephemeral
  manifest version (dev/rc/hotfix). Use `dev` or `rc` to exercise non-`main`
  refs. `hotfix` defaults to the same main-only ref policy as `stable`; set
  `allow_hotfix_non_main` for an exceptional non-main hotfix.
- Crate pre-release vs Buf binary: Crate versions may include `-dev.*`,
  `-rc.*`, or `-hotfix.*` for buf-rs packaging only. `build.rs` still
  downloads the stable Buf GitHub release `v{major}.{minor}.{patch}` from
  `CARGO_PKG_VERSION` (see
  `buf-tools/build.rs` / `buf-toolchain/build.rs`). The verify job summary
  prints resolved buf for buf-tools and resolved buf for buf-toolchain via
  `cargo xtask publish verify-summary` (uses the `semver` crate); that output
  must stay aligned with both `build.rs` files.
- Maintainer priority: When changing publish/versioning or the verify summary,
  update `xtask` (`verify-summary`, `resolve`, `apply-version`), the workflow
  YAML header comments (source-of-truth block), and, if the rule changes,
  `buf-tools/build.rs` and `buf-toolchain/build.rs` together.
- Post-publish integration: After `upload` succeeds, job
  `post-publish-integration` builds **both** sibling images (Debian
  `slim-bookworm` mapping and Alpine `alpine` mapping via
  `RUST_DOCKER_TAG`) from the same staged context and runs the same
  `entrypoint.sh` on each: `cargo add buf-tools`, `cargo install
  buf-toolchain`, `validate-cargo-buf-toolchain --yaml`, `buf --version`
  vs crate semver core, `buf build`, then both examples. Failure fails
  the workflow.
  `verify` exposes `publish_version` for `TEST_CRATE_VERSION`. Skipped
  when `upload` is skipped (no token). Registry Dockerfiles must build
  when `path-src/` is absent: `crates-io-publish` often dispatches the
  workflow file from `main` while `inputs.ref` checks out a PR.
  Local path-preinstall (no published crate): `cargo xtask image all`.
  Local registry smoke: `run-integration-docker.sh`. After any `dev` /
  `rc` / `hotfix` upload from a PR, ask the user to run the local
  consume/install matrix below.
- Artifacts: Each job uploads `Cargo.toml`, `buf-tools/Cargo.toml`, and
  `buf-toolchain/Cargo.toml` for debugging (requires `permissions.actions:
  write` on the workflow).
- Upload skipped (green run): if `verify` does not see `CRATES_IO_TOKEN`,
  `upload` is skipped. Safe for private repos and dry testing. If the token
  lives only under environment `crates-io-publish`, both `verify` and `upload`
  must declare that `environment` (the workflow does). Remove the `upload`
  job’s `if:` gate (see TEMP comment in the YAML) once you always want
  `upload` to run.
- Publish helpers: [`xtask`](xtask/), `cargo xtask publish resolve`,
  `apply-version`, `verify-summary`, `cargo xtask expected-buf-version`, and
  `cargo xtask workspace set-buf-version` (alias in
  [`.cargo/config.toml`](.cargo/config.toml); uses `--locked`). See pinning
  below.

### Pinning the workspace Buf release (`set-buf-version`)

`cargo xtask workspace set-buf-version X.Y.Z` updates the root
[`Cargo.toml`](Cargo.toml) in one step: `[workspace.package].version` and the
`version = "=X.Y.Z"` entries for `buf-tools` and `buf-toolchain` under
`[workspace.dependencies]`. Use a plain `X.Y.Z` (no pre-release) that matches
an existing `bufbuild/buf` tag `vX.Y.Z`.

This is for maintainers changing which upstream Buf release the workspace pins
(any direction, older or newer). It is not the same as `publish apply-version`,
which only rewrites the manifest on CI runners for `dev` / `rc` / `hotfix`
channels using `-dev.*` / `-rc.*` / `-hotfix.*` crate suffixes.

After running it: `cargo generate-lockfile`, then `cargo xtask check` (see
the numbered list under **Two different “versions”**).

### GitHub settings (before upload works)

1. Secret `CRATES_IO_TOKEN`: either repository (Settings → Secrets and
   variables → Actions) or environment `crates-io-publish` (Environment
   secrets). The publish workflow assigns `verify` and `upload` both to
   `environment: crates-io-publish` so environment-scoped tokens are visible to
   the verify-step gate and to `CARGO_REGISTRY_TOKEN`. Omit the secret until
   the repo is public if you want `upload` disabled while private.
2. Environment `crates-io-publish`: Settings → Environments →
   `crates-io-publish` → **Configure environment** → optional **Required
   reviewers** or deployment-branch rules ([public-only reviewers on
   Free/Pro/Team](https://docs.github.com/en/actions/reference/deployments-and-environments#required-reviewers)).
   `verify` and `upload` both reference this environment, so each job may
   trigger the same protection rules (e.g. two review rounds if reviewers are
   required). Optional: **Deployment branches / tags** (e.g. `main` only,
   [Pro/Team
   private](https://docs.github.com/en/actions/reference/deployments-and-environments#deployment-branches-and-tags)).
3. Actions: enabled. Workflow-specific token needs and GitHub UI settings
   (**Workflow permissions**, secrets, environments) are documented in the
   comment headers at the top of each workflow under
   [`.github/workflows/`](.github/workflows/). See especially
   `publish-crates.yml` and `buf-upstream-watch.yml`.

Local one-off: `cargo publish -p buf-tools` / `buf-toolchain` from a clean
tree after `cargo publish -p … --dry-run`.

## CI (GitHub Actions)

- Tests: [`.github/workflows/rust-tests.yml`](.github/workflows/rust-tests.yml)
  on `push` and `pull_request` to `main`, matrix (linux amd64/arm64, macos
  arm64, windows amd64). Runs `cargo xtask check` (fmt, check, clippy,
  test) in the workflow, then both `buf-tools-examples` examples via
  [`.github/ci-scripts/run-examples.sh`](.github/ci-scripts/run-examples.sh),
  then `cargo publish -p buf-tools --dry-run --locked` and `buf-toolchain` (no
  token; packaging gate). A separate `audit` job runs `cargo deny check
  licenses sources` ([`.deny.toml`](.deny.toml)) and `cargo audit`. Keep the
  workflow's quality step aligned with `cargo xtask check`; the xtask does
  not inspect the workflow.
- Publish:
  [`.github/workflows/publish-crates.yml`](.github/workflows/publish-crates.yml),
  manual only (see **Publishing** above).
- Buf upstream watch:
  [`.github/workflows/buf-upstream-watch.yml`](.github/workflows/buf-upstream-watch.yml),
  scheduled / manual / `repository_dispatch` bump PRs when
  [bufbuild/buf](https://github.com/bufbuild/buf) `releases/latest` is newer
  than `cargo xtask expected-buf-version`. Open bump PRs with a GitHub App
  (preferred) or a collaborator fine-grained PAT so `pull_request` rust-tests
  and rumdl attach as required checks; do not use `GITHUB_TOKEN` for push or
  `gh pr create`. Settings, credentials, `curl` example, dev publish from
  the bump branch, and branch naming (`automated/buf/X.Y.Z`) are documented
  in that file’s header comments (and in the generated PR body).

## `rust-toolchain.toml` (Rust toolchain channel)

The repo root [`rust-toolchain.toml`](rust-toolchain.toml) sets `channel` to
`stable` so local rustup and CI track latest stable. `components` (`rustfmt`,
`clippy`) live in that file too.

GitHub Actions install the same compiler channel explicitly:

    uses: dtolnay/rust-toolchain@stable
    with:
      toolchain: stable
      components: rustfmt, clippy

The action tag `@stable` is the action version. `toolchain: stable` is rustc.
Pass `components` in the workflow because the action’s `toolchain:` input
overrides file-based toolchain selection. Keep the YAML `components` list
aligned with [`rust-toolchain.toml`](rust-toolchain.toml).

CI and local builds float with new Rust stables. Clippy or rustfmt can fail
on `main` when a stable ships; fix those in a follow-up. Consumer MSRV for
published crates stays `edition = "2024"` (Rust 1.85+) plus dependency
`rust-version` floors. This repo does not set `package.rust-version`.

Do not switch `channel` to an explicit `X.Y.Z` unless you intentionally freeze
the compiler. If you do, document why.

Integration Docker base: both `Dockerfile` and `Dockerfile.alpine` use
`ARG RUST_DOCKER_TAG` → `FROM rust:${RUST_DOCKER_TAG}`. Callers pass the
distro label from
[`.github/ci-scripts/rust-docker-tag-from-toolchain.sh`](.github/ci-scripts/rust-docker-tag-from-toolchain.sh)
(`debian`: `stable` → `slim-bookworm`, `X.Y.Z` → `X.Y-slim-bookworm`;
`alpine`: `stable` → `alpine`, `X.Y.Z` → `X.Y-alpine`). The publish
integration image builds set `pull: true` so GHA layer cache does not
freeze an old `library/rust` tag.

## Post-publish Docker integration (`.github/ci/integration/`)

Registry-only smoke test after a successful `upload` (see **Publishing** →
**Post-publish integration**). Whenever you edit
[`examples/Cargo.toml`](examples/Cargo.toml) (deps, `[[example]]`, paths,
`edition.workspace` / metadata), update the integration scaffold
[`.github/ci/integration/Cargo.toml`](.github/ci/integration/Cargo.toml) next
to the `Dockerfile`, and adjust
[`.github/ci/integration/README.md`](.github/ci/integration/README.md) /
`COPY` lists if paths change. Local smoke:
[`.github/ci-scripts/run-integration-docker.sh`](.github/ci-scripts/run-integration-docker.sh)
(same staging as CI).

### Local consume/install matrix after a crates.io publish

Post-publish Docker is a registry smoke, not a substitute for consumer
install paths. `crates-io-publish` may require dispatching
`publish-crates.yml` from `main` with `inputs.ref` set to the PR branch,
so that job can run an older staging recipe against a newer Dockerfile.

When you cut a `dev`, `rc`, or `hotfix` publish from a PR, ask the user
to exercise the published versions locally (or do it if they already
asked). Isolate Cargo so you do not overwrite the developer
`$CARGO_HOME/bin`: use a dedicated `CARGO_HOME`, `CARGO_INSTALL_ROOT`,
or `BUF_RS_TOOLCHAIN_BIN_DIR`. Share one `BUF_RS_CACHE_DIR` across
cases. `cargo install --root` is not visible to `build.rs`.

Cover at least:

- `buf-tools` as `[dependencies]`, as `[build-dependencies]`, and via
  `cargo add` at the published semver. Run `buf --version` (core must
  match) and `buf lint` on the examples proto.
- Consumer `cargo install` of a crate that lists `buf-tools` under
  `[build-dependencies]` (the layout that used to walk `OUT_DIR` for a
  project `target/`). Repeat with `BUF_RS_LAYOUT_MODE` of `cache`,
  `cache-link`, `cache-verified-link`, and `target`; with
  `BUF_RS_BUILD_LOG=verbose`; and after a prewarm with
  `CARGO_NET_OFFLINE=true`.
- `buf-toolchain` install: default features (helper binary). A featureless
  `cargo install buf-toolchain` / `buf-toolchain@<semver>` must not print
  `warning: none of the package's binaries are available for install using
  the selected features`. Also cover `--no-default-features` (Cargo skips
  the helper and still runs `build.rs`); isolated `$CARGO_HOME`,
  `CARGO_INSTALL_ROOT`, and `BUF_RS_TOOLCHAIN_BIN_DIR`; and
  `[build-dependencies]`. `buf` / `protoc-gen-*` follow that
  destination order, not `cargo install --root`.
- `validate-cargo-buf-toolchain` human text, `--yaml`, and
  `BUF_RS_VALIDATE_OFFLINE=1 --yaml`.
- crates.io README for `buf-tools` and `buf-toolchain` at the
  published semver. Fetch the crate page or
  `https://crates.io/api/v1/crates/<name>/<semver>/readme` (send a
  `User-Agent`). The body must be that crate's `README.md` from the
  crate directory at the published revision, not the workspace root
  README. The heading matches the crate name, **Crate version tracks
  Buf** is present, and the crates.io, docs.rs, and GitHub
  publish-channel links resolve. Fail if the readme is empty or looks
  like the workspace README.
- docs.rs for both crates at that semver. Poll
  `https://docs.rs/<crate>/<semver>/` until rustdoc finishes (not
  queued) or the build is reported as failed. Pre-releases are built.
  The post-publish check is that documentation builds. rustdoc has
  failed for these crates before. Do not treat missing rustdoc items
  as a consume-matrix failure; workspace `DOCS_RS=1` tests already
  cover the no-install path.
- Registry Docker: `TEST_CRATE_VERSION=<published>` and
  [`.github/ci-scripts/run-integration-docker.sh`](.github/ci-scripts/run-integration-docker.sh).

If a path fails, replay that path against the previous published
pre-release of the same Buf core (for example the last `-rc.N`) to
see whether the failure is new.

Do not record usernames, host home directories, or other machine-local
paths in this file, in crate READMEs, or in PR text. Describe isolation
with `$CARGO_HOME`, `CARGO_INSTALL_ROOT`, `BUF_RS_TOOLCHAIN_BIN_DIR`,
and `BUF_RS_CACHE_DIR` only.

## Linting

Before merging risky changes, prefer `cargo xtask check` (or a narrower
`--only` selection). That runs the registered `fmt`, `check`, `clippy`,
and `test` steps. Equivalent Cargo commands:

- `cargo fmt --all -- --check` (formatting gate; use `cargo fmt --all` to
  apply).
- `cargo clippy --workspace --locked --all-targets` (static analysis gate;
  narrow with `-p` when iterating on one crate).
- `cargo check --workspace --locked --all-targets`.
- `cargo test --workspace --locked` (set `BUF_EXPECT_VERSION` from
  `cargo xtask expected-buf-version`, or let `cargo xtask check` inject
  it when unset).
- `buf-toolchain` + `buf-tools/build_support`: `buf-toolchain/build_support`
  is a symlink to [`buf-tools/build_support`](buf-tools/build_support) so
  `cargo package -p buf-toolchain` packs the shared `*.rs` sources. `build.rs`
  and `src/lib.rs` include them via `#[path]` under `build_support/`. Changes
  to verify, lock, `write_executable`, `targets`, or `fetch` in
  `buf-tools/build_support/` affect both crates; run workspace tests when
  touching that tree.
- `buf-toolchain` layout contract: workspace `cargo test` does not prove
  nested-install behavior in isolation. Run
  `cargo test -p buf-toolchain --locked --test managed_bin_layout -- --ignored`
  when changing installer logic (requires network unless the nested build’s
  temp cache is warm). Destination for `buf` / `protoc-gen-*` is
  `BUF_RS_TOOLCHAIN_BIN_DIR`, then `$CARGO_INSTALL_ROOT/bin`, then
  `$CARGO_HOME/bin`. `cargo install --root` is not visible to `build.rs`.
- `buf-tools` `cargo install` layout (1.70.0-hotfix.1): unit tests in
  `build_support/layout.rs` (`maybe_resolve_target_layout_root`) run in
  normal `cargo test`. Nested install smoke is
  `cargo test -p buf-tools --locked --test cargo_install_layout -- --ignored`
  (CI runs this on linux-amd64 only, after workspace tests warm
  `BUF_RS_CACHE_DIR`).
- docs.rs (1.72.0-hotfix.1): `DOCS_RS=1` must stay **cache** layout with
  no `resolve_target_layout_root` walk. `buf-tools` writes placeholders
  under `OUT_DIR/bin` and emits layout `env!` values; `buf-toolchain`
  returns before HTTP or `$CARGO_HOME/bin` writes. Workspace `cargo test`
  runs nested `DOCS_RS=1` rustdoc for both crates
  (`buf-tools/tests/docs_rs_build.rs`,
  `buf-toolchain/tests/docs_rs_build.rs`).
- No `dirs` / `option-ext` (1.72.0-hotfix.2): `build_support/paths.rs`
  unit tests reject those names in `Cargo.lock`. `cargo deny check
  licenses` also rejects MPL-2.0.
- `buf-toolchain` `[[bin]]` / default `cargo install` (no feature flags):
  Cargo only `cargo install`s crates that expose a binary (or installable
  example). Default feature `validate-cli` must keep selecting that binary.
  A featureless `cargo install buf-toolchain` must not print `warning: none
  of the package's binaries are available for install using the selected
  features`. Nested lock:
  `cargo test -p buf-toolchain --locked --test cargo_install_default --
  --ignored` (CI runs this on linux-amd64 only, after workspace tests warm
  `BUF_RS_CACHE_DIR`). The installed binary is
  `validate-cargo-buf-toolchain` (package name remains `buf-toolchain`); it
  re-verifies `sha256.txt` / minisign against GitHub for the installed Buf
  core, optionally compares `releases/latest`, and probes crates.io for
  `buf-toolchain` when an upgrade exists (`BUF_RS_VALIDATE_OFFLINE=1` skips
  network). `buf` / `protoc-gen-buf-*` are installed by `build.rs`, not by that
  helper.

## Examples

Runnable examples live in [`examples/`](examples/) as the `buf-tools-examples`
package. Run with `cargo run -p buf-tools-examples --example <name>`.

For `protoc_with_buf_plugins`, generate the gitignored Buf image under
[`examples/proto/`](examples/proto/) first (see [`README.md`](README.md)).

## Buf release asset pattern (v1.0.0+)

All `bufbuild/buf` release assets for the v1.x line follow:

    <bin>-<Os>-<Arch>[.exe]

- `<bin>` ∈ `buf` | `protoc-gen-buf-lint` | `protoc-gen-buf-breaking`
- `<Os>`  ∈ `Linux` | `Darwin` | `Windows` | `FreeBSD` | `OpenBSD`
- `<Arch>` ∈ `x86_64` | `aarch64` | `arm64` | `armv7` | `ppc64le` | `riscv64` |
  `s390x`
- `.exe` only when `<Os>` = `Windows`. Optional `.tar.gz` / `.zip` wrappers are
  ignored.
- `Darwin` uses `arm64`; `Linux` uses `aarch64`; `Windows` uses both (`x86_64`,
  `arm64`).

The minisign signing key (`BUF_MINISIGN_PUBLIC_KEY_B64`) is unchanged since
v1.0.0 (key id `3f8bdc6c799c0154`). The in-signature algorithm flag flipped at
v1.12.0: v1.0.0–v1.11.0 use raw Ed25519 (`Ed`/RWQ); v1.12.0+ use
Ed25519+BLAKE2b-512 prehash (`ED`/RUQ). Both verify against the same public
key. [`build.rs`](buf-tools/build.rs) sets
`allow_legacy = core_ver < PREHASHED_MINISIGN_MIN_VERSION` (`"1.12.0"`) so the
legacy gate is opened only for releases that need it; v1.12.0+ keeps the strict
path that `minisign-verify` defaults to.

### Per-target minimum Buf version

- `Linux-x86_64`, `Linux-aarch64`, `Darwin-x86_64`, `Darwin-arm64`,
  `Windows-x86_64`, `Windows-arm64`: v1.0.0
- `Linux-armv7`: v1.47.0
- `Linux-ppc64le`, `Linux-riscv64`: v1.54.0
- `Linux-s390x`: v1.56.0
- `FreeBSD-x86_64`, `FreeBSD-arm64`, `OpenBSD-x86_64`, `OpenBSD-arm64`:
  v1.67.0

Encoded as `min_version` on each
[`ReleaseTarget`](buf-tools/build_support/targets.rs); [`build.rs`](buf-tools/build.rs)
fast-fails before any HTTP if the crate's pinned Buf version predates the
target's floor. The same table is mirrored in
`[package.metadata.buf-tools.targets]` of [`buf-tools/Cargo.toml`](buf-tools/Cargo.toml)
for `cargo metadata` / crates.io discovery, and a `#[test]` enforces the two
stay in sync. `[graph].targets` in [`.deny.toml`](.deny.toml) is derived from
the workspace manifests ([`Cargo.toml`](Cargo.toml),
[`buf-tools/Cargo.toml`](buf-tools/Cargo.toml),
[`buf-toolchain/Cargo.toml`](buf-toolchain/Cargo.toml)): today that is the
union of `rust_triples` under `[package.metadata.buf-tools.targets]`. If any of
those three files gains a new host (metadata, `cfg`, or target-specific deps),
add the matching rustc triple to `[graph].targets`. cargo-deny also accepts
`deny.toml` or `.cargo/deny.toml`.

### MAINTAINER NOTE: when adding/removing a target or changing a floor

The per-target floor table lives in four places by design (Rust drives
behavior; manifest metadata, README, and cargo-deny mirror it). Update
all four in the same change:

1. `pub const ALL` and `from_rust_triple` in
   [`buf-tools/build_support/targets.rs`](buf-tools/build_support/targets.rs)
   (Rust source of truth, what `build.rs` actually checks).
2. `[package.metadata.buf-tools.targets.<asset_suffix>]` in
   [`buf-tools/Cargo.toml`](buf-tools/Cargo.toml) (rendered on crates.io;
   readable via `cargo metadata`).
3. The "Supported targets" matrix in top-level [`README.md`](README.md)
   (front-of-listing visibility for `cargo add` users).
4. `[graph].targets` in [`.deny.toml`](.deny.toml), sourced from
   [`Cargo.toml`](Cargo.toml), [`buf-tools/Cargo.toml`](buf-tools/Cargo.toml),
   and [`buf-toolchain/Cargo.toml`](buf-toolchain/Cargo.toml) (union of
   `rust_triples` and any other host implied by those manifests; not the CI
   matrix). cargo-deny also reads `deny.toml` or `.cargo/deny.toml` if you
   rename the file.

The `cargo_metadata_matches_rust_const` `#[test]` catches drift between (1) and
(2), but not README or `.deny.toml` drift; keep (3) and (4) in sync by hand
whenever those Cargo.toml files change.

If you raise a target's
`min_version`, also confirm whether
[`PREHASHED_MINISIGN_MIN_VERSION`](buf-tools/build_support/verify.rs) still
describes the upstream signing-algorithm boundary; if Buf flips again, update
that constant and add fixtures + tests for the new mode.

When the crate's own pinned Buf version moves (e.g. `1.40.0` → `1.41.0`):

- Prefer `cargo xtask workspace set-buf-version X.Y.Z` (updates
  `[workspace.package].version` and `[workspace.dependencies]` `=` pins
  together).
- Run `cargo generate-lockfile` so [`Cargo.lock`](Cargo.lock) reflects the new
  version.
- Confirm the pin with `cargo xtask check` (`check` injects
  `BUF_EXPECT_VERSION` from `cargo xtask expected-buf-version` when unset).
- Optionally refresh example-only version mentions in [`README.md`](README.md) /
  this file so they stay helpful; they are not the source of truth.
