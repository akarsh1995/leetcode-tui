{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  openssl,
  oniguruma,
  glib,
  gtk3,
  libsoup_3,
  webkitgtk_4_1,
}:

let
  cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
in
rustPlatform.buildRustPackage {
  pname = "leetui";
  inherit (cargoToml.workspace.package) version;

  src = lib.cleanSource ./.;

  cargoLock = {
    lockFile = ./Cargo.lock;
  };

  nativeBuildInputs = [ pkg-config ];

  buildInputs = [
    openssl
    oniguruma
  ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [
    glib
    gtk3
    libsoup_3
    webkitgtk_4_1
  ];

  meta = with lib; {
    description = cargoToml.workspace.package.description;
    homepage = cargoToml.workspace.package.homepage;
    license = licenses.mit;
    mainProgram = "leetui";
  };
}
