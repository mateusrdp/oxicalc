#!/usr/bin/env bash
# Install or remove OxiCalc with dnf, from the site in target/site: dnf.sh install|remove
set -euo pipefail
site=$(realpath "$(dirname "$0")/../../target/site")

# Point the published file at a local copy.
use() {
    sed -e "s|^baseurl=.*|baseurl=file://$1/rpm|" \
        -e "s|^gpgkey=.*|gpgkey=file://$site/oxicalc.asc|" \
        "$site/oxicalc.repo" > /etc/yum.repos.d/oxicalc.repo
}

if [[ $1 == remove ]]; then
    dnf remove -y oxicalc
    [[ ! -e /usr/bin/oxicalc ]]
    exit
fi

tampered=$(mktemp -d)
cp -r "$site/rpm" "$tampered"
echo '<!-- changed -->' >> "$tampered/rpm/repodata/repomd.xml"
use "$tampered"
if dnf -y --repo=oxicalc makecache; then
    echo "dnf.sh: dnf accepted a changed repository" >&2
    exit 1
fi

use "$site"
dnf install -y --setopt=install_weak_deps=False oxicalc
rpm --verify oxicalc
