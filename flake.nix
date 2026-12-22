{
  description = "pulse: a calm system monitor with a window and a terminal front end";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      # winit and wgpu dlopen these at runtime, so they are not link inputs.
      runtimeLibs = pkgs: with pkgs; [
        wayland libxkbcommon vulkan-loader libGL
        libx11 libxcursor libxi libxrandr
      ];

      mkPackage = pkgs: { pname, cargoFlags ? [ ], wrap }:
        pkgs.rustPlatform.buildRustPackage {
          inherit pname;
          version = "0.1.0";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "pulse" ] ++ cargoFlags;
          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper ];
          # The suite needs a live /proc and cgroup tree, ptys and a software Vulkan adapter, and compiling it
          # in the sandbox is what overloads a builder. CI runs it from the dev shell (.github/workflows/nix.yml).
          doCheck = false;
          # The terminal-only build links no window code, so it needs no wrapper.
          postFixup = pkgs.lib.optionalString wrap ''
            wrapProgram $out/bin/pulse \
              --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath (runtimeLibs pkgs)}
          '';
          meta.mainProgram = "pulse";
        };
    in
    {
      packages = forAll (pkgs: rec {
        pulse = mkPackage pkgs { pname = "pulse"; wrap = true; };
        pulse-tui = mkPackage pkgs {
          pname = "pulse-tui";
          cargoFlags = [ "--no-default-features" "--features" "tui" ];
          wrap = false;
        };
        # `pulse explain` is not in the default build. Enable it with: nix build .#pulse-explain
        # (it adds only the pulse-explain crate; no network crate, checked by crates/pulse-explain/tests/ct007.rs).
        pulse-explain = mkPackage pkgs {
          pname = "pulse-explain";
          cargoFlags = [ "--features" "explain" ];
          wrap = true;
        };
        default = pulse;
      });

      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            rustc cargo clippy rustfmt pkg-config
            vulkan-tools mesa
          ] ++ runtimeLibs pkgs;
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (runtimeLibs pkgs);
          # lavapipe only for headless GPU tests; real runs use the host driver.
          PULSE_LAVAPIPE_ICD = "${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.x86_64.json";
        };
      });
    };
}
