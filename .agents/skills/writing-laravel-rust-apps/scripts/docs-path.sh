#!/usr/bin/env sh
# Prints the folder with the Markdown docs of the laravel-rust version in Cargo.lock. The crate lives in the
# app container's Cargo registry, so on the host its docs are copied to .laravel-rust-docs/<version>/ first.
set -eu

root=$(cd "$(dirname "$0")/../../../.." && pwd)
version=$(awk '$0 == "name = \"laravel-rust\"" { getline; gsub(/version = |"/, ""); print; exit }' "$root/Cargo.lock")

for registry in "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/; do
    if [ -f "${registry}laravel-rust-$version/docs/documentation.md" ]; then
        printf '%s\n' "${registry}laravel-rust-$version/docs"
        exit 0
    fi
done

docs="$root/.laravel-rust-docs/$version"
if [ ! -f "$docs/documentation.md" ]; then
    mkdir -p "$docs"
    if ! (cd "$root" && docker compose exec -T app sh -c "cd /usr/local/cargo/registry/src/*/laravel-rust-$version/docs && tar -cf - .") | tar -xf - -C "$docs"; then
        echo "Couldn't copy the docs out of the app container: start the stack with make up first." >&2
        exit 1
    fi
fi

printf '%s\n' "$docs"
