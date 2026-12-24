#!/usr/bin/env bash
# Install OxiCalc from a local copy of the site in a clean container, start it and
# remove it: container.sh apt|dnf IMAGE. The X server runs outside, so that the
# container has only the libraries the package asks for.
set -euo pipefail
cd "$(dirname "$0")/../.."
manager=$1 image=$2

mkdir -p /tmp/.X11-unix
container=$(docker run --detach --volume "$PWD:/src:ro" \
    --volume /tmp/.X11-unix:/tmp/.X11-unix "$image" sleep infinity)
trap 'docker rm --force "$container" >/dev/null' EXIT

docker exec "$container" "/src/packaging/test/$manager.sh" install
packaging/test/smoke.sh docker exec --env DISPLAY "$container" oxicalc
docker exec "$container" "/src/packaging/test/$manager.sh" remove
