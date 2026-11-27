{
  lib,
  stdenv,
  rustPlatform,
  cargo,
  rustc,
  cmake,
  pkg-config,
  kdePackages,
  fcitx5,
  libxkbcommon,
  oniguruma,
  aws-lc,
  src,
}: let
  manifest = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package;
in
  stdenv.mkDerivation {
    pname = "fcitx5-karukan";
    inherit src;
    inherit (manifest) version;
    cargoDeps = rustPlatform.fetchCargoVendor {
      inherit src;
      hash = "sha256-ZsO9FZ2GotgsoB9Nb9mSqZzGCIkfc3tX5XUWv5rqzFg=";
    };

    nativeBuildInputs = [
      cmake
      kdePackages.extra-cmake-modules
      pkg-config
      cargo
      rustc
      rustPlatform.cargoSetupHook
      rustPlatform.bindgenHook
    ];
    buildInputs = [fcitx5 libxkbcommon oniguruma aws-lc];

    cmakeDir = "../karukan-im/fcitx5/fcitx5-addon";
    cmakeFlags = [(lib.cmakeBool "KARUKAN_NATIVE" false)];
    preBuild = ''
      export CARGO_BUILD_JOBS="$NIX_BUILD_CORES"
      export CMAKE_BUILD_PARALLEL_LEVEL="$NIX_BUILD_CORES"
    '';
    env.KARUKAN_VERSION = manifest.version;

    meta = {
      description = "Japanese input method for Fcitx 5 with neural kana-kanji conversion";
      homepage = "https://github.com/togatoga/karukan";
      license = with lib.licenses; [mit asl20];
      platforms = lib.platforms.linux;
    };
  }
