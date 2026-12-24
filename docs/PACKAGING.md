# Packaging and releases

What is built, and why this way: D-053 to D-055 in [DECISIONS.md](DECISIONS.md).

| Format | File | Updates from |
|---|---|---|
| Debian, Ubuntu | `oxicalc_<version>_amd64.deb` | apt repository |
| Fedora | `oxicalc-<version>-1.x86_64.rpm` | dnf repository |
| Flatpak | `oxicalc-<version>-x86_64.flatpak` | Flatpak repository |
| AppImage | `OxiCalc-<version>-x86_64.AppImage` | nothing; download the next one |

The repositories are at <https://mateusrdp.github.io/oxicalc>, the files at
[GitHub Releases](https://github.com/mateusrdp/oxicalc/releases).

## One-time setup

Run these once, in this order, with `gh` signed in as the owner.

### GitHub Pages

```sh
gh api --method POST repos/mateusrdp/oxicalc/pages -f build_type=workflow
```

The same is in the web interface under Settings → Pages → Source → GitHub Actions.

The workflow deploys from the environment `github-pages`, which also holds the
key. Create it and let only `main` use it:

```sh
gh api --method PUT repos/mateusrdp/oxicalc/environments/github-pages --input - <<'END'
{"deployment_branch_policy": {"protected_branches": false, "custom_branch_policies": true}}
END
gh api --method POST repos/mateusrdp/oxicalc/environments/github-pages/deployment-branch-policies -f name=main
gh api repos/mateusrdp/oxicalc/environments/github-pages/deployment-branch-policies --jq '.branch_policies[].name'
```

The last command must print `main` and nothing else. If GitHub had already added
the rule, the second one reports that; this is fine.

### Signing key

Make the key in a directory of its own, so that it stays apart from your personal
keys. It has no passphrase, because the workflow has nobody to type one.

```sh
export GNUPGHOME="$(mktemp -d)"
gpg --batch --passphrase '' --quick-generate-key 'OxiCalc packages <mateusrdp@users.noreply.github.com>' rsa4096 sign never
gpg --armor --export-secret-keys | gh secret set SIGNING_KEY --env github-pages --repo mateusrdp/oxicalc
```

Keep a backup outside GitHub, which never shows a secret again. The first file is
the key, the second revokes it if it leaks:

```sh
gpg --armor --export-secret-keys > ~/oxicalc-signing-key.asc
cp "$GNUPGHOME"/openpgp-revocs.d/*.rev ~/oxicalc-signing-key.rev
chmod 600 ~/oxicalc-signing-key.*
```

Move both to offline storage, then delete the working directory:

```sh
gpgconf --kill gpg-agent
rm -r "$GNUPGHOME" && unset GNUPGHOME
```

`SIGNING_KEY` is the only secret. **If the key is lost or replaced**, users get
signature errors and must add the repository again with the commands below, so
announce it. To restore the secret from the backup:

```sh
gh secret set SIGNING_KEY --env github-pages --repo mateusrdp/oxicalc < oxicalc-signing-key.asc
```

## Making a release

1. Set `version` in the root `Cargo.toml`. Nothing else holds the version.
2. Merge `develop` into `main` by pull request.
3. Start the workflow: Actions → Release → Run workflow, or
   `gh workflow run release.yml --ref main`.

It checks the key, Pages and that the version is new; builds and tests every
package; signs; publishes the site; and creates the GitHub Release with the tag
`v<version>`. Do not create the tag by hand. If a step fails, use "Re-run failed
jobs".

GitHub Pages is cached for about ten minutes, so `apt update` can report a hash
mismatch right after a release. It goes away by itself.

## Installing

### Debian 12, Ubuntu 22.04 and newer

```sh
sudo wget -O /etc/apt/sources.list.d/oxicalc.sources https://mateusrdp.github.io/oxicalc/oxicalc.sources
sudo apt update
sudo apt install oxicalc
```

Remove with `sudo apt remove oxicalc` and by deleting that file.

### Fedora

```sh
sudo curl -o /etc/yum.repos.d/oxicalc.repo https://mateusrdp.github.io/oxicalc/oxicalc.repo
sudo dnf install oxicalc
```

dnf shows the key's fingerprint and asks once; compare it with the one on the web
site.

### Flatpak

```sh
flatpak install https://mateusrdp.github.io/oxicalc/oxicalc.flatpakref
```

The `.flatpak` file from the release installs the same app and gets the same
updates. The runtime comes from Flathub, which `flatpak` offers to add.

### AppImage

```sh
chmod +x OxiCalc-*.AppImage && ./OxiCalc-*.AppImage
```

To check any downloaded file, with the key from the web site:

```sh
curl https://mateusrdp.github.io/oxicalc/oxicalc.asc | gpg --import
gpg --verify SHA256SUMS.asc SHA256SUMS && sha256sum --check --ignore-missing SHA256SUMS
```

## Building and testing locally

Ubuntu 24.04 or Debian, with `apt-utils appstream-compose createrepo-c flatpak
librsvg2-bin librsvg2-common ostree rpm squashfs-tools`, and for the tests
`desktop-file-utils docker xvfb x11-apps x11-utils`:

```sh
cargo build --release --locked -p oxicalc-app
packaging/stage.sh                      # target/packages/stage
packaging/deb.sh                        # also rpm.sh, flatpak.sh
RUNTIME=runtime-x86_64 packaging/appimage.sh   # see packages.yml for the download
packaging/site.sh                       # signs; needs all four and a key in GNUPGHOME
packaging/test/container.sh apt debian:13
packaging/test/container.sh dnf fedora:latest
packaging/test/flatpak.sh
packaging/test/appimage.sh
```

`site.sh` signs with the first secret key it finds, so set `GNUPGHOME` to a
directory with a throwaway key. A binary built on a newer system than Debian 12
only runs on systems as new; the workflow builds the ones to publish.

## F-Droid (for the mobile milestone)

F-Droid builds apps from source on its own servers and signs them itself. From
its [inclusion policy](https://f-droid.org/docs/Inclusion_Policy/), checked on
2026-12-24:

- **Everything linked in must be free software**, by the lists of Debian, the FSF
  or the OSI. All our crates are.
- **Build tools must be free software too.** Rust from rustup is accepted.
- **No prebuilt libraries in the repository.** The `.so` files are built there.
- **The application ID must be ours**: `io.github.mateusrdp.oxicalc`.
- No tracking, no ads, no download of code.

What v0.8 has to provide:

- A tag per release, which the Release workflow creates, whose Android
  `versionCode` rises every time. `Cargo.toml` must stay the source of both.
- A build that runs from the command line with a pinned Rust version and NDK.
- Descriptions, icon and screenshots in `fastlane/metadata/android/en-US`:
  `title.txt`, `short_description.txt`, `full_description.txt`,
  `changelogs/<versionCode>.txt`, `images/icon.png`,
  `images/phoneScreenshots/`.
- A merge request to [fdroiddata](https://gitlab.com/fdroid/fdroiddata) with
  `metadata/io.github.mateusrdp.oxicalc.yml`: `Categories`, `License`
  (`GPL-3.0-or-later`), `SourceCode`, `IssueTracker`, and under `Builds` the
  `versionName`, `versionCode`, `commit`, the build commands, `ndk` and the
  `output` APK. Follow the entry of a current Rust app there.

### Slint's licence

Slint 1.19 is offered under GPL-3.0-only, a royalty-free licence or a paid one.

- **On the desktop** we use the royalty-free licence (D-003). It asks for Slint's
  badge near the downloads, which the web site and the README show (D-055). Do
  not remove it.
- **On F-Droid the royalty-free licence does not count as free software**: it
  forbids embedded use and offering Slint on its own. The GPL option is accepted.
  Our code is GPL-3.0-or-later, so it can be combined with Slint under
  GPL-3.0-only; that APK as a whole is then under GPL-3.0. Nothing in the code has
  to change, only the licence we state for that build. **The owner has to confirm
  this choice before v0.8 submits anything**, since it adds to D-003.
