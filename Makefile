# ARA 552 — Padarias & Confeitarias
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara552 demo

serve: build
	./bin/ara552 serve

grafico: build
	./bin/ara552 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara552 demo > /dev/null
	./bin/ara552 analisar exemplo/padaria.json > /dev/null
	./bin/ara552 grafico /tmp/grafico-552.svg
	diff assets/grafico.svg /tmp/grafico-552.svg

clean:
	cargo clean
