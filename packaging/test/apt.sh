#!/usr/bin/env bash
# Install or remove OxiCalc with apt, from the site in target/site: apt.sh install|remove
set -euo pipefail
site=$(realpath "$(dirname "$0")/../../target/site")
list=/etc/apt/sources.list.d/oxicalc.sources
export DEBIAN_FRONTEND=noninteractive

# Point the published file at a local copy, and read only that repository.
update_from() {
    sed "s|^URIs: .*|URIs: file:$1/deb|" "$site/oxicalc.sources" > "$list"
    apt-get update -o Dir::Etc::sourcelist="$list" -o Dir::Etc::sourceparts=/dev/null \
        -o APT::Get::List-Cleanup=0 -o APT::Update::Error-Mode=any
}

if [[ $1 == remove ]]; then
    apt-get remove -y oxicalc
    [[ ! -e /usr/bin/oxicalc ]]
    exit
fi

tampered=$(mktemp -d)
chmod 755 "$tampered"
cp -r "$site/deb" "$tampered"
sed -i 's/^Origin: .*/Origin: Someone else/' "$tampered/deb/dists/stable/InRelease"
if update_from "$tampered"; then
    echo "apt.sh: apt accepted a changed repository" >&2
    exit 1
fi

update_from "$site"
apt-get update
apt-get install -y --no-install-recommends oxicalc
