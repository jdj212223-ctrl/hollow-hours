# Hollow Hours as an .rpm for Fedora / Red Hat / Rocky / AlmaLinux.
# Packs the ready-made Linux build (made on Ubuntu 22.04; needs glibc 2.34+, so RHEL 9 and up) into /opt/hollow-hours.
# Built by linux/build-rpm.sh: rpmbuild -bb --define "ver 6.1.N" --define "src <unpacked tar.gz folder>".
%global debug_package %{nil}
%global __strip /bin/true
%global _build_id_links none

Name:           hollow-hours
Version:        %{ver}
Release:        1
Summary:        A small horror game where the characters are real AIs
License:        MIT
URL:            https://github.com/jdj212223-ctrl/hollow-hours
# Libraries the game opens while running (graphics, window, input); rpm finds the rest (sound, controllers) itself.
Requires:       mesa-libGL
Requires:       mesa-dri-drivers
Requires:       libX11
Requires:       libXi
Requires:       libxkbcommon
Requires:       alsa-lib
Recommends:     espeak-ng

%description
Hollow Hours: a small horror game where the characters are real AIs.
Updates come through dnf with each new release.

%install
mkdir -p %{buildroot}/opt/hollow-hours %{buildroot}%{_bindir} %{buildroot}%{_datadir}/applications %{buildroot}%{_datadir}/icons/hicolor/256x256/apps
install -m 755 %{src}/hollow-hours %{src}/hh-mcp %{buildroot}/opt/hollow-hours/
install -m 644 %{src}/README.txt %{buildroot}/opt/hollow-hours/
install -m 644 %{src}/hollow-hours.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/io.github.jdj212223_ctrl.HollowHours.png
cat > %{buildroot}%{_bindir}/hollow-hours <<'SH'
#!/bin/sh
cd /opt/hollow-hours && exec ./hollow-hours "$@"
SH
chmod 755 %{buildroot}%{_bindir}/hollow-hours
cat > %{buildroot}%{_datadir}/applications/io.github.jdj212223_ctrl.HollowHours.desktop <<'DT'
[Desktop Entry]
Type=Application
Name=Hollow Hours
Comment=A small horror game where the characters are real AIs
Exec=hollow-hours
Icon=io.github.jdj212223_ctrl.HollowHours
StartupWMClass=io.github.jdj212223_ctrl.HollowHours
Terminal=false
Categories=Game;
DT

%files
/opt/hollow-hours
%{_bindir}/hollow-hours
%{_datadir}/applications/io.github.jdj212223_ctrl.HollowHours.desktop
%{_datadir}/icons/hicolor/256x256/apps/io.github.jdj212223_ctrl.HollowHours.png
