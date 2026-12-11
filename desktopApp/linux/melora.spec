Name:           melora
Version:        @VERSION@
Release:        1
Summary:        Local music library and player
License:        GPL-3.0-only
URL:            https://github.com/fujii00/melora
BuildArch:      x86_64
Requires:       gtk3, webkit2gtk4.1, libayatana-appindicator-gtk3, alsa-lib, dbus-libs

%description
Melora is a local music library and player.

%install
install -D -m 0755 %{_sourcedir}/melora %{buildroot}/usr/lib/melora/melora
install -D -m 0644 /dev/null %{buildroot}/usr/lib/melora/rpm.txt
install -D -m 0644 %{_sourcedir}/melora.desktop %{buildroot}/usr/share/applications/melora.desktop
install -D -m 0644 %{_sourcedir}/melora.png %{buildroot}/usr/share/icons/hicolor/256x256/apps/melora.png
install -D -m 0644 %{_sourcedir}/LICENSE %{buildroot}/usr/share/doc/melora/LICENSE
install -D -m 0644 %{_sourcedir}/THIRD_PARTY.md %{buildroot}/usr/share/doc/melora/THIRD_PARTY.md
mkdir -p %{buildroot}/usr/bin
ln -s /usr/lib/melora/melora %{buildroot}/usr/bin/melora

%files
/usr/bin/melora
/usr/lib/melora/melora
/usr/lib/melora/rpm.txt
/usr/share/applications/melora.desktop
/usr/share/icons/hicolor/256x256/apps/melora.png
%license /usr/share/doc/melora/LICENSE
/usr/share/doc/melora/THIRD_PARTY.md
