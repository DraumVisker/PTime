#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
command -v dpkg-deb >/dev/null
cargo build --release --locked "$@"
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
version=${version/-/~}
arch=$(dpkg --print-architecture)
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
mkdir -p "$root/DEBIAN" "$root/usr/bin" "$root/usr/share/doc/persian-time" dist
install -m755 target/release/ptime "$root/usr/bin/ptime"
install -m644 README.md README.fa.md LICENSE "$root/usr/share/doc/persian-time/"
# Determine linked runtime package dependencies using Debian's tools.
mkdir -p "$root/debian"
printf 'Source: persian-time\nSection: utils\nPriority: optional\nMaintainer: PTime contributors <noreply@example.invalid>\n\nPackage: persian-time\nArchitecture: any\nDescription: Persian time\n' > "$root/debian/control"
deps=$(cd "$root" && dpkg-shlibdeps -O -eusr/bin/ptime | sed -n 's/^shlibs:Depends=//p') || { echo 'dpkg-shlibdeps requires a Debian packaging build environment'; exit 1; }
rm -rf -- "$root/debian"
cat > "$root/DEBIAN/control" <<CONTROL
Package: persian-time
Version: $version
Architecture: $arch
Maintainer: PTime contributors
Depends: ${deps:-libc6}, coreutils
Section: utils
Priority: optional
Description: Persian calendar and historical terminal application
CONTROL
dpkg-deb --root-owner-group --build "$root" "dist/persian-time_${version}_${arch}.deb"
