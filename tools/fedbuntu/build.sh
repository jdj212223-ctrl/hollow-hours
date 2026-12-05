#!/bin/sh
# Builds fedbuntu_<version>_all.deb from pkg/. Usage: sh tools/fedbuntu/build.sh
set -e
cd "$(dirname "$0")"
v=$(sed -n 's/^Version: //p' pkg/DEBIAN/control)
out="fedbuntu_${v}_all.deb"
chmod 755 pkg/DEBIAN/postinst pkg/DEBIAN/prerm pkg/DEBIAN/postrm pkg/usr/bin/fedbuntu pkg/usr/lib/fedbuntu/*
chmod 644 pkg/usr/lib/fedbuntu/common
# dpkg-deb may be switched off by Fedbuntu itself: fall back to its parked copy.
D=$(command -v dpkg-deb || ls /var/lib/fedbuntu/parked/usr/bin/dpkg-deb /opt/deb-hidden/dpkg-deb 2>/dev/null | head -1)
"$D" --root-owner-group --build pkg "$out"
ls -la "$out"
