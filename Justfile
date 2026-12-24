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

try: try-rust try-python try-node

[no-exit-message]
try-rust:
    @just _with-env cargo run -p espn_sdk --example quick_look --quiet

[no-exit-message]
try-python:
    @test -x target/venv/bin/maturin || { python3 -m venv target/venv && target/venv/bin/pip install --quiet "maturin>=1.9,<2"; }
    @cd crates/espn_sdk_py && VIRTUAL_ENV="$PWD/../../target/venv" ../../target/venv/bin/maturin develop --quiet
    @just _with-env target/venv/bin/python crates/espn_sdk_py/examples/quick_look.py

[no-exit-message]
try-node:
    @cd crates/espn_sdk_node && npm ci --silent && npx napi build --platform >/dev/null
    @just _with-env node crates/espn_sdk_node/examples/quick_look.mjs

latest:
    git switch main
    git pull --ff-only
    just try

playground:
    cargo run -p espn_sdk_playground

[no-exit-message]
live-check:
    @just _with-env cargo run -p espn_sdk --example live_check --quiet

[no-exit-message]
_with-env +command:
    @if [ -f .env ]; then just --dotenv-path .env _run {{command}}; else {{command}}; fi

[no-exit-message]
_run +command:
    @{{command}}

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
