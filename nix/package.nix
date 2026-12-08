{ lib
, rustPlatform
, makeWrapper
, libGL
, xorg
, libxkbcommon
, wayland
}:

rustPlatform.buildRustPackage {
  pname = "ascii-meer";
  version = "0.13.0";

  src = lib.cleanSource ./..;
  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [ makeWrapper ];

  # macroquad lädt OpenGL/X11/Wayland zur Laufzeit per dlopen -> Bibliothekspfad mitgeben
  postInstall = ''
    install -Dm644 packaging/ascii-meer.desktop $out/share/applications/ascii-meer.desktop
    install -Dm644 packaging/ascii-meer.png $out/share/icons/hicolor/256x256/apps/ascii-meer.png
    wrapProgram $out/bin/ascii-meer \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath [ libGL xorg.libX11 xorg.libXi libxkbcommon wayland ]}
  '';

  meta = {
    description = "Leuchtendes ASCII-Meer mit Strand, Tag/Nacht und Tiefsee";
    mainProgram = "ascii-meer";
    platforms = lib.platforms.linux;
  };
}
