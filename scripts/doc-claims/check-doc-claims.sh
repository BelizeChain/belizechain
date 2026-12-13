#!/usr/bin/env bash
#
# check-doc-claims.sh — do the repos' docs and tooling agree with the code they describe?
#
# WHY THIS EXISTS
#   Docs and cross-repo references drift silently: a namespace is renamed, an
#   image pin moves, a referenced file is deleted. Between 2026-09 and 2026-10
#   every one of those was caught by hand, one conversation at a time. This
#   checker catches the MECHANICAL class automatically — deterministic greps
#   against real sources of truth. The SEMANTIC class ("is X actually live?")
#   still needs a live sweep: belizechain/.github/prompts/docs-alignment.prompt.md.
#
# USAGE
#   ./check-doc-claims.sh [path]        # path = a repo root, or a workspace root
#   ./check-doc-claims.sh --host        # also compare image pins against Ceiba's .env
#
#   Without arguments the script targets the repo it lives in. If that repo has
#   sibling BelizeChain repos next to it (belizechain/, kinich-quantum/, ...),
#   workspace mode turns on automatically and the cross-repo checks run too.
#
# EXIT
#   0 = all checks pass (or were skipped); 1 = at least one FAIL.
#
# IGNORES
#   A repo can exempt a failure by listing a substring per line (with a #reason)
#   in <repo>/.doc-claims-ignore. Exemptions print as "ignored" so they stay visible.
#
set -u

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOST_CHECK=0
TARGET=""
# Which host --host interrogates. This used to be a literal Ceiba IP baked into the ssh
# call, which after the 2026-10-06 migration is the wrong machine. From a workstation
# pass --host=<ip> or set HOST_TARGET=<ip>; on the host itself lib/host-env.sh resolves
# it. Unset and unresolvable is a loud skip, never a silent check of the wrong box.
HOST_TARGET="${HOST_TARGET:-}"

for arg in "$@"; do
  case "$arg" in
    --host) HOST_CHECK=1 ;;
    --host=*) HOST_CHECK=1; HOST_TARGET="${arg#--host=}" ;;
    *) TARGET="$arg" ;;
  esac
done

# shellcheck disable=SC1091
. "${SCRIPT_DIR}/lib/host-env.sh"

# ── colors (disabled with NO_COLOR) ────────────────────────────────────────
if [ -n "${NO_COLOR:-}" ]; then
  C_RED=""; C_GRN=""; C_YLW=""; C_DIM=""; C_RST=""
else
  C_RED=$'\033[0;31m'; C_GRN=$'\033[0;32m'; C_YLW=$'\033[0;33m'
  C_DIM=$'\033[2m'; C_RST=$'\033[0m'
fi

FAILS=0
SKIPS=0
pass() { printf '  %s✅ PASS%s %s\n' "$C_GRN" "$C_RST" "$1"; }
fail() { printf '  %s❌ FAIL%s %s\n' "$C_RED" "$C_RST" "$1"; FAILS=$((FAILS + 1)); }
skip() { printf '  %s⏭️  SKIP%s %s\n' "$C_YLW" "$C_RST" "$1"; SKIPS=$((SKIPS + 1)); }
section() { printf '\n%s── %s%s\n' "$C_DIM" "$1" "$C_RST"; }

# ── locate target + workspace ──────────────────────────────────────────────
resolve_root() { # $1 = dir to resolve; prints the git toplevel, or the dir itself
  local out
  out="$(cd "$1" 2>/dev/null && git rev-parse --show-toplevel 2>/dev/null)"
  if [ -n "$out" ]; then printf '%s\n' "$out"; else (cd "$1" && pwd); fi
}

if [ -n "$TARGET" ]; then
  ROOT="$(resolve_root "$TARGET")"
else
  ROOT="$(resolve_root "$SCRIPT_DIR/..")"
fi
PARENT="$(dirname "$ROOT")"

# Workspace detection: a dir counts as a workspace root when it directly
# contains BelizeChain repo folders — true for TARGET itself (pointed at the
# umbrella folder) or for its parent (pointed at one repo inside it).
has_repos() {
  local s
  for s in belizechain infra kinich-quantum nawal-ai pakit-storage gem ui; do
    [ -d "$1/$s/.git" ] || [ -d "$1/$s/.github" ] && return 0
  done
  return 1
}
WS=""
if has_repos "$ROOT"; then
  WS="$ROOT"
elif has_repos "$PARENT"; then
  WS="$PARENT"
fi

printf 'Doc-claims check — target: %s%s\n' "$ROOT" "${WS:+ (workspace mode: $WS)}"

# ── ignore helpers ─────────────────────────────────────────────────────────
# returns 0 when the failure line is exempted by <repo>/.doc-claims-ignore
is_ignored() { # $1 = repo root, $2 = failure line
  local igfile="$1/.doc-claims-ignore" line
  [ -f "$igfile" ] || return 1
  while IFS= read -r line; do
    case "$line" in ''|'#'*) continue ;; esac
    case "$2" in *"$line"*) return 0 ;; esac
  done < "$igfile"
  return 1
}

emitted() { # $1 = repo root, $2 = failure line
  if is_ignored "$1" "$2"; then
    printf '  %s⏭️  IGNORED%s %s\n' "$C_YLW" "$C_RST" "$2"
  else
    fail "$2"
  fi
}

# ── find loops (shared excludes) ───────────────────────────────────────────
md_files() { # $1 = dir
  # Excludes archive dirs on purpose: old_audits/, audit/ + audits/ (dated audit
  # records), docs/archive/ and ui-docs-archive/ are frozen snapshots of a past
  # state — their links describe what existed when they were written, not what
  # exists now.
  #
  # .doc-claims-src is excluded because the CI workflow checks THIS script out
  # there. That checkout is a full clone of belizechain, so without this the
  # checker walks its own source repo and reports belizechain's workspace-relative
  # links as dead in whatever repo happens to be calling it — which is exactly what
  # happened on the first run, in all seven fetching repos.
  #
  # .github/skills/ is excluded for the same class of reason as the archives: a
  # skill is a third-party instruction bundle whose markdown uses deliberate
  # placeholder links — `path/to/filename.ext` in an example invocation, and bare
  # identifiers such as `COMMENT_URL` inside fenced code samples that happen to
  # sit inside a link. None is a claim about this repository. Verified 2026-11-07:
  # all 22 dead-link findings came from `.github/skills/`, and removing only that
  # directory turned the run from FAILED to PASSED with no other finding moving.
  find "$1" -name '*.md' \
    -not -path '*/.git/*' -not -path '*/node_modules/*' -not -path '*/.next/*' \
    -not -path '*/.venv/*' -not -path '*/venv/*' -not -path '*/site-packages/*' \
    -not -path '*/target/*' -not -path '*/dist/*' -not -path '*/build/*' \
    -not -path '*/.doc-claims-src/*' \
    -not -path '*/.github/skills/*' \
    -not -path '*/old_audits/*' -not -path '*/audit/*' -not -path '*/audits/*' \
    -not -path '*/docs/archive/*' -not -path '*/ui-docs-archive/*' \
    2>/dev/null
}

strip_code_spans() { # stdin → stdout, with `inline code` removed
  # Without this, a doc that DOCUMENTS link syntax — e.g. the sentence explaining
  # that this check looks for a bracketed label followed by a parenthesised target
  # — reads as a dead link. That happened on 2026-10-14, in this repo's own state
  # doc. Code spans are not links, so they are removed before extraction. Only the
  # backtick-delimited part goes; anything else on the line is still checked.
  # The backticks must stay literal here — SC2016 assumes they were meant as
  # command substitution, which would defeat the whole point of this filter.
  # shellcheck disable=SC2016
  sed 's/`[^`]*`//g' 2>/dev/null
}

escapes_repo() { # $1 = repo root, $2 = candidate path (the file need not exist)
  # A cross-repo link such as ../../belizechain/docs/X.md is CORRECT in a workspace
  # checkout but can never resolve in single-repo CI, where the sibling was not
  # cloned. Resolving both sides separates "the file is gone" (a defect) from "the
  # file is not in this checkout" (not checkable here, so it must not fail the run).
  local root cand
  root="$(realpath -m -- "$1" 2>/dev/null)" || return 1
  cand="$(realpath -m -- "$2" 2>/dev/null)" || return 1
  case "$cand" in "$root"/*) return 1 ;; *) return 0 ;; esac
}

# ═══════════════════════════════════════════════════════════════════════════
# CHECK 1 — dead relative links in markdown (all repos)
#   Only markdown-link syntax [x](path) is checked. Bare backtick mentions and
#   absolute paths (/routes, /data/...) are deliberately ignored — too many
#   legitimate non-file targets. Catch: a link to a deleted/renamed file.
#   A link that resolves OUTSIDE the repo root is reported as a skip, not a
#   failure: it is valid in a workspace and simply not checkable in a single-repo
#   checkout. It stays visible so it never looks like it was verified.
# ═══════════════════════════════════════════════════════════════════════════
check_dead_links() { # $1 = repo root, $2 = repo label
  local repo="$1" label="$2" md target dir
  local findings
  findings="$(mktemp)"
  while IFS= read -r md; do
    dir="$(dirname "$md")"
    while IFS= read -r target; do
      # strip markdown wrapper pieces
      target="${target#](}"
      target="${target%)}"
      target="${target%% *}"      # drop "title" after a space
      target="${target#<}"; target="${target%>}"
      case "$target" in
        ''|'#'*|/*|*:*|*'{{'*|*'<'*|*'>'*) continue ;;   # anchors, absolute, schemes, templates
      esac
      target="${target%%#*}"       # drop in-file anchor
      [ -z "$target" ] && continue
      if [ ! -e "$dir/$target" ]; then
        if escapes_repo "$repo" "$dir/$target"; then
          printf 'OUTSIDE\t%s\t%s\t%s\n' "$label" "$md" "$target" >> "$findings"
        else
          printf 'DEAD\t%s\t%s\t%s\n' "$label" "$md" "$target" >> "$findings"
        fi
      fi
    done < <(strip_code_spans < "$md" | grep -oE '\]\([^)]+\)' 2>/dev/null)
  done < <(md_files "$repo")
  local n=0
  if [ -s "$findings" ]; then
    while IFS=$'\t' read -r kind lbl path tgt; do
      case "$kind" in
        OUTSIDE) skip "$lbl: cross-repo link escapes this checkout, not validated here: $path -> $tgt" ;;
        DEAD)    n=$((n + 1)); emitted "$repo" "$lbl: dead link: $path -> $tgt" ;;
      esac
    done < <(sort -u "$findings")
  fi
  rm -f "$findings"
  [ "$n" -eq 0 ] && pass "$label: all markdown links resolve"
}

# ═══════════════════════════════════════════════════════════════════════════
# CHECK 2 — image pins: .env.example vs the live Ceiba host  (--host, infra)
#   This is the drift that shipped a wrong NAWAL_IMAGE for a week. Only the
#   *_IMAGE lines are compared — they are not secrets. Auto-skips when the
#   host is unreachable (CI) or --host was not given.
# ═══════════════════════════════════════════════════════════════════════════
check_host_pins() { # $1 = infra repo root
  local repo="$1" host_pins name target
  [ -f "$repo/.env.example" ] || { skip "host pins: no .env.example in $repo"; return; }
  if [ "$HOST_CHECK" -eq 0 ]; then
    skip "host pins: not requested (use --host=<ip> when the host is reachable)"
    return
  fi
  target="${HOST_TARGET}"
  if [ -z "$target" ]; then
    target="$(resolve_host_ip 2>/dev/null)" || {
      skip "host pins: no host target — pass --host=<ip> or set HOST_TARGET"; return; }
  fi
  host_pins="$(ssh -o ConnectTimeout=5 -o BatchMode=yes "wicked@${target}" \
    'grep -E "^[A-Z_]*_IMAGE=" /opt/belizechain/.env' 2>/dev/null)" || {
    skip "host pins: ${target} unreachable"; return; }
  local mismatches=0
  while IFS= read -r name; do
    local repo_val host_val
    repo_val="$(grep -E "^${name}=" "$repo/.env.example" | head -1)"
    host_val="$(printf '%s\n' "$host_pins" | grep -E "^${name}=" | head -1)"
    [ -z "$host_val" ] && { emitted "$repo" "host pins: $name missing on host"; mismatches=$((mismatches + 1)); continue; }
    if [ "$repo_val" != "$host_val" ]; then
      mismatches=$((mismatches + 1))
      emitted "$repo" "host pins: $name differs — repo: ${repo_val#*=} | host: ${host_val#*=}"
    fi
  done < <(grep -oE '^[A-Z_]*_IMAGE=' "$repo/.env.example" | tr -d '=')
  [ "$mismatches" -eq 0 ] && pass "host pins: all *_IMAGE pins match the live host .env"
}

# ═══════════════════════════════════════════════════════════════════════════
# CHECK 3 — extrinsic calls from sibling repos vs the actual runtime
#   (workspace mode only). Module-aware: the call_module must exist in
#   construct_runtime!, and the function must be defined in that pallet — for
#   BelizeChain pallets from `pallets/*`, for upstream pallets from their
#   cargo-registry source.
#   Caught: kinich's Consensus.submit_proof_of_* calls (nowhere defined).
#   Caught: pakit's Contracts.store_contract_data / cleanup_contract_data — a
#   module that exists (pallet-contracts) but extrinsics that never did. That
#   was skipped for months because "framework pallet" was treated as out of
#   scope, which made the check pass over a call that could only fail at
#   dispatch.
# ═══════════════════════════════════════════════════════════════════════════
upstream_pallet_dir() { # $1 = crate name (underscores) → registry source dir, or nothing
  local crate="${1//_/-}" reg hit
  for reg in "${CARGO_HOME:-$HOME/.cargo}/registry/src"/*; do
    [ -d "$reg" ] || continue
    # The `-[0-9]*` glob keeps pallet-contracts from matching
    # pallet-contracts-mock-network-7.0.0. sort -V picks the newest vendored copy.
    hit="$(printf '%s\n' "$reg/$crate"-[0-9]* | sort -V | tail -1)"
    [ -d "$hit" ] && {
      printf '%s\n' "$hit"
      return 0
    }
  done
  return 0
}

check_extrinsic_names() {
  local runtime="$WS/belizechain/runtime/src/lib.rs"
  [ -n "$WS" ] && [ -d "$WS/belizechain/pallets" ] && [ -f "$runtime" ] || {
    skip "extrinsic names: needs workspace mode with belizechain/runtime"; return; }

  # module name -> crate name, straight from construct_runtime!
  local modmap map_dir
  modmap="$(mktemp)"; map_dir="$(mktemp)"
  grep -oE '[A-Za-z][A-Za-z0-9]*: [a-z_0-9]+(::<[^>]*>|::[a-z_]+)? = [0-9]+' "$runtime" \
    | sed -E 's/: ([a-z_0-9]+)(::.*)? =.*/ \1/' > "$modmap"

  # crate name -> pallet dir (only BelizeChain's own pallets).
  # Cargo.toml names use dashes (pallet-belize-staking) while construct_runtime
  # and Rust module paths use underscores — normalize before matching.
  local d cname
  for d in "$WS/belizechain/pallets"/*/; do
    cname="$(grep -m1 -E '^name' "$d/Cargo.toml" 2>/dev/null | sed -E 's/.*"([^"]+)".*/\1/' | tr '-' '_')"
    [ -n "$cname" ] && printf '%s %s\n' "$cname" "${d%/}" >> "$map_dir"
  done

  # collect call sites: pair each call_module= with the next call_function=
  local sites bad=0 upstream=0 unresolved=0
  sites="$(mktemp)"

  # An array, not an unquoted $(find). awk needs the file list word-split, but an
  # unquoted expansion also splits on whitespace INSIDE a path, so a checkout under a
  # directory containing a space would silently drop files from the scan. Array elements
  # split only where find ends them. (shellcheck SC2046.)
  local -a py_files=()
  mapfile -t py_files < <(find "$WS/kinich-quantum" "$WS/nawal-ai" "$WS/pakit-storage" \
      -name '*.py' -not -path '*/.venv/*' -not -path '*/venv/*' \
      -not -path '*/site-packages/*' -not -path '*/tests/*' -not -name 'test_*' 2>/dev/null)

  # No sources means nothing to check. Guarded because awk with no file arguments reads
  # STDIN instead, and would block waiting for input that never arrives.
  if [ "${#py_files[@]}" -eq 0 ]; then
    rm -f "$modmap" "$map_dir" "$sites"
    skip "extrinsic names: no python sources found under the sibling repos"
    return
  fi

  # `m` must be reset per file AND per compose_call. Without the per-file reset a
  # module name leaks across files, so one file's call gets reported as another
  # file's pallet — and without the per-call reset a non-literal module
  # (`call_module=content_record.CONTENT_PALLET`) inherits the previous call's
  # module. Both produced false findings that named a pallet the file never
  # mentions.
  #
  # A non-literal module is resolved against module-level string constants
  # (`CONTENT_PALLET = "StorageProof"`), including ones imported from another
  # file, so `call_module=content_record.CONTENT_PALLET` is still checked
  # against the right pallet instead of being guessed or dropped.
  local consts="$map_dir.consts"
  awk '
    match($0, /^[A-Za-z_][A-Za-z0-9_]*[[:space:]]*=[[:space:]]*"[A-Za-z0-9_]+"[[:space:]]*$/) {
      eq = index($0, "=")
      name = substr($0, 1, eq - 1)
      gsub(/[[:space:]]/, "", name)
      value = substr($0, eq + 1)
      gsub(/[[:space:]"]/, "", value)
      print name " " value
    }
  ' "${py_files[@]}" | sort -u > "$consts"

  awk -v constfile="$consts" '
    BEGIN {
      while ((getline line < constfile) > 0) {
        split(line, parts, " ")
        consts[parts[1]] = parts[2]
      }
      close(constfile)
    }
    FNR == 1 { m = "" }
    /compose_call[[:space:]]*\(/ { m = "" }
    /call_module="[A-Za-z0-9_]+"/ {
      match($0, /call_module="[A-Za-z0-9_]+"/)
      m = substr($0, RSTART + 13, RLENGTH - 14)
    }
    /call_module=/ && $0 !~ /call_module="[A-Za-z0-9_]+"/ {
      m = ""
      if (match($0, /call_module=[A-Za-z_][A-Za-z0-9_.]*/)) {
        ref = substr($0, RSTART + 12, RLENGTH - 12)
        n = split(ref, seg, ".")
        if (seg[n] in consts) m = consts[seg[n]]
      }
    }
    /call_function="[a-z0-9_]+"/ {
      match($0, /call_function="[a-z0-9_]+"/)
      f = substr($0, RSTART + 15, RLENGTH - 16)
      if (m != "") { print FILENAME ":" FNR " " m " " f; m = "" }
      else { print FILENAME ":" FNR " ?? " f }
    }
  ' "${py_files[@]}" | sort -u > "$sites"
  rm -f "$consts"

  local mod fname line crate_name dir fnlist owner_repo nonliteral=0
  while read -r line mod fname; do
    # `??` marks a call whose module is a constant or variable rather than a
    # literal. Resolving it needs evaluation the checker does not do, so it is
    # reported as unverified instead of being attributed to a guessed pallet.
    if [ "$mod" = "??" ]; then
      nonliteral=$((nonliteral + 1))
      continue
    fi
    # $line is "<path>:<lineno>" — resolve the owning repo so per-repo
    # .doc-claims-ignore files are consulted for the right repo.
    owner_repo="$WS/$(printf '%s' "$line" | sed -E "s|^$WS/([^/]+)/.*|\1|")"
    crate_name="$(awk -v m="$mod" '$1==m{print $2}' "$modmap")"
    if [ -z "$crate_name" ]; then
      bad=$((bad + 1))
      emitted "$owner_repo" "extrinsic names: module '$mod' (for '$fname' at $line) is not in the runtime"
      continue
    fi
    dir="$(awk -v c="$crate_name" '$1==c{print $2}' "$map_dir")"
    if [ -z "$dir" ]; then
      # Not one of ours. Resolve the upstream pallet from the cargo registry and
      # check the call name there — a module that exists is not evidence that the
      # function does.
      dir="$(upstream_pallet_dir "$crate_name")"
      if [ -z "$dir" ]; then
        unresolved=$((unresolved + 1))
        continue
      fi
      upstream=$((upstream + 1))
    fi
    fnlist="$(grep -rhoE 'pub fn [a-z0-9_]+' --include='*.rs' "$dir" 2>/dev/null | awk '{print $3}' | sort -u)"
    if ! printf '%s\n' "$fnlist" | grep -qx "$fname"; then
      bad=$((bad + 1))
      emitted "$owner_repo" "extrinsic names: $mod.$fname (at $line) — '$fname' is not defined in the $mod pallet"
    fi
  done < "$sites"
  rm -f "$modmap" "$map_dir" "$sites"
  if [ "$unresolved" -gt 0 ]; then
    skip "extrinsic names: $unresolved upstream pallet crate(s) not vendored locally — their call names were not verified"
  fi
  if [ "$nonliteral" -gt 0 ]; then
    skip "extrinsic names: $nonliteral call(s) pass a non-literal call_module — their pallet was not resolved"
  fi
  if [ "$bad" -eq 0 ]; then
    pass "extrinsic names: every call exists in the runtime ($upstream upstream pallet(s) verified)"
  fi
}

# ═══════════════════════════════════════════════════════════════════════════
# CHECK 4 — Node version alignment: .nvmrc vs Dockerfiles vs workflows
#   Any repo with an .nvmrc gets checked. Docs are excluded on purpose
#   (historical "Node 20" mentions are legitimate).
# ═══════════════════════════════════════════════════════════════════════════
check_node_alignment() { # $1 = repo root, $2 = repo label
  local repo="$1" label="$2" want bad=0
  [ -f "$repo/.nvmrc" ] || { skip "$label: no .nvmrc"; return; }
  want="$(tr -d 'v \n' < "$repo/.nvmrc" | cut -d. -f1)"
  while IFS=: read -r f ln _; do
    local ver
    ver="$(sed -n "${ln}p" "$f" | grep -oE 'node:?[0-9]+|node-version: .[0-9]+' | grep -oE '[0-9]+' | head -1)"
    [ -z "$ver" ] && continue
    [ "$ver" = "$want" ] && continue
    bad=$((bad + 1)); emitted "$repo" "$label: Node $ver at $f:$ln but .nvmrc=$want"
  done < <(grep -rnE 'FROM [^ ]*node:[0-9]+|node-version: .[0-9]+' \
             --include='Dockerfile*' --include='*.yml' "$repo" 2>/dev/null \
           | grep -vE '/node_modules/|/\.next/|/\.doc-claims-src/')
  [ "$bad" -eq 0 ] && pass "$label: Node $want aligned across Dockerfiles/workflows"
}

# ═══════════════════════════════════════════════════════════════════════════
# CHECK 5 — every ${VAR} compose needs must be documented in .env.example
#   Only vars WITHOUT a :-default are checked: those are the ones a fresh
#   host deploy fails or silently mis-configures without.
# ═══════════════════════════════════════════════════════════════════════════
check_compose_env() { # $1 = repo root, $2 = repo label
  local repo="$1" label="$2" compose var file_bad
  for compose in "$repo/docker-compose.ceiba.yml" "$repo/docker-compose.yml"; do
    [ -f "$compose" ] || continue
    [ -f "$repo/.env.example" ] || { skip "$label: $(basename "$compose") has no .env.example"; continue; }
    file_bad=0
    while IFS= read -r var; do
      var="${var#\$\{}"; var="${var%%\}*}"
      case "$var" in *:-*|*:\?*|*:\+*) continue ;; esac     # has default → optional
      if ! grep -qE "^${var}=" "$repo/.env.example"; then
        file_bad=$((file_bad + 1))
        emitted "$repo" "$label: \${$var} in $(basename "$compose") is undocumented in .env.example"
      fi
    done < <(grep -oE '\$\{[A-Z0-9_]+(:-|:\?|:\+)?[^}]*\}' "$compose" | sort -u)
    [ "$file_bad" -eq 0 ] && pass "$label: $(basename "$compose") required env vars all documented"
  done
}

# ═══════════════════════════════════════════════════════════════════════════
# CHECK 6 — a `${VAR:?}` in compose must be supplied by the CI job that runs
#   `docker compose config`.
#   `config` interpolates EVERY file it is given and aborts on the FIRST
#   missing required variable, so adding one `${VAR:?}` to a compose file turns
#   the whole job red and NO file gets validated. It also hides any error in
#   the files it would have checked next.
#   This fired on 2026-10-12: 564f316 made AUTH_SESSION_SECRET required for the
#   UI services, the CI env block was not updated, and "Docker Compose
#   Validation" went red for a day — invisible because Actions was
#   billing-blocked at the time. A repo-local `.env` MASKS the problem, so it
#   reproduces only the way CI runs it.
# ═══════════════════════════════════════════════════════════════════════════

# Print "<job>|<file,file>|<KEY,KEY>" for every job in a workflow that invokes
# `docker compose -f <file>`. Only job-level `env:` keys are collected.
ci_compose_jobs() { # $1 = workflow file
  awk '
    function flush() {
      if (job != "" && nfiles > 0) {
        f = ""; for (i = 0; i < nfiles; i++) f = f (i ? "," : "") files[i]
        k = ""; for (x in keys) k = k (k ? "," : "") x
        print job "|" f "|" k
      }
      delete files; delete keys; nfiles = 0; job = ""; inenv = 0
    }
    BEGIN { injobs = 0 }
    /^jobs:[[:space:]]*$/            { injobs = 1; next }
    !injobs                          { next }
    /^[^[:space:]#]/                 { flush(); injobs = 0; next }
    /^  [A-Za-z0-9_-]+:[[:space:]]*$/ { flush(); job = $1; sub(/:$/, "", job); next }
    /^    env:[[:space:]]*$/         { inenv = 1; next }
    /^    [a-z]/                     { inenv = 0; next }
    inenv && /^      [A-Z][A-Z0-9_]*:/ { k = $1; sub(/:$/, "", k); keys[k] = 1; next }
    {
      if (match($0, /-f [A-Za-z0-9._-]+\.ya?ml/)) {
        files[nfiles++] = substr($0, RSTART + 3, RLENGTH - 3)
      }
    }
    END { flush() }
  ' "$1"
}

check_ci_compose_env() { # $1 = repo root, $2 = repo label
  local repo="$1" label="$2"
  local wf found=0 bad=0 job files keys f var
  local -a _files
  for wf in "$repo"/.github/workflows/*.yml; do
    [ -f "$wf" ] || continue
    grep -q 'docker compose' "$wf" 2>/dev/null || continue
    found=1
    while IFS='|' read -r job files keys; do
      [ -n "$job" ] || continue
      IFS=',' read -r -a _files <<< "$files"
      for f in "${_files[@]}"; do
        [ -n "$f" ] && [ -f "$repo/$f" ] || continue
        while IFS= read -r var; do
          var="${var#\$\{}"; var="${var%%:\?*}"
          case ",$keys," in *",$var,"*) continue ;; esac
          bad=$((bad + 1))
          emitted "$repo" "$label: \${$var:?} in $f is missing from the env: block of job '$job' in $(basename "$wf") - docker compose config will abort"
        done < <(grep -oE '\$\{[A-Z0-9_]+:\?[^}]*\}' "$repo/$f" | sort -u)
      done
    done < <(ci_compose_jobs "$wf")
  done
  if [ "$found" -eq 0 ]; then
    skip "$label: no workflow runs docker compose config"
  elif [ "$bad" -eq 0 ]; then
    pass "$label: compose required (VAR:?) vars all supplied by the CI job"
  fi
}

# ═══════════════════════════════════════════════════════════════════════════
# HONEST_RE — wording that admits a host is not live yet. A doc that says so is
#   telling the truth about the future, which is not the drift this check hunts.
# HONEST_WINDOW — lines of context around a hostname mention searched for that
#   wording. Deliberately narrow: an unrelated "coming soon" elsewhere in the
#   file must not excuse a bare link (file-wide matching is exactly how the old
#   `planned` allowlist masked real residue).
# ═══════════════════════════════════════════════════════════════════════════
readonly HONEST_RE='planned|not published|not resolve|does not exist|not live|NXDOMAIN|reserved|future|coming soon|never created|never existed'
readonly HONEST_WINDOW=10

host_is_flagged_honest() { # $1 = repo root, $2 = hostname
  local repo="$1" host="$2" file lineno first last excerpt

  # Collect the context windows first, then match. Piping the sed loop straight
  # into `grep -q` looks tighter but `grep -q` exits on its first hit, which
  # closes the pipe while sed still has lines to write — sed then prints
  # "couldn't flush stdout: Broken pipe" to stderr once per remaining file. That
  # noise is not a failure, but it buries the stderr of any check that really
  # did break.
  excerpt="$(
    md_files "$repo" | xargs -r grep -nE "$host" 2>/dev/null \
      | while IFS=: read -r file lineno _; do
          first=$(( lineno > HONEST_WINDOW ? lineno - HONEST_WINDOW : 1 ))
          last=$(( lineno + HONEST_WINDOW ))
          sed -n "${first},${last}p" "$file"
        done
  )"
  grep -qiE "$HONEST_RE" <<<"$excerpt"
}

# ═══════════════════════════════════════════════════════════════════════════
# CHECK — doc hostnames: every *.belizechain.org hostname a doc presents must
#   be live or explicitly marked as not yet published.
#
# WHY
#   The stack routes by PATH, not hostname (nginx `server_name _`). Only six
#   names exist: the apex, www, testnet, wallet, portal, explorer. Docs had
#   drifted into linking ~45 others (docs., forum., rpc., bns., faucet., scan.,
#   node., fl., gateway., ws., discord., ...) as if they worked, plus a few
#   belizechain.bz / .io hosts on domains the project does not own.
#
# WHAT PASSES
#   - a hostname that resolves today (verified 2026-10-08), or
#   - text near the link that says the host is planned / not published / coming
#     soon / reserved — an honest statement about the future is not a false claim.
#
#   Names the DNS plan reserves (infra/docs/DNS_AND_SUBDOMAIN_PLAN.md §3) are
#   NOT auto-approved: a bare link to one is still drift. An earlier version of
#   this check allowed them wholesale and masked real residue.
#
# WHAT FAILS
#   Anything else: invented names, typos, the SWEEP list (which is explicitly
#   "never create; fix the docs"), and any belizechain.bz / .io host.
#
#   A repo can still exempt a specific line via <repo>/.doc-claims-ignore.
# ═══════════════════════════════════════════════════════════════════════════
check_doc_hostnames() { # $1 = repo root, $2 = repo label
  local repo="$1" label="$2"

  # Resolve today (verified 2026-10-08). `api` is a CNAME to the apex, so it
  # serves the portal — it resolves, but is not an API endpoint; `send` is
  # email-only (MX). Both are listed so this check does not fire on them.
  local live=" belizechain.org www testnet wallet portal explorer api send "

  # Names the DNS plan reserves (P1/FUTURE, infra/docs/DNS_AND_SUBDOMAIN_PLAN.md §3)
  # are deliberately NOT auto-approved: a bare link to one is still drift and has
  # bitten us before. They pass only when the text near the link says the host is
  # planned or not-published — i.e. host_is_flagged_honest() below.

  local hosts bad=0 line host
  hosts="$(mktemp)"
  md_files "$repo" | xargs -r grep -hoE '[a-z0-9-]+\.belizechain\.(org|bz|io)' 2>/dev/null \
    | sort -u > "$hosts"

  [ -s "$hosts" ] || { rm -f "$hosts"; skip "$label: doc hostnames: no belizechain.org hosts found"; return; }

  while read -r host; do
    case "$host" in
      *.belizechain.bz|*.belizechain.io)
        bad=$((bad + 1))
        emitted "$repo" "$label: doc hostname '$host' — that domain is not the project's (use belizechain.org)"
        continue ;;
    esac
    local short="${host%.belizechain.org}"
    case "$live" in
      *" $short "*) continue ;;
    esac
    # Not live — but text near the link that says the host is planned or
    # not-published is honest.
    if host_is_flagged_honest "$repo" "$host"; then
      continue
    fi
    bad=$((bad + 1))
    emitted "$repo" "$label: doc hostname '$host' — not live and not marked as planned (see infra/docs/DNS_AND_SUBDOMAIN_PLAN.md §3)"
  done < "$hosts"
  rm -f "$hosts"

  if [ "$bad" -eq 0 ]; then
    pass "$label: every documented belizechain.org host is live or marked not-yet-published"
  fi
}

# ═══════════════════════════════════════════════════════════════════════════
# RUN
# ═══════════════════════════════════════════════════════════════════════════
label_for() { basename "$1"; }

# The repos the workspace check covers — ONE list.
#
# There used to be three hardcoded copies with different contents, and they had
# already drifted: `belizechain.org` was checked for hostnames but silently
# skipped by the link check (10 markdown files never validated) and by the Node
# alignment check (it has an `.nvmrc` and pins node:24 everywhere). A repo that
# is missing from a list is not reported as skipped — it simply never runs, so
# the omission was invisible.
readonly WS_REPOS="belizechain ui infra kinich-quantum nawal-ai pakit-storage gem belizechain.org"

# ═══════════════════════════════════════════════════════════════════════════
# CHECK 8 — agent-surface integrity (all repos)
#   The agent surface is `.github/*.md`, `.github/instructions/*.md` and
#   `.github/agents/*.md`. It tells every agent what this codebase is; when it
#   disagrees with the code the agent is confidently wrong and nothing catches
#   it. Two failures made that invisible for months, and neither is detectable
#   by grepping for a claim:
#     (a) skip-worktree / assume-unchanged — `git status` reports clean and
#         `git ls-files` lists the path, so every "is it committed?" check
#         passes while clones serve month-old content. Measured in `gem` on
#         2026-12-12: its committed agent file was the AKS-era one from March.
#     (b) a committed file carrying uncommitted local edits — correct on this
#         disk, wrong for everyone else.
# ═══════════════════════════════════════════════════════════════════════════

agent_md() { # $1 = repo root
  # `.github/skills/` is excluded for the same reason `md_files` excludes it:
  # those are third-party instruction bundles, not claims about this repo.
  find "$1/.github" -name '*.md' -not -path '*/skills/*' 2>/dev/null
}

check_agent_mask() { # $1 = repo root, $2 = repo label
  local root="$1" label="$2" masked f drift=0
  if ! git -C "$root" rev-parse --git-dir >/dev/null 2>&1; then
    skip "$label: not a git checkout"
    return
  fi

  # `ls-files -v` prints a one-letter tag, then a space, then the path.
  # Lowercase `h` is assume-unchanged; uppercase `S` is skip-worktree.
  masked=$(git -C "$root" ls-files -v .github 2>/dev/null |
    awk '$1 == "S" || $1 == "h" { print $2 }' | grep '\.md$')
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    emitted "$root" "$label: git ignores local edits to $f (skip-worktree/assume-unchanged) — commits to it cannot be seen from this checkout"
    drift=1
  done <<< "$masked"

  while IFS= read -r f; do
    [ -n "$f" ] || continue
    git -C "$root" cat-file -e "HEAD:$f" 2>/dev/null || continue
    if ! git -C "$root" show "HEAD:$f" 2>/dev/null | cmp -s - "$root/$f"; then
      emitted "$root" "$label: agent file differs from HEAD: $f"
      drift=1
    fi
  done <<< "$(git -C "$root" ls-files .github 2>/dev/null | grep '\.md$')"

  [ "$drift" -eq 0 ] && pass "$label: agent surface is committed and unmasked"
}

# ═══════════════════════════════════════════════════════════════════════════
# CHECK 9 — agent docs agree with the manifests that own the facts
#   Every stale claim found on 2026-12-12 was a doc restating a value a manifest
#   already defines. Comparing the two is mechanical, so it belongs here rather
#   than in a periodic audit. Only values with exactly one machine-readable
#   source are checked; anything a human must judge is left alone.
# ═══════════════════════════════════════════════════════════════════════════

word_number() { # $1 = number word ("twelve", "twenty-three") → stdout digits
  # Unknown words print nothing, so an unrecognised phrase is skipped instead of
  # reported as a failure this function cannot justify.
  local tens=0 units=0 rest="$1"
  case "$1" in
    twenty*) tens=20; rest="${1#twenty}"; rest="${rest#-}" ;;
    thirty*) tens=30; rest="${1#thirty}"; rest="${rest#-}" ;;
  esac
  case "$rest" in
    ''|zero) units=0 ;;
    one) units=1 ;; two) units=2 ;; three) units=3 ;; four) units=4 ;;
    five) units=5 ;; six) units=6 ;; seven) units=7 ;; eight) units=8 ;;
    nine) units=9 ;; ten) units=10 ;; eleven) units=11 ;; twelve) units=12 ;;
    thirteen) units=13 ;; fourteen) units=14 ;; fifteen) units=15 ;;
    sixteen) units=16 ;; seventeen) units=17 ;; eighteen) units=18 ;;
    nineteen) units=19 ;;
    *) return 0 ;;
  esac
  [ $((tens + units)) -gt 0 ] && printf '%s' "$((tens + units))"
  return 0
}

compose_services() { # $1 = compose file → stdout service count
  # Header-aware: counts only 2-space-indented keys inside the top-level
  # `services:` block, so `volumes:` / `networks:` keys are never counted. A
  # flat grep for `^  [a-z-]+:` would return 14 for the Ceiba file.
  awk '
    /^services:[[:space:]]*$/ { in_svc = 1; next }
    /^[a-zA-Z]/               { in_svc = 0 }
    in_svc && /^  [a-zA-Z0-9_.-]+:[[:space:]]*$/ { n++ }
    END { print n + 0 }
  ' "$1" 2>/dev/null
}

check_manifest_claims() { # $1 = workspace root
  local base="$1" root doc line ln claim want have
  local real_rev real_next svc_ceiba svc_local bad

  section "Agent docs ↔ manifests"
  if [ ! -d "$base/belizechain" ] || [ ! -d "$base/ui" ] || [ ! -d "$base/infra" ]; then
    skip "manifest claims: needs the full workspace (belizechain + ui + infra)"
    return
  fi

  # ── Polkadot SDK revision ───────────────────────────────────────────────
  # One rev governs the whole Rust workspace and dozens of manifests restate it.
  # A doc quoting any other 40-hex string is describing a tree that never existed.
  real_rev=$(grep -hoE 'rev = "[0-9a-f]{40}"' "$base/belizechain/Cargo.toml" 2>/dev/null |
    head -1 | grep -oE '[0-9a-f]{40}')
  if [ -z "$real_rev" ]; then
    skip "sdk rev: no rev pin found in belizechain/Cargo.toml"
  else
    bad=0
    for root in $WS_REPOS; do
      [ -d "$base/$root" ] || continue
      while IFS= read -r doc; do
        while IFS= read -r claim; do
          [ -n "$claim" ] || continue
          [ "$claim" = "$real_rev" ] && continue
          emitted "$base/$root" "$root: ${doc#"$base/$root/"}: quotes SDK rev ${claim:0:12}… but Cargo.toml pins ${real_rev:0:12}…"
          bad=1
        done <<< "$(grep -hoE '\b[0-9a-f]{40}\b' "$doc" 2>/dev/null | sort -u)"
      done <<< "$(agent_md "$base/$root")"
    done
    [ "$bad" -eq 0 ] && pass "sdk rev: every quoted revision matches ${real_rev:0:12}…"
  fi

  # ── Next.js major ───────────────────────────────────────────────────────
  # ui's package.json owns it; the ui and belizechain.org docs restate it.
  # Major only — a patch bump is not a stale claim.
  local pkg="$base/ui/maya-wallet/package.json"
  [ -f "$pkg" ] || pkg=$(find "$base/ui" -name package.json -not -path '*/node_modules/*' 2>/dev/null | head -1)
  real_next=$(grep -oE '"next": *"\^?[0-9]+' "$pkg" 2>/dev/null | grep -oE '[0-9]+$')
  if [ -z "$real_next" ]; then
    skip "next.js major: no ui next dependency found"
  else
    bad=0
    for root in ui belizechain.org; do
      [ -d "$base/$root" ] || continue
      while IFS= read -r doc; do
        while IFS= read -r line; do
          ln="${line%%:*}"; claim="${line#*:}"
          claim=$(printf '%s' "$claim" | grep -oE 'Next\.?js[*` ]*\^?[0-9]+' | grep -oE '[0-9]+$')
          [ -n "$claim" ] || continue
          [ "$claim" = "$real_next" ] && continue
          emitted "$base/$root" "$root: ${doc#"$base/$root/"}:$ln claims Next.js $claim but package.json pins $real_next"
          bad=1
        done <<< "$(grep -nE 'Next\.?js[*` ]*\^?[0-9]' "$doc" 2>/dev/null)"
      done <<< "$(agent_md "$base/$root")"
    done
    [ "$bad" -eq 0 ] && pass "next.js major: docs match package.json ($real_next)"
  fi

  # ── compose service counts ──────────────────────────────────────────────
  svc_ceiba=$(compose_services "$base/infra/docker-compose.ceiba.yml")
  svc_local=$(compose_services "$base/infra/docker-compose.yml")
  if [ -z "$svc_ceiba" ] || [ "$svc_ceiba" -eq 0 ]; then
    skip "compose services: docker-compose.ceiba.yml unreadable"
  else
    bad=0
    while IFS= read -r doc; do
      while IFS= read -r line; do
        ln="${line%%:*}"; claim="${line#*:}"
        # The compose file named on the line decides which stack is meant. A
        # bare "N services" is read against Ceiba, which is what these docs
        # describe by default. Note `docker-compose.ceiba.yml` does NOT contain
        # the substring `docker-compose.yml`, so the order below is not load-
        # bearing — but it is stated so it stays that way.
        case "$claim" in
          *docker-compose.ceiba.yml*|*"ceiba compose"*) want="$svc_ceiba" ;;
          *docker-compose.yml*) want="$svc_local" ;;
          *) want="$svc_ceiba" ;;
        esac
        [ -n "$want" ] && [ "$want" -gt 0 ] || continue
        have=$(printf '%s' "$claim" | grep -oE '[0-9]+ services?' | head -1 | grep -oE '[0-9]+')
        if [ -z "$have" ]; then
          have=$(printf '%s' "$claim" | grep -oiE '(twenty|thirty|[a-z]+)-?[a-z]* services' | head -1 |
            sed 's/ services$//' | tr '[:upper:]' '[:lower:]')
          [ -n "$have" ] && have=$(word_number "$have")
        fi
        [ -n "$have" ] || continue
        [ "$have" = "$want" ] && continue
        emitted "$base/infra" "infra: ${doc#"$base/infra/"}:$ln claims $have services but that compose file defines $want"
        bad=1
      done <<< "$(grep -nE 'services' "$doc" 2>/dev/null)"
    done <<< "$(agent_md "$base/infra")"
    [ "$bad" -eq 0 ] && pass "compose services: every count matches ($svc_ceiba ceiba / $svc_local local)"
  fi

  # ── perishable file/line counts ─────────────────────────────────────────
  # A precise-looking count that drifts is worse than no count: it reads as
  # verified. A dated baseline is exempt — a number with a measurement date
  # beside it is honest, and that exemption is what keeps it honest.
  bad=0
  for root in $WS_REPOS; do
    [ -d "$base/$root" ] || continue
    while IFS= read -r doc; do
      while IFS= read -r line; do
        # A herestring over an empty grep result yields ONE empty line, not
        # zero — without this guard every file is reported as a finding.
        [ -n "$line" ] || continue
        case "$line" in *easured*) continue ;; esac
        emitted "$base/$root" "$root: ${doc#"$base/$root/"}:${line%%:*} states a perishable file/line count"
        bad=1
      done <<< "$(grep -nE '[0-9][0-9,]*\+? lines of (code|Rust)|[0-9]+ Python files|[0-9]+ files,' "$doc" 2>/dev/null)"
    done <<< "$(agent_md "$base/$root")"
  done
  [ "$bad" -eq 0 ] && pass "perishable counts: none restated in agent docs"
}

section "Markdown links (all reachable repos)"
if [ -n "$WS" ]; then
  for r in $WS_REPOS; do
    [ -d "$WS/$r" ] && check_dead_links "$WS/$r" "$r"
  done
else
  check_dead_links "$ROOT" "$(label_for "$ROOT")"
fi

section "Cross-repo references"
check_extrinsic_names

section "Documented hostnames"
if [ -n "$WS" ]; then
  for r in $WS_REPOS; do
    [ -d "$WS/$r" ] && check_doc_hostnames "$WS/$r" "$r"
  done
else
  check_doc_hostnames "$ROOT" "$(label_for "$ROOT")"
fi

section "Version alignment"
if [ -n "$WS" ]; then
  for r in $WS_REPOS; do
    [ -d "$WS/$r" ] && check_node_alignment "$WS/$r" "$r"
  done
else
  check_node_alignment "$ROOT" "$(label_for "$ROOT")"
fi

section "Compose ↔ .env.example coverage"
if [ -n "$WS" ] && [ -d "$WS/infra" ]; then
  check_compose_env "$WS/infra" "infra"
else
  check_compose_env "$ROOT" "$(label_for "$ROOT")"
fi

section "Compose required vars ↔ CI workflow env"
if [ -n "$WS" ] && [ -d "$WS/infra" ]; then
  check_ci_compose_env "$WS/infra" "infra"
else
  check_ci_compose_env "$ROOT" "$(label_for "$ROOT")"
fi

section "Agent surface integrity"
if [ -n "$WS" ]; then
  for r in $WS_REPOS; do
    [ -d "$WS/$r" ] && check_agent_mask "$WS/$r" "$r"
  done
else
  check_agent_mask "$ROOT" "$(label_for "$ROOT")"
fi

if [ -n "$WS" ]; then
  check_manifest_claims "$WS"
else
  section "Agent docs ↔ manifests"
  skip "manifest claims: single-repo run — needs belizechain + ui + infra together"
fi

section "Image pins vs live Ceiba (optional)"
if [ -n "$WS" ] && [ -d "$WS/infra" ]; then
  check_host_pins "$WS/infra"
elif [ "$(label_for "$ROOT")" = "infra" ]; then
  check_host_pins "$ROOT"
else
  skip "host pins: not the infra repo"
fi

# ── summary ────────────────────────────────────────────────────────────────
printf '\n'
if [ "$FAILS" -eq 0 ]; then
  printf '%s✅ doc-claims check PASSED%s (%d skipped)\n' "$C_GRN" "$C_RST" "$SKIPS"
  exit 0
else
  printf '%s❌ doc-claims check FAILED: %d finding(s)%s (%d skipped)\n' "$C_RED" "$FAILS" "$C_RST" "$SKIPS"
  exit 1
fi
