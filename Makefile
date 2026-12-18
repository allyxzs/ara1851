.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1851 demo
serve: build
	./bin/ara1851 serve
grafico: build
	./bin/ara1851 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1851 grafico /tmp/ara1851-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1851-grafico-check.svg
	./bin/ara1851 demo > /dev/null
	./bin/ara1851 plan exemplo/segments.json > /dev/null
clean:
	cargo clean
