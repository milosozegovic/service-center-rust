#!/usr/bin/env bash
# Starts the trial server (ideas/021) next to the dev stack, as servis.trial.test on its network, and copies the
# newest package in release/ into servis's ~/releases. Then follow docs/deployment.md inside it:
#   docker exec -it service-center-trial bash
#
# Playwright against it:
#   docker compose --profile e2e run --rm -e E2E_BASE_URL=https://servis.trial.test \
#     -e E2E_HOST_RULES="MAP servis.trial.test service-center-trial" e2e npx playwright test
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
name=service-center-trial
network=service-center-rust_default

docker build -t "$name" "$root/docker/trial"

if ! docker container inspect "$name" > /dev/null 2>&1; then
  # systemd needs the host's cgroups
  docker run -d --name "$name" --hostname trial --privileged --cgroupns=host \
    -v /sys/fs/cgroup:/sys/fs/cgroup:rw --network "$network" --network-alias servis.trial.test "$name" > /dev/null
fi

until docker exec "$name" systemctl is-system-running 2> /dev/null | grep -qE 'running|degraded'; do sleep 1; done

for package in "$@"; do
  docker exec "$name" sudo -u servis mkdir -p /home/servis/releases
  docker cp "$package" "$name:/home/servis/releases/"
  docker exec "$name" chown servis:servis "/home/servis/releases/$(basename "$package")"
  echo "Copied $(basename "$package") into ~servis/releases."
done

echo "The trial server runs: docker exec -it $name bash"
