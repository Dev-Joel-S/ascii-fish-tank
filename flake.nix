{
  description = "ASCII Meer – leuchtendes ASCII-Meer (Rust + macroquad)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAll (pkgs: {
        default = pkgs.callPackage ./nix/package.nix { };
      });

      apps = forAll (pkgs: {
        default = {
          type = "app";
          program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.default}/bin/ascii-meer";
        };
      });

      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [ cargo rustc rust-analyzer ];
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [ libGL xorg.libX11 xorg.libXi libxkbcommon wayland ]);
        };
      });
    };
}
