# you may be asking: why have this if you already have flake.nix?
# well, to test building seabun in a PURE environment (recommended;
# no inherited PATH), as `nix develop` doesn't support it
# 
# to do that run `nix-shell --pure (/path/to/this/)shell.nix`
# or simply run `nix-shell --pure` in this project's root folder
# 
# to use this shell in IMPURE mode, omit the "--pure" flag

let
  nixpkgs = fetchTarball {
    url = "https://channels.nixos.org/nixos-26.05/nixexprs.tar.zst";
  };
  system = builtins.currentSystem;
  
  pkgs = import nixpkgs { inherit system; };
  
  llvm21 = pkgs.llvmPackages_21;
in
pkgs.mkShell {
  name = "seabun-dev-shell";
  
  packages = with pkgs; [
    #qemu # for testing other architectures
    libtinfo
    just
    
    # rust components
    cargo
    rustc
    rustfmt
    rust-analyzer
    clippy
    
    # LLVM stuff
    llvm21.lld
    llvm21.libllvm
    llvm21.llvm
  ];
  
  shellHook = ''
    echo '* run "just clippy" to see if there are any errors'
    echo '* run "just clippy-full" to get a full diagnostic'
    echo '* run "just -l" to list all available recipes'
  '';
}

