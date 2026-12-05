#!/bin/sh
# Makes Hollow-Hours-<arch>.rpm from an unpacked Linux build (the hollow-hours/ folder from the tar.gz).
# Usage: sh linux/build-rpm.sh <version, e.g. 6.1.103> <path to the unpacked hollow-hours folder>
set -e
ver="$1"; src="$(cd "$2" && pwd)"
top="$(pwd)/rpmbuild"
rm -rf "$top"; mkdir -p "$top"
rpmbuild -bb --define "_topdir $top" --define "ver $ver" --define "src $src" linux/hollow-hours.spec
arch="$(uname -m)"
cp "$top"/RPMS/*/hollow-hours-"$ver"-1.*.rpm "Hollow-Hours-$arch.rpm"
ls -la "Hollow-Hours-$arch.rpm"
