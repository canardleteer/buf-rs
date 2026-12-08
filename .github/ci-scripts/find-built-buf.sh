#!/usr/bin/env bash
# -----------------------------------------------------------------------------
# Build buf-tools and read the executable path from Cargo's build messages.
# Prints one absolute path to stdout, or exits non-zero with a message on stderr.
# -----------------------------------------------------------------------------
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [[ -n "${GITHUB_WORKSPACE:-}" ]]; then
  ROOT="$(cd "${GITHUB_WORKSPACE}" && pwd)"
else
  ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
fi
cd "$ROOT"

if ! command -v jq >/dev/null 2>&1; then
  echo "find-built-buf: jq is required to read Cargo build messages." >&2
  exit 1
fi

PACKAGE_ID="$(cargo pkgid --locked -p buf-tools)"
# Keep Cargo's package URI literal when invoking native jq under Git Bash.
BUF="$(
  cargo build -p buf-tools --locked --message-format=json-render-diagnostics |
    MSYS2_ARG_CONV_EXCL='*' jq --exit-status --join-output --slurp \
      --arg package_id "${PACKAGE_ID%$'\r'}" '
        [
          .[]
          | select(.reason == "build-script-executed" and .package_id == $package_id)
          | .env[]
          | select(.[0] == "BUF_RS_BUF_BIN")
          | .[1]
        ] | unique
        | if length == 1 and .[0] != "" then .[0]
          else error("expected one BUF_RS_BUF_BIN executable path from buf-tools")
          end
      '
)"

if [[ "$OSTYPE" == msys* || "$OSTYPE" == cygwin* ]]; then
  BUF="$(cygpath -u "$BUF")"
fi

# Cargo runs build.rs in the package directory.
if [[ "$BUF" != /* ]]; then
  BUF="${ROOT}/buf-tools/${BUF}"
fi
if [[ ! -f "$BUF" || ! -x "$BUF" ]]; then
  printf 'find-built-buf: the path reported by buf-tools is not executable: %s\n' "$BUF" >&2
  exit 1
fi

printf '%s\n' "$BUF"
