# Packs the staged files; rpm.sh passes `version` and `stage`.
Name:     oxicalc
Version:  %{version}
Release:  1
Summary:  Scientific and graphing calculator
License:  GPL-3.0-or-later
URL:      https://github.com/mateusrdp/oxicalc

# Loaded at run time, so rpm does not find them in the binary. Named by library
# because package names differ between distributions.
Requires: libEGL.so.1()(64bit)
Requires: libGL.so.1()(64bit)
Requires: libX11.so.6()(64bit)
Requires: libX11-xcb.so.1()(64bit)
Requires: libXcursor.so.1()(64bit)
Requires: libXi.so.6()(64bit)
Requires: libXrender.so.1()(64bit)
Requires: libwayland-client.so.0()(64bit)
Requires: libwayland-egl.so.1()(64bit)
Requires: libxkbcommon.so.0()(64bit)
Requires: libxkbcommon-x11.so.0()(64bit)

%description
OxiCalc is a native calculator inspired by the TI-84 series, with scientific,
statistics, finance, matrix and graph modes, an equation solver and polynomial
roots. Everything works from the keyboard and from the on-screen keypad.

%install
cp -r %{stage}/usr %{buildroot}

%files
/usr/bin/oxicalc
/usr/share/applications/*.desktop
/usr/share/icons/hicolor/scalable/apps/*.svg
/usr/share/metainfo/*.metainfo.xml
/usr/share/doc/oxicalc
