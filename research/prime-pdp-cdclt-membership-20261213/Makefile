PANDOC ?= pandoc
DOT ?= dot

.PHONY: all check clean audit
RUNGS := $(addprefix results/development-s,2.json 3.json 4.json 5.json 6.json)

all: evidence-flow.svg evidence-flow.pdf report.pdf

evidence-flow.svg: evidence-flow.dot
	$(DOT) -Tsvg $< -o $@

evidence-flow.pdf: evidence-flow.dot
	$(DOT) -Tpdf $< -o $@

report.pdf: report.md evidence-flow.pdf
	$(PANDOC) report.md --from gfm --pdf-engine=xelatex \
		-V geometry:margin=18mm -V fontsize=10pt -V colorlinks=true \
		-o $@

audit:
	cd results && sha256sum -c SHA256SUMS
	jq -s -f audit-development.jq $(RUNGS) | jq -es --slurpfile ref results/development-audit.json '. == $$ref'
	jq -s --arg metric online -f audit-development.jq $(RUNGS) | jq -es --slurpfile ref results/development-online.json '. == $$ref'
	jq -es -f pair-counts.jq $(RUNGS)

check: all audit
	pdfinfo report.pdf >/dev/null
	test "$$(pdfinfo report.pdf | awk '/^Pages:/ {print $$2}')" -ge 1

clean:
	rm -f evidence-flow.svg evidence-flow.pdf report.pdf
