#!/usr/bin/env bash
# Sign the built packages and lay out the web site with the apt, dnf and Flatpak
# repositories:
#   target/packages  the packages; the RPM is signed in place, the Flatpak bundle
#                    is replaced by one that knows its repository, and SHA256SUMS
#                    is added
#   target/site      what GitHub Pages serves
# Signs with the first secret key of the current GnuPG home.
set -euo pipefail
cd "$(dirname "$0")/.."

url=https://mateusrdp.github.io/oxicalc
app_id=io.github.mateusrdp.oxicalc
packages=$PWD/target/packages
site=$PWD/target/site

key=$(gpg --batch --list-secret-keys --with-colons | awk -F: '$1 == "fpr" { print $10; exit }')
[[ -n $key ]] || { echo "site.sh: no secret key to sign with" >&2; exit 1; }
deb=$(echo "$packages"/*.deb)
rpm=$(echo "$packages"/*.rpm)
bundle=$(echo "$packages"/*.flatpak)
version=$(dpkg-deb --field "$deb" Version)

sign() { gpg --batch --yes --local-user "$key" "$@"; }

rm -rf "$site"
mkdir -p "$site"
gpg --batch --armor --export "$key" > "$site/oxicalc.asc"
cp "packaging/$app_id.svg" "$site/icon.svg"
for template in packaging/site/*.in; do
    sed -e "s|@URL@|$url|g" -e "s/@VERSION@/$version/" -e "s/@FINGERPRINT@/$key/" \
        "$template" > "$site/$(basename "$template" .in)"
done
# These two carry the key, so that adding the repository is a single step. In the
# apt file a blank line of the key is written as a dot.
sed -e 's/^$/./' -e 's/^/ /' "$site/oxicalc.asc" >> "$site/oxicalc.sources"
echo "GPGKey=$(gpg --batch --export "$key" | base64 -w0)" >> "$site/oxicalc.flatpakref"

# apt
index=dists/stable/main/binary-amd64
mkdir -p "$site/deb/pool" "$site/deb/$index"
cp "$deb" "$site/deb/pool"
(
    cd "$site/deb"
    apt-ftparchive packages pool > "$index/Packages"
    gzip -9nk "$index/Packages"
    # Written elsewhere first, or the file would list its own unfinished self.
    release=$(apt-ftparchive \
        -o APT::FTPArchive::Release::Origin=OxiCalc \
        -o APT::FTPArchive::Release::Label=OxiCalc \
        -o APT::FTPArchive::Release::Suite=stable \
        -o APT::FTPArchive::Release::Codename=stable \
        -o APT::FTPArchive::Release::Architectures=amd64 \
        -o APT::FTPArchive::Release::Components=main \
        release dists/stable)
    echo "$release" > dists/stable/Release
    sign --armor --detach-sign --output dists/stable/Release.gpg dists/stable/Release
    sign --clearsign --output dists/stable/InRelease dists/stable/Release
)

# dnf
rpmsign --define "_gpg_name $key" --addsign "$rpm"
mkdir "$site/rpm"
cp "$rpm" "$site/rpm"
createrepo_c --quiet "$site/rpm"
sign --armor --detach-sign "$site/rpm/repodata/repomd.xml"

# Flatpak
ostree init --mode=archive-z2 --repo="$site/flatpak"
flatpak build-import-bundle --no-update-summary --gpg-sign="$key" "$site/flatpak" "$bundle"
flatpak build-update-repo --title=OxiCalc --default-branch=stable --generate-static-deltas \
    --gpg-sign="$key" "$site/flatpak"
flatpak build-bundle --repo-url="$url/flatpak" --gpg-keys="$site/oxicalc.asc" \
    --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    "$site/flatpak" "$bundle" "$app_id" stable

# The Android package is only there in a release.
(cd "$packages" && shopt -s nullglob && sha256sum -- *.deb *.rpm *.flatpak *.AppImage *.apk > SHA256SUMS)
sign --armor --detach-sign "$packages/SHA256SUMS"
