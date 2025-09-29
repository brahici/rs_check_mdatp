BIN=rs_check_mdatp
CFG=check_mdatp.toml
TARGET?=/usr/local/bin
INSTALL=${TARGET}/${BIN}
CONFIGURATION=~/.config/${CFG}

all: tests ${BIN}

build:
	@cargo build

${BIN}:
	cargo build --release

${CONFIGURATION}:
	@install -v ${CFG} ${CONFIGURATION}

clean:
	@cargo clean

tests:
	@cargo test

run:
	@cargo run

install-cfg: ${CONFIGURATION}

install: ${BIN}
	@strip -s -v target/release/${BIN}
	@install -v target/release/${BIN} ${INSTALL}

install-all: install install-cfg
