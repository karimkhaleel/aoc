{
  description = "Advent of Code development shell";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rust-analyzer
            rustfmt
            python3
            pyright
            ruff
            shellcheck
            shfmt
            zsh
          ];
          shellHook = ''
            if [[ $- == *i* && -z "''${ZSH_VERSION:-}" ]]; then
              export SHELL=${pkgs.zsh}/bin/zsh
              exec "$SHELL" -i
            fi
          '';
        };
      });
    };
}
