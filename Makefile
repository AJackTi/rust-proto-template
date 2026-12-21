.PHONY: check fmt fmt-check clippy test doc smoke bench audit deny lint-proto breaking spellcheck clean

check: fmt-check clippy test doc smoke

audit: deny lint-proto breaking spellcheck

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

clippy:
	cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
	cargo test --workspace --all-features

doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

smoke:
	bash scripts/smoke-test.sh

bench:
	cargo bench --bench roundtrip

deny:
	cargo deny check

lint-proto:
	buf lint

breaking:
	buf breaking --against '.git#branch=main'

spellcheck:
	typos

clean:
	cargo clean
