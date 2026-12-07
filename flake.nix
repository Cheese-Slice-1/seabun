# ez pz method for the people who don't write the file
# just run `nix develop` inside the "seabun" folder and ignore the horrors of tis file

{
  description = "Seabun development shell/environment; everything included ( + micro)";
  
  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixos-26.11/nixexprs.tar.zst";
    flake-utils.url = "github:numtide/flake-utils";
  };
  
  outputs =
    { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (
    system:
      let
        pkgs = import nixpkgs { inherit system; };
        
        llvm21 = pkgs.llvmPackages_21;
      in
      {
        devShells.default = pkgs.mkShell {
          name = "seabun-dev-flake";
          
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
        };
      }
    );
}

