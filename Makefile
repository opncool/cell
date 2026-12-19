.PHONY: setup ensure-bin build-examples test verify dev pack

CELL := ./bin/cell
HELLO_MANIFEST := examples/hello/Cargo.toml
FANOUT_MANIFEST := examples/fanout/Cargo.toml
CITY_GUIDE_MANIFEST := examples/city-guide/Cargo.toml
FOLIO_MANIFEST := examples/folio/Cargo.toml
TEAM_DOCS_MANIFEST := examples/team-docs/Cargo.toml
PROJECT ?= examples/hello
PACKAGE ?= .local/cell.tar.gz

setup: ensure-bin
	rustup component add rustfmt clippy
	rustup target add wasm32-wasip2

ensure-bin:
	$(CELL) --ensure

build-examples:
	cargo build --manifest-path $(HELLO_MANIFEST) --target wasm32-wasip2 --release
	cargo build --manifest-path $(FANOUT_MANIFEST) --target wasm32-wasip2 --release
	cargo build --manifest-path $(CITY_GUIDE_MANIFEST) --target wasm32-wasip2 --release
	cargo build --manifest-path $(FOLIO_MANIFEST) --target wasm32-wasip2 --release
	cargo build --manifest-path $(TEAM_DOCS_MANIFEST) --target wasm32-wasip2 --release

test:
	cargo test --manifest-path crates/cell-sdk/Cargo.toml
	cargo test --manifest-path $(HELLO_MANIFEST)
	cargo test --manifest-path $(FANOUT_MANIFEST)
	cargo test --manifest-path $(CITY_GUIDE_MANIFEST)
	cargo test --manifest-path $(FOLIO_MANIFEST)
	cargo test --manifest-path $(TEAM_DOCS_MANIFEST)
	node --test crates/cell-sdk/js/identity.test.mjs examples/team-docs/*.test.mjs

verify: build-examples test
	python3 scripts/dev/sync-developer-docs.py --check
	cargo fmt --manifest-path crates/cell-sdk/Cargo.toml -- --check
	cargo fmt --manifest-path $(HELLO_MANIFEST) -- --check
	cargo fmt --manifest-path $(FANOUT_MANIFEST) -- --check
	cargo fmt --manifest-path $(CITY_GUIDE_MANIFEST) -- --check
	cargo fmt --manifest-path $(FOLIO_MANIFEST) -- --check
	cargo fmt --manifest-path $(TEAM_DOCS_MANIFEST) -- --check
	cargo clippy --manifest-path $(HELLO_MANIFEST) --target wasm32-wasip2 --all-targets -- -D warnings
	cargo clippy --manifest-path $(FANOUT_MANIFEST) --target wasm32-wasip2 --all-targets -- -D warnings
	cargo clippy --manifest-path $(CITY_GUIDE_MANIFEST) --target wasm32-wasip2 --all-targets -- -D warnings
	cargo clippy --manifest-path $(FOLIO_MANIFEST) --target wasm32-wasip2 --all-targets -- -D warnings
	cargo clippy --manifest-path $(TEAM_DOCS_MANIFEST) --target wasm32-wasip2 --all-targets -- -D warnings

dev: ensure-bin
	$(CELL) dev --manifest-dir "$(PROJECT)"

pack: ensure-bin
	$(CELL) pack --manifest-dir "$(PROJECT)" --output "$(PACKAGE)"
