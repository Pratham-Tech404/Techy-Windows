%global debug_package %{nil}
%{!?rfver:%global rfver 1.3.0~beta.1}

Name:           files
Version:        %{rfver}
Release:        1%{?dist}
Summary:        A file manager that never waits on the disk
License:        MIT
URL:            https://github.com/gelenmedya/rustyfiles
Source0:        files
Source2:        files.desktop
Source5:        copyright

# The binaries are built beforehand for the machine that runs rpmbuild, so the package takes its architecture (issue 3943)
ExclusiveArch:  x86_64 aarch64
# Loaded at run time, so rpm does not find them by itself: the Vulkan loader and Wayland/EGL for drawing,
# and a font (with none at all the window cannot start). File and font() names work on Fedora and openSUSE.
Requires:       libvulkan.so.1()(64bit)
Requires:       libwayland-client.so.0()(64bit)
Requires:       libwayland-egl.so.1()(64bit)
Requires:       libEGL.so.1()(64bit)
Requires:       fontconfig
Requires:       font(dejavusans)
Recommends:     (mesa-vulkan-drivers or libvulkan_intel or libvulkan_radeon or libvulkan_lvp)
Recommends:     /usr/bin/gio
Recommends:     /usr/bin/xdg-open

%description
Files is a file manager that never waits on the disk: tabs, dual panes,
archives that open like folders and previews.
This package is the Linux port; Windows-only integrations are stubbed.

%prep
%build

%install
rm -rf %{buildroot}
install -d %{buildroot}%{_bindir}
install -m 0755 %{SOURCE0} %{buildroot}%{_bindir}/files
install -d %{buildroot}%{_datadir}/applications
install -m 0644 %{SOURCE2} %{buildroot}%{_datadir}/applications/files.desktop
install -d %{buildroot}%{_datadir}/doc/files
install -m 0644 %{SOURCE5} %{buildroot}%{_datadir}/doc/files/copyright

%files
%{_bindir}/files
%{_datadir}/applications/files.desktop
%{_datadir}/doc/rustyfiles/copyright

%changelog
* Tue Dec 15 2026 Moses Olabhele Esangbedo <mesangbedo@gmail.com> - 1.3.0~beta.1-1
- Initial Linux RPM package
