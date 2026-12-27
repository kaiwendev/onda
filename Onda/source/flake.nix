{
  description = "Onda — independent native Spotify client";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      pkgsFor = system: nixpkgs.legacyPackages.${system};
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;

      ondaFor = system:
        let
          pkgs = pkgsFor system;
          inherit (pkgs) lib;
          runtimeLibs = with pkgs; [
            alsa-lib
            fontconfig
            freetype
            libGL
            libX11
            libXcursor
            libXi
            libXinerama
            libXrandr
            libxkbcommon
            openssl
            vulkan-loader
            wayland
            zlib
            zstd
          ];
        in
        pkgs.rustPlatform.buildRustPackage {
          pname = "onda";
          inherit version;
          src = self;

          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "--workspace" ];
          doCheck = false;
          # The build has no repository to ask.
          env.ONDA_COMMIT = self.shortRev or self.dirtyShortRev or "";

          nativeBuildInputs = with pkgs; [
            pkg-config
            makeWrapper
          ];
          buildInputs = with pkgs; [
            alsa-lib
            fontconfig
            freetype
            libGL
            libX11
            libxkbcommon
            openssl
            vulkan-loader
            wayland
            zlib
            zstd
          ];

          postInstall = ''
            install -Dm644 assets/onda_logo.png \
              $out/share/icons/hicolor/512x512/apps/app.onda.Onda.png
            install -Dm644 packaging/linux/app.onda.Onda.desktop \
              $out/share/applications/app.onda.Onda.desktop
            install -Dm644 packaging/linux/app.onda.Onda.metainfo.xml \
              $out/share/metainfo/app.onda.Onda.metainfo.xml

            wrapProgram $out/bin/Onda \
              --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath runtimeLibs}
          '';

          meta = with lib; {
            description = "Independent native Spotify client with a Liquid Glass UI";
            homepage = "https://github.com/kaiwendev/onda";
            license = with licenses; [ mit cc-by-nc-sa-40 ];
            platforms = platforms.linux;
            mainProgram = "Onda";
          };
        };
    in
    {
      packages = forAllSystems (system:
        let onda = ondaFor system;
        in {
          default = onda;
          inherit onda;
        });

      apps = forAllSystems (system:
        let onda = ondaFor system;
        in {
          default = {
            type = "app";
            program = "${onda}/bin/Onda";
          };
        });

      devShells = forAllSystems (system:
        let
          pkgs = pkgsFor system;
          onda = ondaFor system;
        in {
          default = pkgs.mkShell {
            inputsFrom = [ onda ];
          };
        });

      overlays.default = final: prev: {
        onda = ondaFor final.stdenv.hostPlatform.system;
      };
    };
}
