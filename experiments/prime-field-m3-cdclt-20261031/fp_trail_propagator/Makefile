CXX ?= c++
CADICAL ?= $(HOME)/opt/cadical-rel-3.0.1
CXXFLAGS ?= -O2 -std=c++20 -Wall -Wextra -Werror

.PHONY: all check check-sanitize clean

all:
	python3 build_binaries.py

check: all
	python3 run_verification.py

check-sanitize:
	$(CXX) -O1 -g -std=c++20 -Wall -Wextra -Werror \
		-fsanitize=address,undefined -fno-omit-frame-pointer \
		-I$(CADICAL)/src -I. fp_trail_solver.cpp \
		$(CADICAL)/build/libcadical.a -pthread -o fp_trail_solver_sanitize
	./run_verification.py --solver-bin ./fp_trail_solver_sanitize \
		--out verification_receipt_sanitize.json

clean:
	rm -f fp_trail_solver fp_trail_solver_sanitize
