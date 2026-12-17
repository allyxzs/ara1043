# ARA 1043 — Wind Energy Guardian
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1043 demo

serve: build
	./bin/ara1043 serve

grafico: build
	./bin/ara1043 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara1043 avaliar exemplo/condicoes.json
	./bin/ara1043 grafico /tmp/grafico-1043.svg
	diff assets/grafico.svg /tmp/grafico-1043.svg

clean:
	cargo clean
