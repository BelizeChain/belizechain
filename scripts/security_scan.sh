#!/usr/bin/env bash
# Rust security scan for BelizeChain.
#
# Runs the checks that are available locally and writes reports to
# security-reports/<timestamp>/. Hard checks (audit, deny, extrinsic guards)
# fail the script; optional tools are skipped with a note when not installed.
#
# Usage: scripts/security_scan.sh [--skip-audit] [--skip-deny]
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${SECURITY_REPORT_DIR:-$ROOT/security-reports/$(date -u +%Y%m%dT%H%M%SZ)}"
mkdir -p "$OUT_DIR"

SKIP_AUDIT=0
SKIP_DENY=0
for arg in "$@"; do
    case "$arg" in
        --skip-audit) SKIP_AUDIT=1 ;;
        --skip-deny) SKIP_DENY=1 ;;
        *) echo "unknown argument: $arg" >&2; exit 2 ;;
    esac
done

hard_failures=0
note() { echo "==> $*"; }
have() { command -v "$1" >/dev/null 2>&1; }

run_required() {
    local name="$1"; shift
    note "$name"
    if timeout -k 10 240 "$@" >"$OUT_DIR/$name.log" 2>&1; then
        echo "  PASS ($OUT_DIR/$name.log)"
    else
        echo "  FAIL ($OUT_DIR/$name.log)"
        hard_failures=$((hard_failures + 1))
    fi
}

run_optional() {
    local name="$1" tool="$2"; shift 2
    if ! have "$tool"; then
        echo "==> $name: SKIP ($tool not installed)"
        return
    fi
    note "$name"
    if timeout -k 10 240 "$@" >"$OUT_DIR/$name.log" 2>&1; then
        echo "  PASS ($OUT_DIR/$name.log)"
    else
        echo "  WARN ($OUT_DIR/$name.log)"
    fi
}

cd "$ROOT" || exit 1

if [ "$SKIP_AUDIT" -eq 0 ]; then
    run_required cargo-audit cargo audit --json
else
    echo "==> cargo-audit: skipped by flag"
fi

if [ "$SKIP_DENY" -eq 0 ]; then
    run_required cargo-deny cargo deny check
else
    echo "==> cargo-deny: skipped by flag"
fi

run_required extrinsic-guards python3 scripts/check_extrinsic_guards.py

run_optional clippy-security cargo clippy --workspace --all-targets --quiet -- \
    -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic
run_optional cargo-geiger cargo geiger --output-format Json
run_optional cargo-machete cargo machete
run_optional cargo-mutants cargo mutants --in-place --no-shuffle --timeout 120

SHARED_DIR="${SECURITY_SHARED_DIR:-$ROOT/../infra/security}"
if [ -f "$SHARED_DIR/semgrep/belizechain.yml" ]; then
    run_optional semgrep semgrep scan --metrics=off --disable-version-check \
        --config "$SHARED_DIR/semgrep/belizechain.yml" \
        --json --output "$OUT_DIR/semgrep.json" .
else
    echo "==> semgrep: SKIP ($SHARED_DIR/semgrep/belizechain.yml not found)"
fi

if [ -f "$SHARED_DIR/gitleaks.toml" ]; then
    run_optional gitleaks gitleaks detect --config "$SHARED_DIR/gitleaks.toml" \
        --report-format json --report-path "$OUT_DIR/gitleaks.json" --no-git
else
    echo "==> gitleaks: SKIP ($SHARED_DIR/gitleaks.toml not found)"
fi

echo
echo "Reports written to $OUT_DIR"
if [ "$hard_failures" -gt 0 ]; then
    echo "Security scan FAILED ($hard_failures hard check(s))."
    exit 1
fi
echo "Security scan completed with no hard failures."
