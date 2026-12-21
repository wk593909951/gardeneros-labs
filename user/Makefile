TARGET := riscv64gc-unknown-none-elf
MODE := release
APP_DIR := src/bin
TARGET_DIR := target/$(TARGET)/$(MODE)
APPS := $(wildcard $(APP_DIR)/*.rs)
ELFS := $(patsubst $(APP_DIR)/%.rs,$(TARGET_DIR)/%,$(APPS))
BINS := $(patsubst $(APP_DIR)/%.rs,$(TARGET_DIR)/%.bin,$(APPS))
OBJCOPY := rust-objcopy --binary-architecture=riscv64

.PHONY: build elf binary clean

build: binary

elf: $(APPS)
	@cargo build --release

binary: elf
	@set -e; for elf in $(ELFS); do \
	    $(OBJCOPY) "$$elf" --strip-all -O binary "$$elf.bin"; \
	done
	@ls -lh $(BINS)

clean:
	cargo clean
