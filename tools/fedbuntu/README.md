# Fedbuntu (.deb)

Turns any Debian or Ubuntu system into Fedora, and back. Your Debian/Ubuntu stays underneath, untouched:
apt and `.deb` are only switched off while Fedbuntu is on.

```bash
sudo apt install ./fedbuntu_1.0.0_all.deb
```

```bash
sudo fedbuntu on
```

What `on` does:

- Downloads the official Fedora container image from dl.fedoraproject.org (newest release, SHA256-checked) into
  `/var/lib/fedbuntu/fedora`. x86_64 and aarch64.
- **Switches apt, dpkg and `.deb` off.** They're moved aside, not deleted: `apt`, `dpkg`, `gdebi` and Synaptic say
  "command not found".
- **Switches dnf and rpm on** (Fedora's). `dnf install` needs sudo, like apt did.
- **Merges Fedora into this system.** Anything installed with dnf, or from GNOME Software, works as a normal command
  and shows up in your app menu. Fedora programs run **as you**, with your home folder, screen, sound and session
  (bubblewrap). Only installing needs root.
- **GNOME Software becomes Fedora's.** Fedora's own system bus (`fedbuntu-bus.service`) runs dnf5's daemon and
  PackageKit, so GNOME Software offers Fedora software and installs it with dnf. This system's admins (the sudo group)
  can install without a password prompt.
- **Tells every app it's Fedora**: `/etc/os-release`, `lsb_release`, `/etc/fedora-release`, `/etc/redhat-release`,
  `/etc/system-release` and `/etc/issue`. The originals are kept.

```bash
fedbuntu status
```

```bash
sudo fedbuntu off
```

`off` puts every file back as it was: apt, dpkg, the system's name, the menus. Fedora stays on disk for next time.
`sudo fedbuntu purge` deletes it as well.

Other commands: `fedbuntu shell` (a shell on the Fedora side), `fedbuntu run CMD` (one Fedora program),
`sudo fedbuntu bus start|stop`, `sudo fedbuntu sync`.

## Good to know

- While it's on, Debian/Ubuntu gets **no updates** (apt is off). Turn it off now and then to update, or don't
  leave it on for long on a machine you rely on.
- To remove the package: `sudo fedbuntu off` first (dpkg is off while Fedbuntu is on), then
  `sudo apt remove fedbuntu`. `sudo apt purge fedbuntu` also deletes the downloaded Fedora.
- The kernel stays yours. Drivers, the login screen and the desktop itself are still Debian/Ubuntu's: Fedbuntu
  changes where software comes from, and what the system says it is.
- Fedora is never mounted onto your system for good. Every way in uses private mounts that vanish when the program
  ends, so deleting Fedora can never reach into your home folder.
- Needs: bubblewrap with unprivileged user namespaces (the default on Debian and Ubuntu).

## Build

```bash
sh tools/fedbuntu/build.sh
```
