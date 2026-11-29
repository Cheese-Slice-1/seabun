# report errors only
clippy:
    cargo clippy -- -A warnings

# report errors and warnings
clippy-full:
    cargo clippy

check:
    cargo check

run file="ideas/parsed.cbun":
    cargo run -- {{file}}

clean:
    cargo clean

