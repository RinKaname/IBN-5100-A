# IBN-5100-A (Amadeus)

**IBN-5100-A** is a 16-bit fantasy PC written in Rust, inspired by the 1975 **IBM 5100 Portable Computer** and *Steins;Gate*. The **A** stands for **Amadeus**—the custom bare-metal operating system and interactive BASIC interpreter (**A-BASIC**) written in the machine's own assembly language.

## Overview

The project consists of three main parts inside [`hardware/`](hardware/):

1. **Hardware Emulator (`hardware`)** — A Rust emulator implementing a 16-bit Big-Endian CPU, memory bus, memory-mapped I/O, hardware timer interrupts, simulated tape controller, and a green-phosphor 64×16 text CRT window powered by `minifb`.
2. **Two-Pass Assembler (`assembler`)** — Assembles custom IBN-5100-A `.asm` source files with label resolution into raw `.bin` ROM images.
3. **A-BASIC / Amadeus OS (`amadeus_os.asm`)** — An interactive BASIC environment targeting the bare-metal CPU (variables, expressions, `PRINT`, `LET`, `INPUT`, `IF...THEN`, line-numbered programs, `LIST`, `RUN`, `GOTO`, `CLS`, and WIP `DIM` / `CSAVE` / `CLOAD` / `RND`).

## Hardware Specification

| Component | Details |
| :--- | :--- |
| **CPU** | Custom 16-bit Big-Endian processor (~1 MHz target, 16,600 cycles/frame @ 60 FPS) |
| **Registers** | 16 General-Purpose Registers (`R0`–`R15`), `PC`, `SP`, 8-bit `FLAGS` (`Z`, `C`, `S`, `O`) |
| **Address Space** | 64 KB (`0x0000`–`0xFFFF`) with a 32 KB bankable window |
| **Display** | 64×16 monochrome green text CRT (`512×128` native, 2× scaled, 8×8 bitmap font) |
| **Interrupts** | Maskable vectored interrupts (`EI` / `DI` / `IRET`), hardware timer on vector `0x0010` |
| **Storage** | Memory-mapped simulated magnetic tape drive |

### Memory Map

| Address Range | Size | Region |
| :--- | :--- | :--- |
| `0x0000`–`0x0FFF` | 4 KB | **Executive ROS (BIOS ROM)** (reset vector at `0x0000`, timer ISR at `0x0010`) |
| `0x1000`–`0x1FFF` | 4 KB | **Memory-Mapped I/O Registers** (16-bit Big-Endian aligned) |
| `0x2000`–`0x27FF` | 2 KB | **Video RAM (VRAM)** (`0x2000`–`0x23FF` active 64×16 character grid) |
| `0x2800`–`0x7FFF` | 22 KB | **Fixed RAM** (OS state, user RAM, hardware stack growing down from `SP = 0x7FFE`) |
| `0x8000`–`0xFFFF` | 32 KB | **Swappable Bank Window** (Banks `0x00`–`0x01`: 2×32 KB ROM; Banks `0x02`–`0x0F`: 448 KB RAM) |

### Memory-Mapped I/O (Rev 2.0 — 16-bit Big-Endian Aligned)

| Address | Register | Purpose |
| :--- | :--- | :--- |
| `0x1000`–`0x1001` | `IO_BANK_CONTROL` | Active 32 KB bank ID (`0x00`–`0x0F` in low byte `0x1001`) |
| `0x1002`–`0x1003` | `IO_KBD_STATUS` | Keyboard FIFO status (`1` = key ready, `0` = empty) |
| `0x1004`–`0x1005` | `IO_KBD_DATA` | Keyboard ASCII byte (reading low byte `0x1005` pops queue) |
| `0x1006`–`0x1007` | `IO_DISPLAY_CMD` | Display command (`0x01` = clear VRAM) |
| `0x1008`–`0x1009` | `IO_TIMER_CONTROL` | Hardware timer enable (`1` = on, `0` = off) |
| `0x100A`–`0x100B` | `IO_TIMER_DIVIDER` | 16-bit Big-Endian cycle divider per timer tick |
| `0x100C`–`0x100D` | `IO_BUZZER_CTRL` | Motherboard square-wave buzzer (`1` = 800 Hz alert, `80..4000` = Hz tone) |
| `0x1010`–`0x1017` | `IO_TAPE_*` | Tape status (`0x1010`), data (`0x1012`), command (`0x1014`), delay (`0x1016`) |

### Instruction Set (Rev 2.0)

- **Control & Interrupts (16-bit):** `NOP`, `HLT`, `RET`, `EI`, `DI`, `IRET`
- **Data & Stack:** `LDI Rd, Imm8`, `LDI16 Rd, Imm16`, `MOV`, `PUSH`, `POP`
- **ALU (16-bit):** `ADD`, `SUB`, `AND`, `OR`, `XOR`, `NOT`, `SHL`, `SHR`, `CMP`, `MUL`, `DIV`, `IDIV`, `MOD`, `IMOD`
- **Memory:** `LD`/`ST` (16-bit direct), `LDR`/`STR` (8-bit indirect), `LDW`/`STW` (16-bit indirect)
- **Control Flow (32-bit):** `JMP`, `CALL`, and conditional branches `JZ`/`JE`, `JNZ`/`JNE`, `JC`/`JULT`, `JNC`/`JUGE`, `JS`, `JNS`, `JO`, `JNO`, `JL`, `JLE`, `JG`, `JGE`
- **Assembler Directives:** `.ORG Addr16`, `.DB`, `.DW`, `.ASCIZ`, `.ALIGN`, hex/decimal/negative/character (`'A'`) literals, duplicate-label checking

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (Edition 2024)

### Run the Emulator

```bash
cd hardware

# Boot A-BASIC with Hamurabi on virtual tape
cargo run --bin hardware -- bios.bin --bank0 abasic.bin --tape games/hamurabi.tape

# Boot with a Bank 1 plug-in ROM (opens the Dual-ROS Boot Selector: [1] A-BASIC / [2] Bank 1)
cargo run --bin hardware -- bios.bin --bank0 abasic.bin --bank1 games/founder.bin
cargo run --bin hardware -- bios.bin --bank0 abasic.bin --bank1 games/snake.bin
cargo run --bin hardware -- bios.bin --bank0 abasic.bin --bank1 monitor.bin

# Or run the pure-Rust headless terminal and play Hamurabi from virtual tape!
cargo run --bin headless --no-default-features -- --tape games/hamurabi.tape
# Inside A-BASIC, type:  CLOAD   then   RUN

# Pack any plain-text .bas file into a virtual .tape cartridge
cargo run --bin make_tape --no-default-features -- games/hamurabi.bas games/hamurabi.tape

# Or run one of the small standalone test ROMs
cargo run --bin hardware -- hello.bin
cargo run --bin hardware -- timer_test.bin
```

### Assemble a Program

```bash
cd hardware
cargo run --bin assembler --no-default-features -- bios.asm bios.bin
cargo run --bin assembler --no-default-features -- amadeus_os.asm abasic.bin
```

### Build the WebAssembly / Browser Edition (itch.io)

```powershell
rustup target add wasm32-unknown-unknown
powershell -ExecutionPolicy Bypass -File web\build_itch.ps1

# Preview locally in your browser:
cd web\dist
python -m http.server 8000
```

### Run Unit Tests

```bash
cd hardware
cargo test --lib
```

## Project Layout

```text
IBN-5100-A/
├── README.md
├── LICENSE                                         # Apache 2.0
└── hardware/
    ├── Cargo.toml
    ├── cpu.md                                      # Rev 2.0 CPU & banking specification
    ├── A-BASIC.md                                  # A-BASIC user manual & changelog
    ├── bios.asm / bios.bin                         # 4 KB Executive ROS (BIOS & Dual-ROS menu)
    ├── amadeus_os.asm / abasic.bin                 # A-BASIC V1.0 (32 KB Bank 0 Language ROS)
    ├── monitor.asm / monitor.bin                   # Machine-Code Hex Monitor (Bank 1 ROM)
    ├── games/
    │   ├── hamurabi.bas / hamurabi.tape            # Classic 1973 Hamurabi (A-BASIC V1.0 tape)
    │   ├── founder.asm / founder.bin               # Amadeus Founder Startup Tycoon (Bank 1 Cartridge)
    │   └── snake.asm / snake.bin                   # 60 FPS Native Assembly Snake (Bank 1 Cartridge)
    ├── hello.asm / timer_test.asm / test.asm       # Example & test assembly programs
    ├── benches/                                    # Criterion benchmarks (bus & assembler)
    └── src/
        ├── lib.rs                                  # Library crate root
        ├── main.rs                                 # GUI entry point, 60 FPS loop & keyboard polling
        ├── motherboard.rs                          # CPU + Bus integration & hardware timer
        ├── cpu.rs                                  # Fetch/decode/execute & interrupt handling
        ├── instruction.rs                          # Opcode definitions & decoder
        ├── alu.rs                                  # Arithmetic, logic & status flags
        ├── bus.rs                                  # Banked memory map, I/O & tape controller
        ├── assembler.rs                            # Reusable two-pass Rev 2.0 assembler
        ├── audio.rs                                # Square-wave motherboard buzzer synthesizer
        ├── display.rs                              # 64×16 CRT renderer (minifb, `gui` feature)
        ├── font.rs                                 # 8×8 bitmap ASCII font
        ├── os_tests.rs                             # Headless BIOS + A-BASIC integration tests
        └── bin/
            ├── assembler.rs                        # Assembler CLI wrapper
            ├── headless.rs                         # Pure-Rust interactive terminal CRT
            └── make_tape.rs                        # Packs .bas files into .tape cartridges
└── web/
    ├── Cargo.toml                                  # Standalone wasm32-unknown-unknown cdylib
    ├── build_itch.ps1                              # Builds WASM & packages itch.io HTML5 .zip
    ├── src/lib.rs                                  # WASM bindings + embedded ROM/Tape presets
    └── dist/index.html                             # IBM 5100 chassis UI, CRT canvas & WebAudio buzzer
```

## Current Status & Roadmap

**Working:**
- **Rev 2.0 16-bit CPU & ALU:** Full instruction set (`LDI16`, `MOV`, `AND`, `NOT`, `PUSH`/`POP`, `IDIV`/`MOD`/`IMOD`, `LDW`/`STW`, 12 conditional branches), wrapping address math, and fixed-RAM stack (`SP = 0x7FFE`)
- **Banked Bus & Peripherals:** 4 KB Executive ROS + 2×32 KB ROM banks + 14×32 KB RAM banks, uniform 16-bit-aligned I/O, 64-byte keyboard FIFO queue, timer interrupts, and persistent `.tape` file drive (`--tape file.tape`)
- **Executive BIOS (`bios.asm`, 840 bytes) + Bank 0 A-BASIC V1.0 (`abasic.bin`, 4,568 bytes) + Bank 1 ROMs (`games/founder.bin`, `games/snake.bin`, `monitor.bin`):** Dual-ROS boot menu, bank-switch trampolines, 60 Hz timer IRQ, CRT scrolling, full A-BASIC V1.0, Amadeus Founder startup tycoon, 60 FPS native Snake cartridge, and 1975-style Hex Monitor
- **Two-Pass Assembler (`hardware::assembler`) & Headless Terminal (`headless`):** Full Rev 2.0 support with `.ORG`, `.DB`, `.DW`, `.ASCIZ`, `.ALIGN`, char/signed literals, and duplicate-label checking
- **CRT GUI, WebAssembly Edition, Buzzer Audio & Front-Panel Monitor (`hardware` & `web`):** Glowing green 64×16 CRT with blinking block cursor (`0x2800`), real square-wave buzzer (Windows `winmm` & browser WebAudio), IBM 5100-style **`F12` `DISPLAY REGISTERS`**, **`F11` Pause/Run**, **`F10` Single-Step**, **`F9` Mute**, **`F8` `RESTART`**, plus a ~31 KB itch.io HTML5/WASM browser bundle with `.tape` upload/download
- **Unit & headless OS integration test suite** (with optional `gui` feature so headless builds & assembler don't require `minifb`)

**In Progress / Planned:**
- **Hardware polish:** Optional pixel/sprite display mode for games
- **More cartridges & tapes:** Additional Bank 1 games (Pong/Breakout), A-BASIC `.tape` classics, or a mini-APL ROM

## Further Documentation

- [`hardware/cpu.md`](hardware/cpu.md) — Core CPU architecture overview
- [`hardware/A-BASIC.md`](hardware/A-BASIC.md) — A-BASIC language guide and version history

## License

Licensed under the [Apache License 2.0](LICENSE).
