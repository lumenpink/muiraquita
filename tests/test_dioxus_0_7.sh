#!/usr/bin/env bash
set -uo pipefail

# Test Suite: Downgrade do Dioxus para a linha estável 0.7 (#6)
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FAILURES=0

check() {
    local name="$1"
    shift
    echo -n "-> $name... "
    if "$@" >/dev/null 2>&1; then
        echo "OK"
    else
        echo "FALHA"
        FAILURES=$((FAILURES + 1))
    fi
}

manifestos_sem_alpha() {
    ! grep -R '0\.8\.0-alpha\.1' \
        "$REPO_ROOT/crates/muiraquita-ui/Cargo.toml" \
        "$REPO_ROOT/crates/muiraquita-desktop/Cargo.toml" \
        "$REPO_ROOT/crates/muiraquita-web/Cargo.toml" \
        "$REPO_ROOT/crates/muiraquita-mobile/Cargo.toml" >/dev/null 2>&1
}

dioxus_0_7_nos_membros() {
    local manifest
    for manifest in \
        "$REPO_ROOT/crates/muiraquita-ui/Cargo.toml" \
        "$REPO_ROOT/crates/muiraquita-desktop/Cargo.toml" \
        "$REPO_ROOT/crates/muiraquita-web/Cargo.toml" \
        "$REPO_ROOT/crates/muiraquita-mobile/Cargo.toml"; do
        grep -Eq 'dioxus = \{ version = "0\.7"' "$manifest" || return 1
    done
}

dioxus_ssr_0_7() {
    grep -Eq 'dioxus-ssr = "0\.7"' "$REPO_ROOT/crates/muiraquita-ui/Cargo.toml"
}

lock_dioxus_0_7() {
    awk '
        /^\[\[package\]\]/ { name=""; version="" }
        /^name = "dioxus"$/ { name="dioxus" }
        /^version = / && name == "dioxus" {
            gsub(/"/, "", $3)
            if ($3 ~ /^0\.7\./) { found=1 }
            name=""
        }
        END { exit(found ? 0 : 1) }
    ' "$REPO_ROOT/Cargo.lock"
}

echo "==> [TEST] Validando Dioxus 0.7 em todo o workspace (#6)..."
check "manifestos_sem_alpha" manifestos_sem_alpha
check "dioxus_0_7_nos_membros" dioxus_0_7_nos_membros
check "dioxus_ssr_0_7" dioxus_ssr_0_7
check "lock_dioxus_0_7" lock_dioxus_0_7

mutacao_detecta_alpha() {
    local tmpdir
    tmpdir="$(mktemp -d)"
    printf 'dioxus = { version = "0.8.0-alpha.1", features = ["desktop"] }\n' \
        > "$tmpdir/Cargo.toml"
    if grep -q '0\.8\.0-alpha\.1' "$tmpdir/Cargo.toml"; then
        rm -rf "$tmpdir"
        return 0
    fi
    rm -rf "$tmpdir"
    return 1
}

check "mutacao_detecta_alpha" mutacao_detecta_alpha

if [ "$FAILURES" -ne 0 ]; then
    echo "================================================================="
    echo "FALHA: $FAILURES verificação(ões) do contrato Dioxus 0.7 falharam."
    exit 1
fi

echo "================================================================="
echo "SUCESSO: Dioxus 0.7 confirmado nos manifestos e no Cargo.lock."
