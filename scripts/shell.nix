{
  pkgs ? import <nixpkgs> { },
}:
pkgs.callPackage (
  {
    mkShellNoCC,
  }:
  mkShellNoCC {
    buildInputs = with pkgs; [
      imagemagick
    ];
  }
) { }
