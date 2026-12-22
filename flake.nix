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

      mkPackage = pkgs: { pname, cargoFlags ? [ ], testFlags ? [ "--workspace" ], wrap }:
        pkgs.rustPlatform.buildRustPackage {
          inherit pname;
          version = "0.1.0";
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "pulse" ] ++ cargoFlags;
          cargoTestFlags = testFlags ++ [ "--no-fail-fast" ];
          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper ];
          # The live-readings test compares against `free`; coreutils and the shell are already in the sandbox.
          nativeCheckInputs = [ pkgs.procps ];
          # The first asserts that more than ten units were compared; the second needs a root-owned process
          # besides pid 1. The build sandbox has fewer cgroups and no such process. The third is a wall-clock budget
          # that fails on a busy builder.
          checkFlags = [
            "--skip" "live_unit_cpu_matches_cgroup_counters"
            "--skip" "pid_1_and_a_root_owned_process_are_refused_with_their_reasons"
            "--skip" "geometry_budget_300_samples_at_600_px"
          ];
          # The offscreen render tests need a software Vulkan adapter, as in the dev shell.
          preCheck = ''
            export LD_LIBRARY_PATH=${pkgs.lib.makeLibraryPath (runtimeLibs pkgs)}
            export VK_DRIVER_FILES=${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.${pkgs.stdenv.hostPlatform.parsed.cpu.name}.json
          '';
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
          # Do not compile the window stack just to run tests for a terminal-only package.
          testFlags = [ "-p" "pulse-core" "-p" "pulse-scene" "-p" "pulse-tui" ];
          wrap = false;
        };
        # `pulse explain` is not in the default build. Enable it with: nix build .#pulse-explain
        # (it adds only the pulse-explain crate; no network crate, checked by crates/pulse-explain/tests/ct007.rs).
        pulse-explain = mkPackage pkgs {
          pname = "pulse-explain";
          cargoFlags = [ "--features" "explain" ];
          testFlags = [ "--workspace" "--features" "pulse/explain" ];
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
