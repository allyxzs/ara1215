.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1215 demo
serve: build
	./bin/ara1215 serve
grafico: build
	./bin/ara1215 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1215 grafico /tmp/ara1215-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1215-grafico-check.svg
	./bin/ara1215 demo > /dev/null
	./bin/ara1215 demo --json > /dev/null
	./bin/ara1215 manage exemplo/remessas.json > /dev/null
clean:
	cargo clean
