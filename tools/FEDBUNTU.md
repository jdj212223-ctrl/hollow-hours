# Fedbuntu: turn a cloud container (Ubuntu) into Fedora

> There is also a real `.deb` app that does this (and undoes it) on any Debian/Ubuntu machine: [FedorizedUbuntu](https://github.com/jdj212223-ctrl/FedorizedUbuntu).

Run this in a fresh Claude Code cloud session and the container becomes **Fedbuntu**:

- A real Fedora system (the official Fedora Container image, checksum-verified) lives at `/fedora`.
- `dnf` and `rpm` are Fedora's. **APT and every `.deb` tool are parked** (`/opt/apt-hidden`, `/opt/deb-hidden`): `apt` and `dpkg` say "command not found". Only `.rpm`.
- **Merged**: anything installed with `dnf` works as a normal command here, and its apps show up in the app menu (`/usr/local/fedora-bin`, `/usr/local/share/applications`). Every `dnf install` / `remove` re-merges.
- The system calls itself **Fedora Linux** (`/etc/os-release`; Ubuntu's is kept as `/usr/lib/os-release.ubuntu-original`).
- **GNOME Software is Fedora's** (PackageKit with the dnf backend), so it recommends Fedora software, not Debian's.
- Optional: **Fedora's KDE Plasma** (`--kde`, a big download).

## Run it

Claude: when the person asks you to "fedoraize" the container, run this from the repository folder:

```bash
awk '/^```bash fedbuntu.sh$/{f=1;next} f&&/^```$/{exit} f' tools/FEDBUNTU.md > /tmp/fedbuntu.sh && bash /tmp/fedbuntu.sh
```

With Fedora's KDE too:

```bash
awk '/^```bash fedbuntu.sh$/{f=1;next} f&&/^```$/{exit} f' tools/FEDBUNTU.md > /tmp/fedbuntu.sh && bash /tmp/fedbuntu.sh --kde
```

It takes a few minutes (KDE: about ten more). It's safe to run again: finished steps are skipped.

## Good to know

- Needs root and an x86_64 container (Claude Code cloud containers are both). The Fedora image comes from `dl.fedoraproject.org`. Packages come from Fedora's mirrors, which the default network policy allows as package registries.
- The kernel stays the host's: a container can't swap kernels.
- Fedora's `fedora-cisco-openh264` repo is turned off: it only works over plain HTTP, which the cloud proxy refuses.
- GNOME Software won't run as root, so it runs as the Fedora user `player`, who may install apps without a password.
- Fedora's KDE is Wayland only. With no GPU in the container, KWin can't take screenshots (it crashes asking for EGL), but KDE's apps run fine as windows: `DISPLAY=:99 dolphin`.
- `fedora` opens a shell on the Fedora side; `fedora "some command"` runs one command there.
- Everything here is lost when the container is reclaimed. Run it again in the next session.

## Undo

```bash
mv /opt/apt-hidden/* /usr/bin/ && mv /opt/deb-hidden/* /usr/bin/ && cp /usr/lib/os-release.ubuntu-original /usr/lib/os-release && rm -f /usr/local/bin/{dnf,dnf5,rpm,gnome-software} /etc/profile.d/fedbuntu.sh && rm -rf /usr/local/fedora-bin
```

(Some dpkg tools originally lived in `/usr/sbin`. They work from `/usr/bin` too.)

## The script

```bash fedbuntu.sh
#!/bin/bash
# Fedbuntu: makes this Ubuntu container Fedora. See tools/FEDBUNTU.md. Usage: bash fedbuntu.sh [--kde]
set -euo pipefail
KDE=0; [ "${1:-}" = "--kde" ] && KDE=1
R=${FEDBUNTU_ROOT:-/fedora}
say() { printf '\n== %s\n' "$*"; }
[ "$(id -u)" = 0 ] || { echo "Run as root."; exit 1; }
[ "$(uname -m)" = x86_64 ] || { echo "Only x86_64 for now."; exit 1; }

# 1. The real Fedora: the official container image, newest release that has one, checksum-verified.
if [ ! -x "$R/usr/bin/dnf5" ] && [ ! -x "$R/usr/bin/dnf" ]; then
  say "Downloading Fedora"
  BASE=https://dl.fedoraproject.org/pub/fedora/linux/releases
  W=$(mktemp -d)
  for ver in $(curl -fsS "$BASE/" | grep -oE 'href="[0-9]+/' | grep -oE '[0-9]+' | sort -rn); do
    U="$BASE/$ver/Container/x86_64/images"
    IMG=$(curl -fsS "$U/" 2>/dev/null | grep -oE 'Fedora-Container-Base-Generic-[0-9.-]+\.x86_64\.oci\.tar\.xz' | head -1) || true
    [ -n "$IMG" ] && break
  done
  [ -n "${IMG:-}" ] || { echo "No Fedora container image found."; exit 1; }
  echo "Fedora $ver: $IMG"
  curl -fsS -o "$W/$IMG" "$U/$IMG"
  SUMS=$(curl -fsS "$U/" | grep -oE 'href="[^"]*CHECKSUM"' | head -1 | cut -d'"' -f2)
  curl -fsS -o "$W/CHECKSUM" "$U/$SUMS"
  want=$(grep -E "SHA256 \($IMG\)" "$W/CHECKSUM" | awk '{print $NF}')
  have=$(sha256sum "$W/$IMG" | awk '{print $1}')
  [ -n "$want" ] && [ "$want" = "$have" ] || { echo "Checksum mismatch: $have vs $want"; exit 1; }
  echo "SHA256 verified: $have"
  mkdir -p "$W/oci" "$R"; tar -xJf "$W/$IMG" -C "$W/oci"
  # OCI layout: index.json -> manifest -> layers (in order).
  for layer in $(python3 -I - "$W/oci" <<'PY'
import json, sys, os
d = sys.argv[1]
blob = lambda h: os.path.join(d, "blobs", *h.split(":"))
idx = json.load(open(os.path.join(d, "index.json")))
m = json.load(open(blob(idx["manifests"][0]["digest"])))
if "manifests" in m:  # an index inside the index
    m = json.load(open(blob(m["manifests"][0]["digest"])))
for l in m["layers"]: print(blob(l["digest"]))
PY
  ); do tar -xf "$layer" -C "$R"; done
  rm -rf "$W"
fi
grep -E '^(NAME|VERSION)=' "$R/etc/os-release"

# 2. The cloud proxy's certificate, so dnf can reach Fedora's mirrors.
for ca in /root/.ccr/ca-bundle.crt /usr/local/share/ca-certificates/*.crt; do
  [ -f "$ca" ] && cp "$ca" "$R/etc/pki/ca-trust/source/anchors/agent-proxy-$(basename "$ca")"
done

# 3. The bridge commands.
say "Installing the fedora / dnf / rpm commands"
cat > /usr/local/bin/fedora <<'EOF'
#!/bin/bash
# fedora: a shell (or a command) inside the Fedora system at /fedora. dnf works in there.
R=/fedora
for d in proc sys dev dev/pts tmp home; do mountpoint -q $R/$d || { mkdir -p $R/$d; mount --rbind /$d $R/$d 2>/dev/null || mount -t ${d/dev\/pts/devpts} none $R/$d 2>/dev/null; }; done
cp -f /etc/resolv.conf $R/etc/resolv.conf 2>/dev/null
P="$HTTPS_PROXY"; [ -z "$P" ] && P="$https_proxy"
env_args=(HOME=/root TERM="${TERM:-xterm}" PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin LANG=C.UTF-8 DISPLAY="$DISPLAY")
[ -n "$P" ] && env_args+=(HTTPS_PROXY="$P" https_proxy="$P" HTTP_PROXY="$P" http_proxy="$P" NO_PROXY="$NO_PROXY" no_proxy="$no_proxy")
if [ $# -eq 0 ]; then exec chroot $R /usr/bin/env -i "${env_args[@]}" PS1='[fedora \W]# ' /bin/bash --norc -c "cd \"$PWD\" 2>/dev/null; exec bash --norc"
else exec chroot $R /usr/bin/env -i "${env_args[@]}" /bin/bash -c "cd \"$PWD\" 2>/dev/null; $*"; fi
EOF
cat > /usr/local/bin/fedora-exec <<'EOF'
#!/bin/bash
# fedora-exec CMD [ARGS...]: runs one Fedora program from the main side, same folder, same display, args kept exactly.
R=/fedora
for d in proc sys dev dev/pts tmp home; do mountpoint -q $R/$d || { mkdir -p $R/$d; mount --rbind /$d $R/$d 2>/dev/null; }; done
P="${HTTPS_PROXY:-$https_proxy}"
exec chroot $R /usr/bin/env -i HOME=/root TERM="${TERM:-xterm}" LANG=C.UTF-8 DISPLAY="$DISPLAY" \
  WAYLAND_DISPLAY="$WAYLAND_DISPLAY" XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" \
  PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin ${P:+HTTPS_PROXY=$P https_proxy=$P} \
  /bin/bash -c 'cd "$1" 2>/dev/null; shift; exec "$@"' _ "$PWD" "$@"
EOF
cat > /usr/local/bin/dnf <<'EOF'
#!/bin/bash
# dnf here is Fedora's: it runs inside the Fedora system at /fedora, then merges what changed into this side.
# (APT is parked in /opt/apt-hidden, .deb tools in /opt/deb-hidden.)
/usr/local/bin/fedora "dnf $(printf '%q ' "$@")"; rc=$?
case " $* " in *" install "*|*" remove "*|*" erase "*|*" upgrade "*|*" update "*|*" group "*|*" reinstall "*|*" swap "*) /usr/local/bin/fedora-sync;; esac
exit $rc
EOF
ln -sf dnf /usr/local/bin/dnf5
cat > /usr/local/bin/rpm <<'EOF'
#!/bin/bash
# rpm here is Fedora's (inside /fedora). .deb tools are parked in /opt/deb-hidden.
exec /usr/local/bin/fedora "rpm $(printf '%q ' "$@")"
EOF
cat > /usr/local/bin/fedora-sync <<'EOF'
#!/bin/bash
# fedora-sync: merges the Fedora side into this one. Every Fedora command this side doesn't have gets a launcher
# in /usr/local/fedora-bin (on PATH), and every Fedora app gets its menu entry here. Runs after each dnf.
B=/usr/local/fedora-bin; A=/usr/local/share/applications; mkdir -p $B $A
rm -f $B/* ; grep -l '^X-Fedbuntu=1' $A/*.desktop 2>/dev/null | xargs -r rm -f
n=0
for f in /fedora/usr/bin/* /fedora/usr/sbin/*; do
  c=${f##*/}
  [ -x "$f" ] || continue
  for h in /usr/bin /bin /usr/sbin /sbin /usr/local/bin; do [ -e "$h/$c" ] && continue 2; done
  printf '#!/bin/sh\nexec /usr/local/bin/fedora-exec %q "$@"\n' "${f#/fedora}" > $B/$c; chmod +x $B/$c; n=$((n+1))
done
m=0
for d in /fedora/usr/share/applications/*.desktop; do
  [ -e "$d" ] || continue
  name=${d##*/}; [ -e /usr/share/applications/$name ] && continue
  icon=$(sed -n 's/^Icon=//p' "$d" | head -1); ipath=""
  if [ -n "$icon" ] && [ "${icon#/}" = "$icon" ]; then
    ipath=$(ls /fedora/usr/share/icons/hicolor/scalable/apps/$icon.svg /fedora/usr/share/icons/hicolor/256x256/apps/$icon.png \
      /fedora/usr/share/icons/hicolor/128x128/apps/$icon.png /fedora/usr/share/icons/hicolor/48x48/apps/$icon.png \
      /fedora/usr/share/icons/breeze/apps/48/$icon.svg /fedora/usr/share/pixmaps/$icon.png 2>/dev/null | head -1)
  fi
  sed -E -e 's#^(Exec|TryExec)=#\1=/usr/local/bin/fedora-exec #' -e '/^TryExec=/d' \
    ${ipath:+-e "s#^Icon=.*#Icon=$ipath#"} -e '0,/^\[Desktop Entry\]/s//[Desktop Entry]\nX-Fedbuntu=1/' "$d" > $A/$name
  m=$((m+1))
done
command -v update-desktop-database >/dev/null && update-desktop-database -q $A 2>/dev/null
echo "fedbuntu: $n Fedora commands and $m Fedora apps merged in"
EOF
chmod +x /usr/local/bin/{fedora,fedora-exec,dnf,rpm,fedora-sync}
cat > /etc/profile.d/fedbuntu.sh <<'EOF'
# Fedbuntu: Fedora's programs (installed with dnf) work as normal commands here.
case ":$PATH:" in *:/usr/local/fedora-bin:*) ;; *) PATH="$PATH:/usr/local/fedora-bin";; esac
EOF
grep -q fedbuntu /etc/bash.bashrc || echo '. /etc/profile.d/fedbuntu.sh' >> /etc/bash.bashrc
hash -r

# 4. dnf on the Fedora side: trust the proxy, skip the plain-HTTP repo, base tools.
say "Setting up dnf"
fedora "update-ca-trust"
fedora "dnf config-manager setopt fedora-cisco-openh264.enabled=0" >/dev/null 2>&1 || true
fedora "dnf install -y -q procps-ng which fastfetch cowsay" >/dev/null

# 5. GNOME Software, Fedora's (PackageKit with the dnf backend), run as user "player".
say "Installing Fedora's GNOME Software"
fedora "dnf install -y -q --setopt=install_weak_deps=False gnome-software PackageKit dbus-daemon polkit" >/dev/null
fedora "id player >/dev/null 2>&1 || useradd -m player; mkdir -p /etc/polkit-1/rules.d"
cat > "$R/etc/polkit-1/rules.d/49-player-packagekit.rules" <<'EOF'
polkit.addRule(function(action, subject) {
  if (action.id.indexOf('org.freedesktop.packagekit.') == 0 && subject.user == 'player') return polkit.Result.YES;
});
EOF
cat > "$R/usr/local/bin/fedora-software" <<'EOF'
#!/bin/bash
# Fedora's GNOME Software: Fedora's system bus (+ polkit, PackageKit with the dnf backend), the app as user "player".
mkdir -p /run/dbus
pgrep -x dbus-daemon -u root >/dev/null || { rm -f /run/dbus/pid; dbus-daemon --system --fork; }
pgrep -x polkitd >/dev/null || (setsid /usr/lib/polkit-1/polkitd --no-debug >/dev/null 2>&1 &)
sleep 1
R=/tmp/rt-player; mkdir -p $R; chown player $R; chmod 700 $R
exec runuser -u player -- env HOME=/home/player XDG_RUNTIME_DIR=$R DISPLAY="$DISPLAY" LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo NO_AT_BRIDGE=1 \
  HTTPS_PROXY="$HTTPS_PROXY" https_proxy="$https_proxy" dbus-run-session -- gnome-software "$@"
EOF
chmod +x "$R/usr/local/bin/fedora-software"
cat > /usr/local/bin/gnome-software <<'EOF'
#!/bin/bash
# GNOME Software runs on the Fedora side: Fedora apps, installed with dnf.
exec /usr/local/bin/fedora "fedora-software $*"
EOF
chmod +x /usr/local/bin/gnome-software

# 6. Fedora's KDE Plasma (optional, big).
if [ $KDE = 1 ]; then
  say "Installing Fedora's KDE Plasma (this takes a while)"
  fedora "dnf group install -y -q kde-desktop" >/dev/null
fi

# 7. No more APT, no more .deb.
say "Parking APT and the .deb tools"
mkdir -p /opt/apt-hidden /opt/deb-hidden
for t in apt apt-get apt-cache apt-mark apt-config apt-key; do
  [ -e /usr/bin/$t ] && mv /usr/bin/$t /opt/apt-hidden/
done
for f in /usr/bin/dpkg* /usr/sbin/dpkg*; do [ -e "$f" ] && mv "$f" /opt/deb-hidden/; done
hash -r

# 8. This side calls itself Fedora now.
[ -e /usr/lib/os-release.ubuntu-original ] || cp /usr/lib/os-release /usr/lib/os-release.ubuntu-original
cp "$R/usr/lib/os-release" /usr/lib/os-release

# 9. Merge, and check.
say "Merging"
/usr/local/bin/fedora-sync
say "Done"
grep -E '^(NAME|VERSION)=' /etc/os-release
command -v apt >/dev/null && echo "apt: still here?!" || echo "apt: gone"
command -v dpkg >/dev/null && echo "dpkg: still here?!" || echo "dpkg: gone"
/usr/local/fedora-bin/cowsay "Welcome to Fedbuntu"
echo "Open a new terminal (or: . /etc/profile.d/fedbuntu.sh) so Fedora's commands are on PATH."
```
