#!/usr/bin/env bash
# Package the CI-built Linux executable; this script never compiles Rust.
set -euo pipefail
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
binary=${1:-"$repo/target/release/ivey"}
out=${2:-"$repo/dist"}
version=$(python3 - "$repo/Cargo.toml" <<'PY'
import pathlib, re, sys
manifest = pathlib.Path(sys.argv[1]).read_text(encoding='utf-8')
package = re.search(r'^\[package\]\s*$(.*?)(?=^\[|\Z)', manifest, re.M | re.S)
if package is None:
    raise SystemExit('Cargo.toml has no [package] section')
match = re.search(r'^version\s*=\s*"([^"]+)"', package.group(1), re.M)
if match is None:
    raise SystemExit('Cargo.toml [package] has no version')
print(match.group(1))
PY
)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Unsupported package version: $version" >&2; exit 1; }
[[ -f $binary && -x $binary ]] || { echo "Missing executable: $binary" >&2; exit 1; }
for program in dpkg-deb dpkg-shlibdeps rpmbuild flatpak-builder flatpak; do
  command -v "$program" >/dev/null || { echo "Missing packaging tool: $program" >&2; exit 1; }
done
mkdir -p "$out"
out=$(cd "$out" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/ivey-package.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
stage="$work/root"
app_id=io.github.iveymm.ivey
install -Dm755 "$binary" "$stage/opt/ivey/ivey"
install -Dm644 "$repo/LICENSE" "$stage/usr/share/licenses/ivey/LICENSE"
install -Dm644 "$repo/THIRD_PARTY_LICENSES.txt" "$stage/usr/share/licenses/ivey/THIRD_PARTY_LICENSES.txt"
install -Dm644 "$repo/assets/fonts/OFL.txt" "$stage/usr/share/licenses/ivey/OFL.txt"
install -Dm644 "$repo/packaging/linux/$app_id.desktop" "$stage/usr/share/applications/$app_id.desktop"
install -Dm644 "$repo/packaging/linux/$app_id.metainfo.xml" "$stage/usr/share/metainfo/$app_id.metainfo.xml"
install -Dm644 "$repo/assets/icon.png" "$stage/usr/share/icons/hicolor/256x256/apps/$app_id.png"
mkdir -p "$stage/usr/bin"
ln -s ../../opt/ivey/ivey "$stage/usr/bin/ivey"

# Compute dependencies from the actual ELF, rather than a guessed library list.
mkdir -p "$work/debian"
printf 'Source: ivey\nPackage: ivey\nArchitecture: amd64\n' > "$work/debian/control"
depends=$(cd "$work" && dpkg-shlibdeps -O -e"$stage/opt/ivey/ivey" | sed -n 's/^shlibs:Depends=//p')
[[ -n $depends ]] || { echo 'dpkg-shlibdeps returned no dependencies' >&2; exit 1; }
mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<EOF
Package: ivey
Version: $version
Section: games
Priority: optional
Architecture: amd64
Maintainer: ivey contributors <https://github.com/nyakokitsu/ivey>
Depends: $depends
Description: Deadlock mod manager and launcher
 A native desktop application for managing and launching Deadlock mods.
EOF
dpkg-deb --build --root-owner-group "$stage" "$out/ivey_${version}_amd64.deb"

# RPM reads the same installed layout, without Debian's control directory.
rm -rf "$stage/DEBIAN"
mkdir -p "$work/rpmbuild"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
cat > "$work/rpmbuild/SPECS/ivey.spec" <<EOF
Name: ivey
Version: $version
Release: 1
Summary: Deadlock mod manager and launcher
License: GPL-3.0-or-later AND OFL-1.1 AND MIT
URL: https://github.com/nyakokitsu/ivey
BuildArch: x86_64

%description
A native desktop application for managing and launching Deadlock mods.

%install
mkdir -p "%{buildroot}"
cp -a "$stage/." "%{buildroot}/"

%files
/opt/ivey/ivey
%license /usr/share/licenses/ivey/LICENSE
%license /usr/share/licenses/ivey/THIRD_PARTY_LICENSES.txt
%license /usr/share/licenses/ivey/OFL.txt
/usr/bin/ivey
/usr/share/applications/$app_id.desktop
/usr/share/metainfo/$app_id.metainfo.xml
/usr/share/icons/hicolor/256x256/apps/$app_id.png
EOF
rpmbuild -bb --define "_topdir $work/rpmbuild" "$work/rpmbuild/SPECS/ivey.spec"
install -m644 "$work/rpmbuild/RPMS/x86_64/ivey-$version-1.x86_64.rpm" "$out/"

# This Flatpak bundles the CI-built ELF; freedesktop runtime must supply its
# dynamically linked libraries. Host Steam commands go through flatpak-spawn.
flat_source="$work/flatpak/source"
mkdir -p "$flat_source"
install -m755 "$binary" "$flat_source/ivey"
install -m644 "$repo/LICENSE" "$flat_source/LICENSE"
install -m644 "$repo/THIRD_PARTY_LICENSES.txt" "$flat_source/THIRD_PARTY_LICENSES.txt"
install -m644 "$repo/assets/fonts/OFL.txt" "$flat_source/OFL.txt"
install -m644 "$repo/packaging/linux/$app_id.desktop" "$flat_source/$app_id.desktop"
install -m644 "$repo/packaging/linux/$app_id.metainfo.xml" "$flat_source/$app_id.metainfo.xml"
install -m644 "$repo/assets/icon.png" "$flat_source/$app_id.png"
install -m755 "$repo/packaging/linux/host-command" "$flat_source/host-command"
cp "$repo/packaging/linux/flatpak.json" "$work/flatpak/flatpak.json"
flatpak-builder --user --state-dir="$work/flatpak/state" --default-branch=stable --force-clean --repo="$work/flatpak/repo" "$work/flatpak/build" "$work/flatpak/flatpak.json"
flatpak build-bundle "$work/flatpak/repo" "$out/ivey-${version}-x86_64.flatpak" "$app_id" stable

# Fail if even one requested artifact is absent or empty.
for artifact in "$out/ivey_${version}_amd64.deb" "$out/ivey-${version}-1.x86_64.rpm" "$out/ivey-${version}-x86_64.flatpak"; do
  test -s "$artifact"
  printf '%s\n' "$artifact"
done
