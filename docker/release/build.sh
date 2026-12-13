#!/usr/bin/env bash
# Builds the upload-ready package into release/ (ideas/021). From the last commit by default; with --worktree, from
# the files as they are now, uncommitted changes included, to try a package before committing.
#
# The binary is for the build machine's processor; ARCH=x86_64 or ARCH=aarch64 chooses, under emulation when it's
# another one.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"

case "${ARCH:-$(uname -m)}" in
  x86_64 | amd64) arch=x86_64 platform=linux/amd64 ;;
  aarch64 | arm64) arch=aarch64 platform=linux/arm64 ;;
  *) echo "ARCH is ${ARCH:-}: x86_64 or aarch64" >&2; exit 2 ;;
esac

source="$(mktemp -d)"
trap 'rm -rf "$source"' EXIT

if [[ "${1:-}" == "--worktree" ]]; then
  # the time too, so two builds of the same commit don't unpack into the same folder
  version="$(date +%Y.%m.%d)-$(git rev-parse --short HEAD)-dirty-$(date +%H%M)"
  # tracked and new files as they are on disk, without the deleted ones
  git ls-files -z --cached --others --exclude-standard \
    | while IFS= read -r -d '' file; do if [[ -e "$file" ]]; then printf '%s\0' "$file"; fi; done \
    | tar --null -T - -cf - | tar -xf - -C "$source"
else
  if [[ -n "$(git status --porcelain)" ]]; then
    echo "Uncommitted changes aren't in the package, which is built from the last commit; make release-worktree includes them." >&2
  fi
  version="$(git show -s --format=%cd --date=format:%Y.%m.%d HEAD)-$(git rev-parse --short HEAD)"
  git archive HEAD | tar -xf - -C "$source"
fi

docker build --platform "$platform" --file "$source/docker/release/Dockerfile" --build-arg VERSION="$version" \
  --output "type=local,dest=$source/out" "$source"

mkdir -p release
mv "$source/out/service-center-$version.tar.gz" "release/service-center-$version-$arch.tar.gz"
echo "Built release/service-center-$version-$arch.tar.gz"
