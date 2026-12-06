# dessen apps on XPUI (apps/xpui), with their screen and unit tests (tests/xpui).
#
#   make test     build every app, run its checks, every walk and the unit tests
#
# Three things come from outside this repository, each overridable:
#   - DESSEN (../dessen): a dessen checkout. Its runner, build/dessen, runs the
#     checks' scripted keys and taps and the peaks; `make` builds it there
#     (that needs dessen's toolchain: a C++ compiler, the FreeInk SDK, OpenSSL,
#     zlib). RUNNER=<binary> uses a runner you have instead.
#   - DESSEN_CLI (../dessen-cli, else ../dessen-tooling): the Dessen CLI,
#     whose `dsn test` runs the screen tests on the dessen runtime built into
#     it. DSN=<binary> uses a build of it instead.
#   - Rust 1.100.1 with the riscv32im target and llvm-tools (rustup reads
#     apps/xpui/rust-toolchain.toml). The apps fetch XPUI, its Dessen backend
#     and the dessen SDK from git; .cargo/local.toml.example builds them
#     against local checkouts.
DESSEN ?= ../dessen
RUNNER ?= $(DESSEN)/build/dessen
DESSEN_CLI ?= $(firstword $(wildcard ../dessen-cli ../dessen-tooling) ../dessen-cli)
DSN ?= $(DESSEN_CLI)/target/release/dsn

APPS = hello dice lightsout sudoku nook minimal home readstats
# LOCKED=--locked (CI) builds exactly the commits in the committed lockfiles,
# the ones the goldens were drawn with, and fails if a Cargo.toml changed
# without its lockfile.
LOCKED ?=
CARGO = cargo --quiet --color never
TARGET = riscv32im-unknown-none-elf
# llvm-objcopy, llvm-nm and llvm-size, from the apps' own toolchain.
LLVM_BIN := $(shell cd apps/xpui && echo "$$(rustc --print sysroot)/lib/rustlib/$$(rustc -vV | sed -n 's/^host: //p')/bin")
OBJCOPY = $(LLVM_BIN)/llvm-objcopy
export LLVM_BIN RUNNER

all: $(APPS:%=build/%_xpui.bin)

# The apps: one cargo build for the workspace, then each image cut out of its
# ELF. A release build must fit 64 KB: the link fails past it.
OUT = build/xpui/$(TARGET)/release
cargo-build:
	cd apps/xpui && $(CARGO) build $(LOCKED) --release --target-dir ../../build/xpui
	@if [ -f .cargo/local.toml ]; then echo "note: .cargo/local.toml is in place, so the lockfiles now name local paths: do not commit them (.cargo/local.toml.example says how to undo it)"; fi

$(APPS:%=build/%_xpui.bin): build/%_xpui.bin: cargo-build
	$(OBJCOPY) -O binary $(OUT)/$*_xpui $@

# The test builds of the same apps (build/inspect/): every XPUI component and
# what an app draws itself reports what it is (`kit/inspect`, and an app's own
# `inspect`, as nook's), dsn_describe, so the scenarios' checks can name it.
# They draw the same pictures; shipped images carry none of it. A test build
# may pass 64 KB: it runs on the desktop, which gives an app 1 MB, and never on
# a device. A second APP_MEM after the one in .cargo/config.toml wins.
INSPECT_OUT = build/xpui-inspect/$(TARGET)/release
INSPECT_MEM = --config 'target.$(TARGET).rustflags=["-C","link-arg=--defsym=APP_MEM=131072"]'
cargo-inspect:
	cd apps/xpui && $(CARGO) build $(LOCKED) --release --features kit/inspect,nook_xpui/inspect $(INSPECT_MEM) --target-dir ../../build/xpui-inspect

INSPECT_BINS = $(APPS:%=build/inspect/%_xpui.bin)
$(INSPECT_BINS): build/inspect/%_xpui.bin: cargo-inspect
	@mkdir -p build/inspect
	$(OBJCOPY) -O binary $(INSPECT_OUT)/$*_xpui $@

# The runner: dessen's build/dessen, built in the dessen checkout unless
# RUNNER names one. Make there rebuilds only what changed.
runner:
	@if [ "$(RUNNER)" = "$(DESSEN)/build/dessen" ]; then \
	  test -f $(DESSEN)/Makefile || { echo "runner: no dessen checkout at $(DESSEN) (pass DESSEN=<path> or RUNNER=<binary>)"; exit 1; }; \
	  $(MAKE) --no-print-directory -C $(DESSEN) build/dessen >/dev/null; fi

# dsn, built in the Dessen CLI checkout unless DSN names one (it compiles the
# dessen runtime from the dessen checkout beside it). Cargo rebuilds only what
# changed.
dsn:
	@if [ "$(DSN)" = "$(DESSEN_CLI)/target/release/dsn" ]; then \
	  test -f $(DESSEN_CLI)/Cargo.toml || { echo "dsn: no Dessen CLI checkout at $(DESSEN_CLI) (pass DESSEN_CLI=<path> or DSN=<binary>)"; exit 1; }; \
	  DESSEN_DIR=$(abspath $(DESSEN)) $(CARGO) build --release $(LOCKED) --manifest-path $(DESSEN_CLI)/Cargo.toml; fi

# Every app on the runner with scripted keys and taps, and nook's board rules.
check: $(APPS:%=build/%_xpui.bin) runner
	printf b | $(RUNNER) build/hello_xpui.bin | grep -q 'Hello from xpui'
	printf ncb | $(RUNNER) build/lightsout_xpui.bin | grep -q 'Moves 1'
	printf cb | $(RUNNER) build/dice_xpui.bin | grep -q 'Last:  d20='
	printf ncb | $(RUNNER) build/sudoku_xpui.bin | grep -q 'cells left'
	@mkdir -p build
	rustc --edition 2024 --test apps/xpui/nook/src/board.rs -o build/nook_board_test && build/nook_board_test -q
	printf 't240,400;' | DESSEN_BOARD=touch DESSEN_MANIFEST=apps/nook_xpui.json $(RUNNER) build/nook_xpui.bin | grep -q '[01] of 7 plants'
	@# ? opens the help page; its back arrow returns to the game.
	printf 't448,32;t30,32;' | DESSEN_BOARD=touch DESSEN_SCREEN=480x800 $(RUNNER) build/nook_xpui.bin | awk '/How to Play/{h=1} h&&/ plants$$/{ok=1} END{exit !ok}'
	printf c | $(RUNNER) build/minimal_xpui.bin | grep -q 'launch reader /books/dune.epub'
	printf nnnc | $(RUNNER) build/minimal_xpui.bin | grep -q 'launch app /plugins/dice/app.bin'
	printf b | $(RUNNER) build/minimal_xpui.bin | grep -q 'Library'
	printf c | $(RUNNER) build/home_xpui.bin | grep -q 'launch reader /books/dune.epub'
	printf nc | $(RUNNER) build/home_xpui.bin | grep -q 'launch reader /books/hyperion.epub'
	printf nnc | $(RUNNER) build/home_xpui.bin | grep -q 'launch reader /books/neuromancer.epub'
	$(RUNNER) build/home_xpui.bin </dev/null | grep -q '37%'
	@# readstats: the cards from a generated session log (tools/readstats_fixture.py),
	@# the empty state, an import from CrossPoint Sync, and launching from the
	@# book card and an app icon.
	@fs=$$(mktemp -d); python3 tools/readstats_fixture.py $$fs; \
	  out=$$(printf nnnnnnnnnnbb | DESSEN_FS_ROOT=$$fs $(RUNNER) build/readstats_xpui.bin); rc=$$?; rm -rf $$fs; \
	  test $$rc -eq 0 || { echo "readstats: exit $$rc"; exit 1; }; \
	  for want in ' 30m$$' ' 45m$$' ' 2 days$$' ' 5h 45m$$' ' 32$$' ' 5h 30m$$' ' Dune$$' ' The "Left" Hand$$' ' 1\.6$$' ' Continue reading$$' ' Settings$$'; do \
	    echo "$$out" | grep -q -- "$$want" || { echo "readstats: missing '$$want'"; echo "$$out"; exit 1; }; done; \
	  empty=$$(mktemp -d); printf b | DESSEN_FS_ROOT=$$empty $(RUNNER) build/readstats_xpui.bin | grep -q 'No reading sessions yet'; rc=$$?; \
	  rm -rf $$empty; test $$rc -eq 0 || { echo "readstats: no empty state"; exit 1; }
	@# Import: an empty reader with a sync account downloads its history (fixture server: sync.test).
	@fs=$$(mktemp -d); net=$$(mktemp -d); api=$$net/sync.test/api/v1/stats/sessions; \
	  mkdir -p $$fs/.crosspoint $$api; \
	  printf '{"username":"reader","password_obf":"","serverUrl":"https://sync.test/"}' > $$fs/.crosspoint/koreader.json; \
	  tz=$$(python3 -c 'import time; print(-time.localtime().tm_gmtoff // 60)'); \
	  printf '{"path":"/api/v1/stats/sessions/export?export_token=t","sessions":32}' > "$$api/export-link?tz=$$tz"; \
	  python3 tools/readstats_fixture.py $$net; mv $$net/.crosspoint/reading_sessions.jsonl "$$api/export?export_token=t"; \
	  out=$$(printf 'csecret\nb' | DESSEN_FS_ROOT=$$fs DESSEN_NET_ROOT=$$net $(RUNNER) build/readstats_xpui.bin); \
	  test -s $$fs/.crosspoint/reading_sessions.jsonl; rc=$$?; rm -rf $$fs $$net; \
	  echo "$$out" | grep -q 'Import from CrossPoint Sync' && echo "$$out" | grep -q -- ' 5h 45m$$' && test $$rc -eq 0 \
	    || { echo "readstats: import failed"; echo "$$out"; exit 1; }
	printf c | $(RUNNER) build/readstats_xpui.bin | grep -q 'launch reader /books/dune.epub'
	printf nnc | $(RUNNER) build/readstats_xpui.bin | grep -q 'launch home 0'
	@echo "checks: PASS"

# The screen tests (tests/xpui/README.md): every walk in tests/xpui/*.scenarios
# at three screen sizes, drawn by dsn's dessen runtime with FreeInk's fonts and checked against
# the screen standards the app declares; at 480x800 also compared with its
# committed picture and element positions (1 px of tolerance), the other sizes'
# pictures left in build/screens/ for a look. After a deliberate change, look
# at build/screen-diffs/, then `make bless APP=<app>`. `make standards` lists
# what each app still breaks of the screen standards.
# APP=nook runs (or blesses) one app's walks only; SIZES=480x800 one size.
SCENARIOS = $(wildcard tests/xpui/*.scenarios)
# Each scenario file run against its app's test build: tests/xpui/nook.scenarios
# with build/inspect/nook_xpui.bin.
RUNS = $(foreach f,$(SCENARIOS),build/inspect/$(basename $(notdir $(f)))_xpui.bin $(f))
ONLY = $(if $(APP),--walk $(APP)_xpui)
ONLY += $(if $(SIZES),--sizes $(SIZES))
SCREEN_TEST = $(DSN) test --app .
screens: $(INSPECT_BINS) dsn
	@$(SCREEN_TEST) $(ONLY) $(RUNS)
bless: $(INSPECT_BINS) dsn
	@$(SCREEN_TEST) --update $(ONLY) $(RUNS)
standards: $(INSPECT_BINS) dsn
	@$(SCREEN_TEST) --standards $(RUNS)
# What the scenarios' checks name of what each screen reports (dsn_describe),
# per screen and per app (tests/xpui/README.md, "Checks").
coverage: $(INSPECT_BINS) dsn
	@$(SCREEN_TEST) --coverage $(ONLY) $(RUNS)

# The apps' pure logic, unit-tested on the host (tests/xpui/unit).
unit:
	cd tests/xpui/unit && $(CARGO) test $(LOCKED) --target-dir ../../../build/xpui-unit

# Rust style and lints (rustfmt.toml): `make fmt` formats both workspaces,
# `make lint` checks them and runs clippy, with no warnings (CI runs the same).
fmt:
	cd apps/xpui && cargo fmt
	cd tests/xpui/unit && cargo fmt

lint:
	cd apps/xpui && cargo fmt --check
	cd tests/xpui/unit && cargo fmt --check
	cd apps/xpui && cargo clippy --quiet --color never $(LOCKED) --release --target-dir ../../build/xpui -- -D warnings
	cd tests/xpui/unit && cargo clippy --quiet --color never $(LOCKED) --all-targets --target-dir ../../../build/xpui-unit -- -D warnings
	@echo "lint: PASS"

test: check screens unit
	@echo "dessen-apps: PASS"

# What each app costs in code, data and memory (flags any over 64 KB), and the
# heap and stack peaks its heap!/stack! are sized from.
sizes: $(APPS:%=build/%_xpui.bin)
	@tools/sizes.sh
peaks: $(APPS:%=build/%_xpui.bin) runner
	@tools/peaks.sh

# Plugin folders ready to copy into /plugins on the SD card.
sd: $(APPS:%=build/%_xpui.bin)
	@for a in $(APPS:%=%_xpui); do mkdir -p build/sd/plugins/$$a && cp build/$$a.bin build/sd/plugins/$$a/app.bin \
	  && cp apps/$$a.json build/sd/plugins/$$a/manifest.json; done; ls build/sd/plugins

clean:
	rm -rf build

.PHONY: all cargo-build cargo-inspect runner dsn check screens bless standards coverage unit fmt lint test sizes peaks sd clean
