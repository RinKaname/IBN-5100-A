# IBN-5100-A (Amadeus) Core Architecture — Rev 2.0

The **IBN-5100-A** is a 16-bit fantasy PC processor inspired by the 1975 **IBM 5100 Portable Computer** (PALM architecture). Rather than cloning PALM's 8-bit microcode datapath 1:1, it keeps the IBM 5100's iconic **Executive ROS + Swappable 32 KB Language ROS** model, 64×16 green CRT, and tape drive while pairing them with a clean, orthogonal 16-bit RISC/CISC-hybrid instruction set suitable for writing both **A-BASIC (Amadeus BASIC)** and native 60 FPS games.

> [!NOTE]
> **Spec vs. Implementation:** This document is the authoritative **Rev 2.0** hardware specification. New Rev 2.0 additions (`LDI16`, `MOV`, `AND`, `NOT`, `PUSH`/`POP`, `IDIV`/`MOD`/`IMOD`, `LDW`/`STW`, extended `Jcc` branches, real 32 KB ROM/RAM banking, and uniform 16-bit-aligned I/O) are designed to be **100% opcode-compatible** with Rev 1.0 instructions and will be rolled into `hardware/src/` and `assembler.rs` next.

---

## 1. CPU Overview

| Property | Specification |
| :--- | :--- |
| **Word Size** | 16-bit (`u16` / two's-complement `i16`) |
| **Endianness** | **Big-Endian** (MSB at `addr`, LSB at `addr + 1`) |
| **Registers** | 16 General-Purpose Registers (`R0`–`R15`), `PC`, `SP`, 8-bit `FLAGS` |
| **Address Space** | 64 KB (`0x0000`–`0xFFFF`), 16-bit wrapping addressing |
| **Target Clock** | ~1 MHz (~16,600 cycles per 60 FPS frame) |
| **Interrupts** | Maskable vectored interrupts (`EI` / `DI` / `IRET`), Timer ISR at `0x0010` |

### Reset State

| Register / State | Reset Value | Notes |
| :--- | :--- | :--- |
| `R0`–`R15` | `0x0000` | Zero-initialized |
| `PC` | `0x0000` | Executive ROS reset vector |
| `SP` | `0x7FFE` | Top of Fixed RAM (even-aligned; survives bank switches) |
| `FLAGS` | `0x00` | All flags cleared |
| `interrupts_enabled` | `false` | Disabled until `EI` |
| `current_bank` | `0x00` | Bank 0 (A-BASIC Language ROS) mapped at `0x8000`–`0xFFFF` |

All `PC`, `SP`, and multi-byte address arithmetic wraps modulo `0x10000` (`wrapping_add` / `wrapping_sub`).

### Status Flags (`FLAGS`, 8-bit)

| Bit | Mask | Flag | Meaning |
| :--- | :--- | :--- | :--- |
| `0` | `0x01` | **Z** (Zero) | Result is `0x0000` |
| `1` | `0x02` | **C** (Carry) | Unsigned carry out (`ADD`), borrow (`SUB`/`CMP`), or shifted-out bit (`SHL`/`SHR`) |
| `2` | `0x04` | **S** (Sign) | Result MSB (bit 15) is `1` (negative in two's complement) |
| `3` | `0x08` | **O** (Overflow) | Signed arithmetic overflow, or division/modulo by zero |
| `4–7` | `0xF0` | Reserved | Always `0` |

---

## 2. Memory Map & Banked Architecture

The 64 KB address space follows the classic IBM 5100 split: a small always-resident **Executive ROS (BIOS)**, fixed working RAM (including the stack), and a **32 KB swappable bank window** for Language ROMs, game cartridges, and expanded RAM.

| Range | Size | Access | Description |
| :--- | :--- | :--- | :--- |
| `0x0000`–`0x0FFF` | 4 KB | R | **Executive ROS (BIOS ROM):** Reset vector (`0x0000`), interrupt vector table (`0x0010`), CRT/keyboard/tape BIOS routines, bank bootstrap. |
| `0x1000`–`0x1FFF` | 4 KB | R/W | **Memory-Mapped I/O:** Bank control, keyboard, display, timer, buzzer, tape drive. |
| `0x2000`–`0x27FF` | 2 KB | R/W | **Video RAM (VRAM):** `0x2000`–`0x23FF` is the 64×16 ASCII text grid (1 KB); `0x2400`–`0x27FF` reserved for attributes / expansion. |
| `0x2800`–`0x7FFF` | 22 KB | R/W | **Fixed RAM:** Always mapped across bank switches. Holds OS state (`0x2800`–`0x2BFF`), user program/array RAM (`0x2C00`–`0x5FFF`), and the downward-growing stack (`0x6000`–`0x7FFF`, `SP` starts at `0x7FFE`). |
| `0x8000`–`0xFFFF` | 32 KB | R or R/W | **Swappable Bank Window:** Selected by `IO_BANK_CONTROL` (`0x1000`). |

### Swappable Bank Allocation (`0x8000`–`0xFFFF`)

| Bank ID | Type | Size | Purpose |
| :--- | :--- | :--- | :--- |
| `0x00` | ROM (Read-Only) | 32 KB | **Language ROS 0 — A-BASIC (Amadeus BASIC)** |
| `0x01` | ROM (Read-Only) | 32 KB | **Language ROS 1 / Cartridge Slot** (Hex Monitor, APL/Forth, or native game ROM) |
| `0x02`–`0x0F` | RAM (Read/Write) | 14 × 32 KB (448 KB) | **Expanded Swappable RAM** (data banks, level maps, extra program storage) |

> Writes to ROM regions (`0x0000`–`0x0FFF` and ROM banks `0x00`–`0x01`) are silently ignored by the bus.

---

## 3. Memory-Mapped I/O Register Map

All I/O registers are **16-bit Big-Endian aligned on even addresses** so `LD Rd, Addr16` and `ST Addr16, Rs` never bleed into neighboring registers. For 8-bit logical registers, the value lives in the **low byte** (`addr + 1`), so `LDI R0, 1; ST 0x1008, R0` works naturally without shifting.

| Address | Name | R/W | Description |
| :--- | :--- | :--- | :--- |
| `0x1000`–`0x1001` | `IO_BANK_CONTROL` | R/W | Active 32 KB bank ID (`0x00`–`0x0F` in low byte `0x1001`) |
| `0x1002`–`0x1003` | `IO_KBD_STATUS` | R | Keyboard status (`1` = key available in queue, `0` = empty) |
| `0x1004`–`0x1005` | `IO_KBD_DATA` | R | Next ASCII keycode; reading low byte (`0x1005`) pops the key and updates `IO_KBD_STATUS` |
| `0x1006`–`0x1007` | `IO_DISPLAY_CMD` | W | Display command (`0x01` = clear VRAM to spaces/zeros) |
| `0x1008`–`0x1009` | `IO_TIMER_CONTROL` | R/W | Hardware timer enable (`1` = running, `0` = stopped) |
| `0x100A`–`0x100B` | `IO_TIMER_DIVIDER` | R/W | 16-bit Big-Endian CPU cycles per timer interrupt (0 disables firing) |
| `0x100C`–`0x100D` | `IO_BUZZER_CTRL` | R/W | Motherboard buzzer control (`0` = off, non-zero = tone / frequency) |
| `0x1010`–`0x1011` | `IO_TAPE_STATUS` | R | Tape flags — Bit 0: Motor On, Bit 1: Tape Present, Bit 2: Error, Bit 3: Busy (`delay > 0`) |
| `0x1012`–`0x1013` | `IO_TAPE_DATA` | R/W | Tape 8-bit data buffer (`0x00`–`0xFF` in low byte `0x1013`) |
| `0x1014`–`0x1015` | `IO_TAPE_CMD` | W | Tape command: `0x01` Motor On, `0x02` Motor Off, `0x10` Read, `0x20` Write, `0x40` Rewind |
| `0x1016`–`0x1017` | `IO_TAPE_DELAY` | R | Remaining simulated tape delay ticks (`0` = command complete) |

---

## 4. Instruction Set Architecture (ISA Rev 2.0)

Instructions are either **16-bit** (1 word) or **32-bit** (1 opcode word + 1 immediate 16-bit word, Big-Endian).
In the encoding column: `D` = 4-bit destination register (`Rd`), `S` = 4-bit source register (`Rs`), `I` = 8-bit immediate, `C` = 4-bit branch condition, `XXXX` = following 16-bit word.

### 4.1 Control & Interrupts (`0x00__`, `0x0FFF`)

| Mnemonic | Size | Encoding | Cycles | Semantics | Flags |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `NOP` | 16-bit | `0x0000` | 2 | No operation | — |
| `RET` | 16-bit | `0x0010` | 6 | `PC = MEM16[SP]; SP += 2` | — |
| `EI` | 16-bit | `0x0011` | 2 | `interrupts_enabled = true` | — |
| `DI` | 16-bit | `0x0012` | 2 | `interrupts_enabled = false` | — |
| `IRET` | 16-bit | `0x0013` | 10 | Pop `FLAGS` (2 bytes), pop `PC` (2 bytes), `interrupts_enabled = true` | Restored |
| `HLT` | 16-bit | `0x0FFF` | 2 | Halt CPU execution | — |

### 4.2 Data Movement & Stack

| Mnemonic | Size | Encoding | Cycles | Semantics | Flags |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `LDI Rd, Imm8` | 16-bit | `0x1DII` | 4 | `Rd = zero_ext(Imm8)` (`0x0000`–`0x00FF`) | — |
| `LDI16 Rd, Imm16` | 32-bit | `0x01D0 XXXX` | 6 | `Rd = Imm16` | — |
| `MOV Rd, Rs` | 16-bit | `0x02DS` | 4 | `Rd = Rs` | — |
| `PUSH Rs` | 16-bit | `0x05S0` | 8 | `SP -= 2; MEM16[SP] = Rs` | — |
| `POP Rd` | 16-bit | `0x06D0` | 6 | `Rd = MEM16[SP]; SP += 2` | — |

### 4.3 Memory Load / Store

| Mnemonic | Size | Encoding | Cycles | Semantics | Flags |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `LD Rd, Addr16` | 32-bit | `0x3D00 XXXX` | 6 | `Rd = MEM16[Addr16]` (16-bit Big-Endian) | — |
| `ST Addr16, Rs` | 32-bit | `0x4S00 XXXX` | 6 | `MEM16[Addr16] = Rs` (16-bit Big-Endian) | — |
| `LDR Rd, Rs` | 16-bit | `0x0ADS` | 4 | `Rd = zero_ext(MEM8[Rs])` (8-bit indirect load) | — |
| `STR Rd, Rs` | 16-bit | `0x0BDS` | 4 | `MEM8[Rd] = Rs & 0xFF` (8-bit indirect store; `Rd` holds address) | — |
| `LDW Rd, Rs` | 16-bit | `0x0CDS` | 6 | `Rd = MEM16[Rs]` (16-bit Big-Endian indirect load) | — |
| `STW Rd, Rs` | 16-bit | `0x0DDS` | 6 | `MEM16[Rd] = Rs` (16-bit Big-Endian indirect store; `Rd` holds address) | — |

### 4.4 Arithmetic, Logic & Shifts

| Mnemonic | Size | Encoding | Cycles | Semantics | Flags |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `ADD Rd, Rs` | 16-bit | `0x2DS0` | 4 | `Rd = Rd + Rs` | Z, C, S, O |
| `SUB Rd, Rs` | 16-bit | `0x8DS0` | 4 | `Rd = Rd - Rs` | Z, C, S, O |
| `CMP Rd, Rs` | 16-bit | `0xDDS0` | 4 | Compute `Rd - Rs` without storing result | Z, C, S, O |
| `AND Rd, Rs` | 16-bit | `0x03DS` | 4 | `Rd = Rd & Rs` | Z, S |
| `OR Rd, Rs` | 16-bit | `0x9DS0` | 4 | `Rd = Rd \| Rs` | Z, S |
| `XOR Rd, Rs` | 16-bit | `0xADS0` | 4 | `Rd = Rd ^ Rs` | Z, S |
| `NOT Rd` | 16-bit | `0x04D0` | 4 | `Rd = !Rd` (bitwise complement) | Z, S |
| `SHL Rd, Rs` | 16-bit | `0xBDS0` | 4 | `Rd = Rd << (Rs & 0xF)` (logical left shift) | Z, C, S |
| `SHR Rd, Rs` | 16-bit | `0xCDS0` | 4 | `Rd = Rd >> (Rs & 0xF)` (logical right shift) | Z, C, S |
| `MUL Rd, Rs` | 16-bit | `0xEDS0` | 12 | `Rd = Rd * Rs` (low 16 bits; same for signed/unsigned) | Z, S, O |
| `DIV Rd, Rs` | 16-bit | `0xFDS0` | 16 | Unsigned `Rd = Rd / Rs` (if `Rs == 0`: `Rd = 0`, sets `O \| Z`) | Z, S, O |
| `IDIV Rd, Rs` | 16-bit | `0x07DS` | 16 | Signed `Rd = (Rd as i16) / (Rs as i16)` (`-32768 / -1` wraps & sets `O`; `Rs == 0`: `0`, sets `O \| Z`) | Z, S, O |
| `MOD Rd, Rs` | 16-bit | `0x08DS` | 16 | Unsigned `Rd = Rd % Rs` (if `Rs == 0`: `Rd = 0`, sets `O \| Z`) | Z, S, O |
| `IMOD Rd, Rs` | 16-bit | `0x09DS` | 16 | Signed `Rd = (Rd as i16) % (Rs as i16)` (if `Rs == 0`: `Rd = 0`, sets `O \| Z`) | Z, S, O |

### 4.5 Control Flow (`0x5___`, `0x6___`, `0x7___`)

| Mnemonic | Size | Encoding | Cycles | Semantics |
| :--- | :--- | :--- | :--- | :--- |
| `JMP Addr16` | 32-bit | `0x5000 XXXX` | 4 | `PC = Addr16` |
| `Jcc Addr16` | 32-bit | `0x6C00 XXXX` | 4 (taken) / 2 (not taken) | If condition `C` holds, `PC = Addr16` |
| `CALL Addr16` | 32-bit | `0x7000 XXXX` | 8 | `SP -= 2; MEM16[SP] = PC; PC = Addr16` |

#### Conditional Branch Table (`0x6C00 XXXX`)

| `C` | Mnemonic | Alias | Condition | Typical Use (after `CMP A, B`) |
| :--- | :--- | :--- | :--- | :--- |
| `0x0` | `JZ` | `JE` | `Z == 1` | `A == B` or result is 0 |
| `0x1` | `JNZ` | `JNE` | `Z == 0` | `A != B` or result is non-zero |
| `0x2` | `JC` | `JULT` | `C == 1` | Unsigned `A < B` (borrow) |
| `0x3` | `JNC` | `JUGE` | `C == 0` | Unsigned `A >= B` |
| `0x4` | `JS` | — | `S == 1` | Result negative |
| `0x5` | `JNS` | — | `S == 0` | Result non-negative |
| `0x6` | `JO` | — | `O == 1` | Signed overflow / div-by-zero |
| `0x7` | `JNO` | — | `O == 0` | No overflow |
| `0x8` | `JL` | — | `S != O` | Signed `A < B` |
| `0x9` | `JLE` | — | `Z == 1 \|\| S != O` | Signed `A <= B` |
| `0xA` | `JG` | — | `Z == 0 && S == O` | Signed `A > B` |
| `0xB` | `JGE` | — | `S == O` | Signed `A >= B` |

---

## 5. Execution & Interrupt Cycle

1. **Interrupt Check:** If `interrupts_enabled` is `true` and `pending_interrupt` is `Some(vector)`:
   - Set `interrupts_enabled = false`
   - Push `PC` (2 bytes Big-Endian) onto the stack
   - Push `FLAGS` (2 bytes: `[flags_bits, 0x00]`) onto the stack
   - Jump `PC = vector`, clear `pending_interrupt`, add `14` penalty cycles
2. **Fetch:** Read 16-bit Big-Endian opcode at `PC`, `PC = PC.wrapping_add(2)`.
3. **Decode:** Decode opcode; if 32-bit, fetch the second 16-bit word and advance `PC` by 2 again.
4. **Execute:** Perform the operation, update registers/memory/flags, and add instruction cycle cost to `cycles`.
5. **Peripheral Tick:** `Motherboard::step()` advances hardware timers (and simulated tape delay counters) by the elapsed cycles.
