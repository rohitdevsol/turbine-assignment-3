.PHONY: run-spl run-nft test fmt check clean

run-spl:
	cargo run --bin spl

run-nft:
	cargo run --bin nft

test:
	cargo test -- --nocapture

fmt:
	cargo fmt

check:
	cargo check

clean:
	cargo clean