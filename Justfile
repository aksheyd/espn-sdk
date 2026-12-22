check:
    python3 scripts/gen_model_types.py --check
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

node:
    cd crates/espn_sdk_node && npm ci && npx napi build --platform --release

python:
    cd crates/espn_sdk_py && maturin develop

types:
    python3 scripts/gen_model_types.py

smoke: smoke-node smoke-python

smoke-node:
    cd crates/espn_sdk_node && npm ci && npx napi build --platform
    python3 scripts/fake_espn.py node crates/espn_sdk_node/test/smoke.mjs

smoke-python:
    python3 -m venv target/venv
    target/venv/bin/pip install --quiet "maturin>=1.9,<2"
    cd crates/espn_sdk_py && VIRTUAL_ENV="$PWD/../../target/venv" ../../target/venv/bin/maturin develop
    python3 scripts/fake_espn.py target/venv/bin/python crates/espn_sdk_py/tests/smoke.py

package: package-rust package-python package-node

package-rust:
    cargo package -p espn_sdk

package-python:
    cd crates/espn_sdk_py && maturin build --release --out ../../target/wheels && maturin sdist --out ../../target/wheels

package-node:
    cd crates/espn_sdk_node && npm ci && npx napi build --platform --release && npm pack --dry-run

check-version tag which="all":
    python3 scripts/check_version.py "{{tag}}" "{{which}}"

live-check:
    cargo run -p espn_sdk --example live_check --quiet

live-check-issue:
    #!/usr/bin/env bash
    set -euo pipefail
    log="$(mktemp)"
    status=0
    just live-check >"$log" 2>&1 || status=$?
    cat "$log"
    if [[ "$status" -eq 0 ]]; then
        rm -f -- "$log"
        exit 0
    fi
    if [[ "$status" -ne 1 ]]; then
        echo "live check could not start (exit $status); no issue opened" >&2
        rm -f -- "$log"
        exit "$status"
    fi
    bash scripts/open-read-issue.sh "$log"
    rm -f -- "$log"
    exit 1

scrub-fixture in out *flags:
    python3 scripts/scrub_fixture.py "{{in}}" "{{out}}" {{flags}}
