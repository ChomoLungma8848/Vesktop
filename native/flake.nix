{
  description = "finch — native Rust / Wayland-first Discord client (Plan B)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };

        # Pin the toolchain to match rust-toolchain.toml so `nix develop`,
        # rustup users, and CI all build with the same compiler.
        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

        # GTK4 + libadwaita stack (needed once Phase 3 enables the `ui` crate's
        # `gtk` feature). Present in the shell from day one so the jump to UI
        # work needs no environment changes.
        guiDeps = with pkgs; [
          gtk4
          libadwaita
          glib
          gdk-pixbuf
          graphene
          cairo
          pango
          harfbuzz
        ];

        nativeDeps = with pkgs; [
          pkg-config
          wrapGAppsHook4
        ];

        buildDeps = with pkgs; [
          openssl
          sqlite
          wayland
          libxkbcommon
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          packages =
            [
              rustToolchain
              pkgs.cargo-watch
              pkgs.cargo-nextest
            ]
            ++ nativeDeps
            ++ guiDeps
            ++ buildDeps;

          # rustls is used for TLS, so OpenSSL isn't strictly required by the
          # current deps — kept available for tooling.
          shellHook = ''
            echo "finch dev shell — rustc $(rustc --version)"
            echo "  cargo run -p finch-app --bin finch-poc   # Phase 1 PoC"
          '';
        };
      }
    );
}
