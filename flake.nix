{
  description = "gpui-starter flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    self,
    nixpkgs,
    flake-utils,
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        pkgs = nixpkgs.legacyPackages.${system};
      in {
        packages.default = let
          inherit ((pkgs.lib.importTOML ./Cargo.toml).package) name version description repository;
        in
          pkgs.rustPlatform.buildRustPackage {
            pname = name;
            inherit version;

            src = self;
            # why: the gpui workspace dep is a git source, so the builtin fetcher needs allowBuiltinFetchGit.
            cargoLock = {
              lockFile = ./Cargo.lock;
              allowBuiltinFetchGit = true;
            };

            meta = with pkgs.lib; {
              mainProgram = name;
              inherit description;
              homepage = repository;
              license = licenses.mit;
              platforms = platforms.linux;
            };

            nativeBuildInputs = with pkgs; [
              pkg-config
            ];

            buildInputs = with pkgs; [
              openssl
              libxkbcommon
              libxcb
              wayland
              freetype
              fontconfig
            ];

            # why: GPUI dlopens the Vulkan and Wayland loaders at runtime, so they must be on the RUNPATH.
            postFixup = with pkgs; ''
              patchelf --add-rpath ${vulkan-loader}/lib $out/bin/${name}
              patchelf --add-rpath ${wayland}/lib $out/bin/${name}
            '';
          };

        devShells.default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            cargo
            rustc
            rust-analyzer
            rustfmt
            clippy
            pkg-config
          ];

          buildInputs = with pkgs; [
            openssl
            libxkbcommon
            libxcb
            wayland
            freetype
            fontconfig
          ];

          env = {
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
              wayland
              libxkbcommon
              vulkan-loader
              libxcb
            ];
          };
        };
      }
    );
}
