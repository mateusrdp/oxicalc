#!/usr/bin/env bash
# Install OxiCalc from a local copy of the site in clean containers, start it and
# remove it: container.sh apt|dnf IMAGE... The X server runs outside, so that a
# container has only the libraries the package asks for.
set -euo pipefail
cd "$(dirname "$0")/../.."
manager=$1
shift

mkdir -p /tmp/.X11-unix
container=
remove() { [[ -z $container ]] || docker rm --force "$container" >/dev/null; container=; }
trap remove EXIT

for image in "$@"; do
    echo "==== $image"
    container=$(docker run --detach --volume "$PWD:/src:ro" \
        --volume /tmp/.X11-unix:/tmp/.X11-unix "$image" sleep infinity)
    docker exec "$container" "/src/packaging/test/$manager.sh" install
    packaging/test/smoke.sh docker exec --env DISPLAY "$container" oxicalc
    docker exec "$container" "/src/packaging/test/$manager.sh" remove
    remove
done
