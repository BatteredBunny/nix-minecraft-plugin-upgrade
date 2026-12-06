{
  lib,
  rustPlatform,
  installShellFiles,
  stdenv,
  pkg-config,
  aws-lc,
}:
let
  cargoToml = lib.importTOML ./Cargo.toml;
in
rustPlatform.buildRustPackage {
  pname = cargoToml.package.name;
  inherit (cargoToml.package) version;

  cargoLock.lockFile = ./Cargo.lock;

  src = ./.;

  nativeBuildInputs = [
    pkg-config
    installShellFiles
  ];

  buildInputs = [ aws-lc ];

  postInstall = lib.optionalString (stdenv.buildPlatform.canExecute stdenv.hostPlatform) ''
    installShellCompletion --cmd nix-minecraft-plugin-upgrade \
      --bash <($out/bin/nix-minecraft-plugin-upgrade completions bash) \
      --fish <($out/bin/nix-minecraft-plugin-upgrade completions fish) \
      --zsh <($out/bin/nix-minecraft-plugin-upgrade completions zsh)
  '';

  meta = {
    inherit (cargoToml.package) description;
    homepage = cargoToml.package.repository;
    license = lib.licenses.gpl3Only;
    mainProgram = "nix-minecraft-plugin-upgrade";
    platforms = lib.platforms.all;
  };
}
