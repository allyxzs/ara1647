.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1647 demo
serve: build
	./bin/ara1647 serve
grafico: build
	./bin/ara1647 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1647 grafico /tmp/ara1647-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1647-grafico-check.svg
	./bin/ara1647 demo > /dev/null
	./bin/ara1647 analyze exemplo/sensores.json > /dev/null
clean:
	cargo clean
