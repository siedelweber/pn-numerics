#!/usr/bin/env bash
# Run the repository's direct, service-free checks with the selected compiler.
# Exit status: 0 green; 1 a tree check failed; 2 the entry refused before any step; 3 the tree is green and the environment failed.
set -u
TIMEFORMAT='%U %S'
cd "$(dirname "$0")/.." || exit 2

if [[ ${1:-} == --identity ]]; then
    rustc -vV
    a=$?
    cargo -V
    b=$?
    cargo clippy -V
    c=$?
    rustfmt -V
    d=$?
    exit $((a | b | c | d))
fi

if [[ ${1:-} == --compiler-age ]]; then
    commit_date=$(rustc -vV | sed -n 's/^commit-date: //p')
    if [[ ! $commit_date =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]; then
        printf 'COMPILER-AGE refusal=missing-commit-date\n' >&2
        exit 2
    fi
    today=$(date -u +%F)
    today_day=$(date -u -d "$today" +%s) || { printf 'COMPILER-AGE refusal=utc-date-conversion\n' >&2; exit 2; }
    commit_day=$(date -u -d "$commit_date" +%s) || { printf 'COMPILER-AGE refusal=commit-date-conversion\n' >&2; exit 2; }
    age_days=$(((today_day - commit_day) / 86400))
    printf 'COMPILER-DATE=%s UTC-DATE=%s AGE-DAYS=%s\n' "$commit_date" "$today" "$age_days"
    if ((age_days < 0 || age_days > 2)); then exit 1; fi
    exit 0
fi

if [[ -z ${LINTER_BIN:-} ]]; then
    printf 'ENTRY-REFUSAL missing LINTER_BIN\n' >&2
    exit 2
fi
if [[ ! -x $LINTER_BIN ]]; then
    printf 'ENTRY-REFUSAL LINTER_BIN is not executable: %s\n' "$LINTER_BIN" >&2
    exit 2
fi
export RUSTC
RUSTC=$(command -v rustc)
export RUSTDOC
RUSTDOC=$(command -v rustdoc)
export CARGO_NET_OFFLINE=true

cg_path=$(awk -F: '$1 == "0" { print $3; found = 1 } END { if (!found) print "unavailable" }' /proc/self/cgroup 2>/dev/null)
cg_root="/sys/fs/cgroup${cg_path}"
cg_scope=${PN_CHECK_CGROUP_SCOPE:-}
case $cg_scope in
    own | shared) ;;
    *) printf 'ENTRY-REFUSAL PN_CHECK_CGROUP_SCOPE is not own or shared: %s\n' "$cg_scope" >&2; exit 2 ;;
esac
cpu_sample() {
    if [[ ! -r $cg_root/cpu.stat ]]; then printf 'unavailable\n'; return; fi
    awk -v key="$1" '$1 == key { print $2; found = 1 } END { if (!found) print "unavailable" }' "$cg_root/cpu.stat" 2>/dev/null
}
mem_sample() {
    if [[ -r $cg_root/$1 ]]; then cat "$cg_root/$1"; else printf 'unavailable\n'; fi
}
pressure_sample() {
    local kind=$1 phase=$2 field=$3
    if [[ ! -r $cg_root/$kind.pressure ]]; then printf 'unavailable\n'; return; fi
    awk -v phase="$phase" -v field="$field" '$1 == phase { for (i = 2; i <= NF; i++) { split($i, pair, "="); if (pair[1] == field) { print pair[2]; found = 1; exit } } } END { if (!found) print "unavailable" }' "$cg_root/$kind.pressure"
}
delta() {
    if [[ $1 =~ ^[0-9]+$ && $2 =~ ^[0-9]+$ ]]; then printf '%s' "$(( $2 - $1 ))"; else printf 'unavailable'; fi
}
declare -A run_before run_after before after
sample_resources() {
    local -n sample=$1
    local key kind phase field
    for key in usage_usec user_usec system_usec nr_periods nr_throttled throttled_usec; do
        sample["$key"]=$(cpu_sample "$key")
    done
    sample[memory_current]=$(mem_sample memory.current)
    sample[memory_peak]=$(mem_sample memory.peak)
    for kind in cpu memory io; do
        for phase in some full; do
            for field in avg10 avg60 avg300 total; do
                key="${kind}_${phase}_${field}"
                sample["$key"]=$(pressure_sample "$kind" "$phase" "$field")
            done
        done
    done
}
print_resources() {
    local -n first=$1 last=$2
    local key
    printf ' CGROUP_PATH=%s CGROUP_SCOPE=%s' "$cg_path" "$cg_scope"
    for key in usage_usec user_usec system_usec nr_periods nr_throttled throttled_usec memory_current; do
        printf ' %s_START=%s %s_END=%s %s_DELTA=%s' "$key" "${first[$key]}" "$key" "${last[$key]}" "$key" "$(delta "${first[$key]}" "${last[$key]}")"
    done
    for key in cpu_some cpu_full memory_some memory_full io_some io_full; do
        printf ' %s_AVG10_START=%s %s_AVG10_END=%s %s_AVG60_START=%s %s_AVG60_END=%s %s_AVG300_START=%s %s_AVG300_END=%s %s_TOTAL_START=%s %s_TOTAL_END=%s %s_TOTAL_DELTA=%s' \
            "$key" "${first[${key}_avg10]}" "$key" "${last[${key}_avg10]}" \
            "$key" "${first[${key}_avg60]}" "$key" "${last[${key}_avg60]}" \
            "$key" "${first[${key}_avg300]}" "$key" "${last[${key}_avg300]}" \
            "$key" "${first[${key}_total]}" "$key" "${last[${key}_total]}" \
            "$key" "$(delta "${first[${key}_total]}" "${last[${key}_total]}")"
    done
    printf ' MEM_PEAK_LIFETIME_START_B=%s MEM_PEAK_LIFETIME_END_B=%s MEM_PEAK_LIFETIME_RISE_B=%s' "${first[memory_peak]}" "${last[memory_peak]}" "$(delta "${first[memory_peak]}" "${last[memory_peak]}")"
}
load_sample() {
    cut -d' ' -f1 /proc/loadavg
}
seconds() {
    printf '%d.%03d' "$(( $1 / 1000000000 ))" "$(( ($1 % 1000000000) / 1000000 ))"
}
add_decimal() {
    awk -v a="$1" -v b="$2" 'BEGIN { printf "%.3f", a + b }'
}
record_cpu_field() {
    local value=$1 field_var=$2 total_var=$3
    if [[ $value =~ ^[0-9]+([.][0-9]+)?$ ]]; then
        printf -v "$total_var" '%s' "$(add_decimal "${!total_var}" "$value")"
    else
        printf -v "$field_var" '%s' unavailable
        own_time_missing_fields=$((own_time_missing_fields + 1))
    fi
}

run_start=$(date -u +%s%N)
run_load_start=$(load_sample)
sample_resources run_before
printf 'CLOCK_ORIGIN=1970-01-01T00:00:00Z CLOCK_UNIT=nanoseconds\n'
printf 'SOURCE_REVISION=0060e1ef015e4d32885749eb88468dbe044bee98 PREPARATION_SOURCE_REVISION=62a359477b7022d5a01692ed3781ee6b229091c6 LEGACY_SOURCE_REVISION=1f79788f82acef7754cd392f3a639f4555567ea5 VERSIONED_SOURCE_REVISION=e0e2bf3b2863b00433072efc50bd63816a68048f MAPPINGS_SOURCE_REVISION=69badaa8881ecde17785311f64be5332af2611aa LOCAL_COMMIT=%s LOCAL_TREE=%s LOCK_BLOB=%s\n' \
    "$(git rev-parse HEAD)" "$(git rev-parse HEAD^{tree})" "$(git hash-object Cargo.lock)"
total_own_user=0
total_own_sys=0
own_time_missing_fields=0
failed=0
environment_failed=0

step() {
    local name=$1
    shift
    local started ended load_start load_end own_user own_sys status time_file
    started=$(date -u +%s%N)
    load_start=$(load_sample)
    sample_resources before
    printf 'STEP-COMMAND=%s ARGV=%s\n' "$name" "${*@Q}"
    time_file=$(mktemp "${TMPDIR:-/tmp}/pn-check-time.XXXXXX") || {
        failed=1
        own_time_missing_fields=$((own_time_missing_fields + 2))
        ended=$(date -u +%s%N)
        load_end=$(load_sample)
        sample_resources after
        printf 'STEP=%s STATUS=2 START_UNIX_NS=%s END_UNIX_NS=%s WALL=%s LOAD_START=%s LOAD_END=%s REASON=no-time-file' "$name" "$started" "$ended" "$(seconds "$((ended - started))")" "$load_start" "$load_end"
        print_resources before after
        printf ' OWN_USER_S=unavailable OWN_SYS_S=unavailable\n'
        return 2
    }
    { time "$@" 2>&3; } 3>&2 2>"$time_file"
    status=$?
    read -r own_user own_sys < "$time_file"
    rm -f "$time_file"
    ended=$(date -u +%s%N)
    load_end=$(load_sample)
    sample_resources after
    record_cpu_field "${own_user:-}" own_user total_own_user
    record_cpu_field "${own_sys:-}" own_sys total_own_sys
    if ((status != 0)); then
        case $name in
            compiler-identity|cargo-identity|clippy-identity|rustfmt-identity|compiler-age) environment_failed=1 ;;
            licence)
                if cargo deny --version >/dev/null 2>&1; then failed=1; else environment_failed=1; fi
                ;;
            *) failed=1 ;;
        esac
    fi
    printf '\nSTEP=%s STATUS=%s START_UNIX_NS=%s END_UNIX_NS=%s WALL=%s LOAD_START=%s LOAD_END=%s' "$name" "$status" "$started" "$ended" "$(seconds "$((ended - started))")" "$load_start" "$load_end"
    print_resources before after
    printf ' OWN_USER_S=%s OWN_SYS_S=%s\n' "${own_user:-unavailable}" "${own_sys:-unavailable}"
}

# Refuse a second nrz revision anywhere in the locked resolution; otherwise print Cargo's metadata unchanged.
guard_resolution() (
    set -o pipefail
    cargo metadata --format-version 1 --offline --locked | python3 -I -c '
import json, sys

raw = sys.stdin.buffer.read()
data = json.loads(raw)
repository = "git+https://github.com/naturrhythmuszentrum/naturrhythmuszentrum"

def origin(source):
    return source.partition("#")[0].partition("?")[0]


sources = {}
for package in data["packages"]:
    source = package["source"] or ""
    if package["name"].startswith("nrz-") or origin(source) == repository:
        sources[package["id"]] = source

revisions = {source.partition("#")[2] for source in sources.values()}
if len(revisions) != 1 or any(
    origin(source) != repository or not source.partition("#")[2]
    for source in sources.values()
):
    sys.exit("DEPENDENCY-REVISION refusal: " + repr(sources))
sys.stdout.buffer.write(raw)
'
)

guard_members() {
    local metadata
    metadata=$(cargo metadata --no-deps --format-version 1 --offline --locked) || return 1
    printf '%s' "$metadata" | python3 -I -c 'import json,sys; d=json.load(sys.stdin); members=[p for p in d["packages"] if p["id"] in d["workspace_members"]]; actual=[(p["name"],p["publish"],p["features"]) for p in members]; print("MEMBERS-DECLARED="+repr(actual)); sys.exit(0 if actual==[("pn-numerics",[],{})] else 1)'
}

selection=${1:-}
if [[ $selection != full && $selection != docs ]]; then
    printf 'ENTRY-REFUSAL selection must be full or docs\n' >&2
    exit 2
fi
if [[ $selection == docs ]]; then
    working_status=$(git status --porcelain) || { printf 'ENTRY-REFUSAL cannot read working-tree status\n' >&2; exit 2; }
    printf 'GIT-STATUS-PORCELAIN=%q\n' "$working_status"
    if [[ -n $working_status ]]; then
        printf 'ENTRY-REFUSAL docs requires a clean working tree\n' >&2
        exit 2
    fi
    base=${2:-}
    if [[ -z $base ]] || ! git cat-file -e "$base^{commit}" 2>/dev/null || ! git merge-base --is-ancestor "$base" HEAD; then
        printf 'ENTRY-REFUSAL docs requires an ancestor full-entry baseline commit\n' >&2
        exit 2
    fi
    changed=$(git diff --name-only "$base" HEAD)
    if [[ -z $changed ]]; then
        printf 'DOCS-BASE=%s CHANGED=none\n' "$base"
    fi
    while IFS= read -r path; do
        [[ -z $path ]] && continue
        case $path in
            *.md|.linter/owners.toml) ;;
            *) printf 'DOCS-ESCALATE=%s\n' "$path"; selection=full ;;
        esac
    done <<< "$changed"
    printf 'DOCS-BASE=%s EFFECTIVE-SELECTION=%s\n' "$base" "$selection"
fi

if [[ $selection == full ]]; then
    step compiler-identity rustc -vV
    step cargo-identity cargo -V
    step clippy-identity cargo clippy -V
    step rustfmt-identity rustfmt -V
    step compiler-age bash ci/check.sh --compiler-age
    step metadata-members guard_members
    step metadata-full guard_resolution
    step format cargo fmt --all -- --check
    step static cargo clippy --workspace --all-targets --no-deps --offline --locked --profile gate -- -D warnings
    step build-gate cargo build --workspace --all-targets --offline --locked --profile gate
    step check-release cargo check --workspace --all-targets --release --offline --locked
    step tests-gate cargo test --workspace --offline --locked --profile gate --no-fail-fast
    step tests-release cargo test -p pn-numerics --lib --release --offline --locked
    step check-no-default cargo check --workspace --all-targets --no-default-features --offline --locked --profile gate
    step tests-no-default cargo test --workspace --no-default-features --offline --locked --profile gate --no-fail-fast
    step doctests cargo test --workspace --doc --offline --locked --profile gate
    step documentation cargo doc -p pn-numerics --no-deps --offline --locked --profile gate
    step labels "$LINTER_BIN" check --root .
    step markdown "$LINTER_BIN" fmt --check .
    step licence cargo deny --config deny.toml --workspace --all-features --frozen check licenses sources
else
    if [[ $changed == *.linter/owners.toml* ]]; then
        step metadata-members guard_members
    fi
    step labels "$LINTER_BIN" check --root .
    step markdown "$LINTER_BIN" fmt --check .
fi

run_end=$(date -u +%s%N)
run_load_end=$(load_sample)
sample_resources run_after
if ((failed)); then gate_exit=1; elif ((environment_failed)); then gate_exit=3; else gate_exit=0; fi
printf 'ENVIRONMENT-EXIT=%s\n' "$environment_failed"
printf 'GATE-EXIT=%s START_UNIX_NS=%s END_UNIX_NS=%s WALL=%s LOAD_START=%s LOAD_END=%s' "$gate_exit" "$run_start" "$run_end" "$(seconds "$((run_end - run_start))")" "$run_load_start" "$run_load_end"
print_resources run_before run_after
printf ' OWN_USER_S=%s OWN_SYS_S=%s OWN_TIME_PARTIAL=%s OWN_TIME_MISSING_FIELDS=%s\n' \
    "$total_own_user" "$total_own_sys" "$((own_time_missing_fields > 0))" "$own_time_missing_fields"
exit "$gate_exit"
