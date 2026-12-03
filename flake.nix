{
  description = "report-editor — 高専レポート用 GUI エディタ (Rust + egui)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };

        # GUI 実行に必要な共有ライブラリ。Linux は Wayland/X11 の両対応。
        runtimeLibs = with pkgs; [
          libxkbcommon
          wayland
          libGL
          vulkan-loader
          libX11
          libXcursor
          libXrandr
          libXi
          libxcb
          fontconfig
          freetype
        ];

        cjkFonts = with pkgs; [
          noto-fonts-cjk-sans
          noto-fonts-cjk-serif
          biz-ud-gothic
        ];

        nativeDeps = with pkgs; [
          openssl
          pkg-config
          cmake
        ] ++ runtimeLibs;
      in
      {
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "report-editor";
          version = "0.1.0";

          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;

          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper pkgs.cmake ];
          buildInputs = nativeDeps ++ cjkFonts;

          # 同梱フォントをバイナリの隣に置き、Typst から読めるようにする。
          postInstall = ''
            mkdir -p "$out/bin/fonts"
            cp assets/fonts/*.ttf "$out/bin/fonts/"
            wrapProgram "$out/bin/report-editor" \
              --prefix LD_LIBRARY_PATH : "${pkgs.lib.makeLibraryPath runtimeLibs}" \
              --set-default REPORT_EDITOR_FONT_DIR "$out/bin/fonts"
          '';

          meta.mainProgram = "report-editor";
        };

        # Windows (x86_64) 版。WebView も外部 PDF も不要で、単体 exe になる。
        packages.windows = (import nixpkgs {
          inherit system;
          crossSystem = {
            config = "x86_64-w64-mingw32";
            libc = "msvcrt";
          };
        }).rustPlatform.buildRustPackage {
          pname = "report-editor-windows";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          doCheck = false;
          postInstall = ''
            mkdir -p "$out/bin/fonts"
            cp assets/fonts/*.ttf "$out/bin/fonts/"
          '';
        };

        devShells.default = pkgs.mkShell {
          packages = [ pkgs.cargo pkgs.rustc pkgs.rustfmt pkgs.clippy ]
            ++ nativeDeps ++ cjkFonts ++ [ pkgs.xvfb-run ];

          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
          shellHook = ''
            echo "report-editor dev shell (Rust + egui + Typst)"
            echo "  cargo run --release"
          '';
        };
      });
}
