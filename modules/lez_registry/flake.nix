{
  description = "LEZ program registry: Core Module (contract-first Rust cdylib, ADR-14)";

  nixConfig = {
    extra-substituters = [ "https://cache.nix.logos.co/public" ];
    extra-trusted-public-keys = [ "public:l4HrXgL4nw246+LBh2SOJyhz64BoGegOYLheT/iIAPU=" ];
  };

  inputs = {
    logos-module-builder = {
      url = "github:logos-co/logos-module-builder/0.3.3";
      # LEZ v0.4.0-rc3 needs rustc 1.98.1. The overlay locked by builder 0.3.3 stops at 1.98.0.
      inputs.rust-overlay.follows = "rust-overlay";
    };
    rust-overlay = {
      url = "github:oxalica/rust-overlay/b2ccad3b67335d368eef49ec48b9c8166858e73d";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # Input name must equal the dependency name in metadata.json. The typed client is generated from it;
    # the .lgx of storage_module is installed into Basecamp on its own. STORAGE_MODULE_TAG in pins.conf.
    storage_module = {
      url = "github:logos-co/logos-storage-module/v3.0.2";
      inputs.logos-module-builder.follows = "logos-module-builder";
    };
    nixpkgs.follows = "logos-module-builder/nixpkgs";
  };

  outputs = inputs@{ logos-module-builder, nixpkgs, ... }:
    let
      lib = nixpkgs.lib;
      systems = [ "aarch64-darwin" "x86_64-darwin" "aarch64-linux" "x86_64-linux" ];
      # The builder copies only rust-lib/ into the crate build. Copy the crates that live outside it
      # into rust-lib/repo/ with their relative layout (ffi -> ../sdk -> ../program/registry_core)
      # and point the one path at the copy. Git keeps one copy.
      srcFor = system: nixpkgs.legacyPackages.${system}.runCommand "lez_registry-src" { } ''
        cp -r ${./.} $out
        chmod -R u+w $out
        mkdir -p $out/rust-lib/repo/program
        cp -r ${../../ffi} $out/rust-lib/repo/ffi
        cp -r ${../../sdk} $out/rust-lib/repo/sdk
        cp -r ${../../program/registry_core} $out/rust-lib/repo/program/registry_core
        # registry_sdk reads artifacts/image_id.txt and pins.conf at compile time (include_str!).
        mkdir -p $out/rust-lib/repo/artifacts
        cp ${../../artifacts/image_id.txt} $out/rust-lib/repo/artifacts/image_id.txt
        cp ${../../pins.conf} $out/rust-lib/repo/pins.conf
        chmod -R u+w $out
        substituteInPlace $out/rust-lib/Cargo.toml \
          --replace-fail '../../../ffi' 'repo/ffi' \
          --replace-fail '../../../sdk' 'repo/sdk' \
          --replace-fail '../../../program/registry_core' 'repo/program/registry_core'
        # Cargo adopts the copies as workspace members and would then vendor their dev-dependencies
        # (proptest, lee, ...). Drop those sections: the lock is cut from the stripped tree.
        for f in ffi sdk program/registry_core; do
          ${nixpkgs.legacyPackages.${system}.gawk}/bin/awk '/^\[dev-dependencies\]/{skip=1;next} /^\[/{skip=0} !skip' \
            $out/rust-lib/repo/$f/Cargo.toml > $out/rust-lib/repo/$f/Cargo.toml.new
          mv $out/rust-lib/repo/$f/Cargo.toml.new $out/rust-lib/repo/$f/Cargo.toml
        done
      '';
      # logos-blockchain-circuits 0.5.7 (the version in Cargo.lock): the release tarball of its own
      # circuits-nix-hashes.json, unpacked with the top folder removed.
      circuits = pkgs:
        let
          os = if pkgs.stdenv.isDarwin then "macos" else "linux";
          arch = if pkgs.stdenv.isAarch64 then "aarch64" else "x86_64";
          hashes = {
            aarch64-darwin = "sha256-daUohb87Oq1RNFf5Kf5IQs1Rs8RiJuFF8hoIWLuLSyU=";
            aarch64-linux = "sha256-Hqo+M52F10HdcDFMStRbfuZ8K6r2xV41FwgBFhw3LXs=";
            x86_64-linux = "sha256-kqDGrYENSGYxUYt7myR6K2b2avb4+N3OOBrLvf7cD38=";
          };
        in pkgs.runCommand "logos-blockchain-circuits-0.5.7" {
          src = pkgs.fetchurl {
            url = "https://github.com/logos-blockchain/logos-blockchain-circuits/releases/download/v0.5.7/logos-blockchain-circuits-v0.5.7-${os}-${arch}.tar.gz";
            sha256 = hashes.${pkgs.stdenv.hostPlatform.system} or (throw "no circuits hash for ${pkgs.stdenv.hostPlatform.system}");
          };
        } "mkdir -p $out && tar -xzf $src -C $out --strip-components=1";
      # rust-rapidsnark (rev e91187f8, RAPIDSNARK_VERSION 0.0.8): build.rs runs a download script unless
      # RAPIDSNARK_LIB_DIR names a folder with the static libs.
      rapidsnark = pkgs:
        let
          sys = pkgs.stdenv.hostPlatform.system;
          fork = "https://github.com/logos-blockchain/logos-blockchain-rust-rapidsnark/releases/download/rapidsnark-pic-v0.0.8";
          iden3 = "https://github.com/iden3/rapidsnark/releases/download/v0.0.8";
          asset = {
            x86_64-linux = { url = "${fork}/rapidsnark-linux-x86_64-pic-v0.0.8.zip"; hash = "sha256-88+TkECQYCKBN0WbYLRB+qi6TEhbjVfrpCqlSgm0DR8="; };
            aarch64-linux = { url = "${fork}/rapidsnark-linux-aarch64-pic-v0.0.8.zip"; hash = "sha256-kcSITwWZjEv9gadzYL7LiG+DVtEEFbQJuhd/LTyOxJU="; };
            aarch64-darwin = { url = "${iden3}/rapidsnark-macOS-arm64-v0.0.8.zip"; hash = "sha256-DmhMmMq7/HKsx+Iz4rdsKYBDEwqwMZALo+ZJePJvAJg="; };
            x86_64-darwin = { url = "${iden3}/rapidsnark-macOS-x86_64-v0.0.8.zip"; hash = "sha256-/GCXzzT5mkBeXkVQAGEF9OmJXXcYz4KoXNzjFvhSgNU="; };
          }.${sys};
        in pkgs.runCommand "rapidsnark-0.0.8" { src = pkgs.fetchzip asset; } "mkdir -p $out && cp $src/lib/* $out/";
      # lee (build_utils::include_artifacts) looks for a folder `artifacts` above its own crate. The Nix
      # vendor folder holds the crate alone, so this setup hook copies the folder from the same git
      # revision (v0.4.0-rc3, pins.conf) into the build directory, above the vendor folder.
      artifactsHook = pkgs:
        let
          repo = builtins.fetchGit {
            url = "https://github.com/logos-blockchain/logos-execution-zone.git";
            rev = "bafd07be0701398f9bc435f73ab05e9a7936c301";
            allRefs = true;
          };
        in pkgs.makeSetupHook { name = "lez-artifacts-hook"; } (pkgs.writeText "lez-artifacts-hook.sh" ''
          copyLezArtifacts() { cp -r ${repo}/artifacts "$NIX_BUILD_TOP/artifacts"; }
          postUnpackHooks+=(copyLezArtifacts)
        '');
      forSystem = system:
        let pkgs = nixpkgs.legacyPackages.${system}; in
        logos-module-builder.lib.mkLogosModule {
          src = srcFor system;
          configFile = ./metadata.json;
          flakeInputs = inputs;
          rustExtraNativeBuildInputs = [ (artifactsHook pkgs) ];
          # risc0-circuit-recursion 4.1.0 downloads nothing (build = false), so no RECURSION_SRC_PATH.
          rustEnv = { LBC_ROOT_DIR = circuits pkgs; RAPIDSNARK_LIB_DIR = rapidsnark pkgs; };
        };
      out = lib.genAttrs systems forSystem;
      per = name: lib.genAttrs systems (s: out.${s}.${name}.${s});
    in
    { packages = per "packages"; devShells = per "devShells"; configFor = per "configFor"; };
}
