%global debug_package %{nil}
%{!?pkg_version: %define pkg_version 0.1.0}

Name:           purru
Version:        %{pkg_version}
Release:        1
Summary:        Cozy, ultra-lightweight 2D pixel-art desktop pet
License:        MIT
URL:            https://github.com/Joydeep2005Banik/Purru

Requires:       wayland-libs-client

%description
Purru is a cozy, ultra-lightweight 2D pixel-art desktop pet that lives along
the bottom edge of your screen without interrupting your work.

%install
rm -rf %{buildroot}
install -Dm755 %{_sourcedir}/purru %{buildroot}%{_bindir}/purru
install -Dm644 %{_sourcedir}/purru.desktop %{buildroot}%{_datadir}/applications/purru.desktop
install -Dm644 %{_sourcedir}/purru_64.png %{buildroot}%{_datadir}/icons/hicolor/64x64/apps/purru.png
install -Dm644 %{_sourcedir}/purru_128.png %{buildroot}%{_datadir}/icons/hicolor/128x128/apps/purru.png
install -Dm644 %{_sourcedir}/purru_256.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/purru.png

%files
%{_bindir}/purru
%{_datadir}/applications/purru.desktop
%{_datadir}/icons/hicolor/64x64/apps/purru.png
%{_datadir}/icons/hicolor/128x128/apps/purru.png
%{_datadir}/icons/hicolor/256x256/apps/purru.png

%changelog
* Sat Dec 12 2026 Purru Maintainers - 0.1.0-1
- Initial Phase 1 Linux release


