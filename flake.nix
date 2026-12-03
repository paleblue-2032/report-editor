{
  "description": "report-editor — 高専レポート用 GUI エディタ (docx / PDF, 数式対応)",

  "inputs": {
    "nixpkgs.url": "github:NixOS/nixpkgs/nixos-26.05"
  },

  "outputs": { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
    in
    {
      # Linux ではブラウザで UI を開く開発モード。
      # Windows 向け exe は `nix develop -c ./build.sh windows` で作る。
      packages.${system}.default = pkgs.buildGoModule {
        pname = "report-editor";
        version = "0.1.0";

        src = ./.;
        subPackages = [ "cmd/report-editor" ];

        vendorHash = null;

        # Embed した web/* をそのまま同梱する。
        postInstall = ''
          mkdir -p $out/share/report-editor
        '';

        meta.mainProgram = "report-editor";
      };

      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          go
          gopls
          nodejs
          chromium
          libpng
        ];
        shellHook = ''
          echo "report-editor dev shell"
          echo "  ./build.sh          # Linux 用"
          echo "  ./build.sh windows  # Windows 用 exe"
          echo "  go test ./..."
        '';
      };
    };
}
