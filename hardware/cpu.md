# IBN-5100-A (Amadeus) Core Architecture

The IBN-5100-A is a fictional 16-bit processor heavily inspired by the classic IBM PALM (Put All Logic in Microcode) architecture used in the IBM 5100 Portable Computer.

## Overview

- **Word Size:** 16-bit
- **Endianness:** Big-Endian (Most significant byte first)
- **Registers:** 16 General Purpose Registers (R0 - R15), Program Counter (PC), Stack Pointer (SP)
- **Flags:** 8-bit Status Register (Zero, Carry, Sign, Overflow)
- **Address Space:** 64KB (16-bit addressing) with Memory Banking for extended access.

## Memory Map

The 64KB address space is divided into distinct regions to support the system's needs, including Executive ROS (Read-Only Storage), memory-mapped I/O, VRAM, and swappable memory banks.

| Range | Size | Description |
| :--- | :--- | :--- |
| `0x0000 - 0x0FFF` | 4KB | **Executive ROS (ROM):** Bootloader, basic I/O routines, and interrupt vectors. (Reset vector is at `0x0000`). |
| `0x1000 - 0x1FFF` | 4KB | **System / Device I/O & Control Registers:** Includes memory bank control, hardware timers, keyboard status, etc. |
| `0x2000 - 0x27FF` | 2KB | **Video RAM (VRAM):** 16x64 text buffer (1KB), plus extra space for attributes (color/bolding). |
| `0x2800 - 0x7FFF` | 22KB | **Fixed RAM:** General purpose working RAM that is always available. |
| `0x8000 - 0xFFFF` | 32KB | **"Swappable" Banked RAM/ROM:** This window maps to different physical memory banks (e.g., Expanded RAM, Cartridges, or Language ROMs like APL/BASIC) controlled by a Bank Control Register in the I/O space. |

### I/O Register Map

| Address | Name | R/W | Description |
| :--- | :--- | :--- | :--- |
| `0x1000` | `KBD_STATUS` | R | Keyboard Status (1=Ready) |
| `0x1001` | `KBD_DATA` | R | Keyboard Scan Code |
| `0x1002` | `DISP_STATUS` | R | Display Status (1=Busy) |
| `0x1003` | `DISP_DATA` | W | Display Data (ASCII) |
| `0x100C` | `BUZZER_CTRL` | W | Buzzer Control (Freq/OnOff) |
| `0x1010` | `TAPE_STATUS` | R | Tape Status Flags (Bit 0: Motor, Bit 1: Ready, Bit 2: Error) |
| `0x1011` | `TAPE_DATA` | R/W | Tape Data Buffer |
| `0x1012` | `TAPE_CMD` | W | Tape Command Register (0x01: Motor On, 0x02: Motor Off, 0x10: Read, 0x20: Write, 0x40: Rewind) |
| `0x1013` | `TAPE_DELAY` | R/W | Tape Timing/Delay Counter |

## Registers

| Register | Purpose |
| :--- | :--- |
| `R0 - R15` | General Purpose Registers (16-bit) |
| `PC` | Program Counter (16-bit) |
| `SP` | Stack Pointer (16-bit) |
| `FLAGS` | Status Flags (8-bit) |

### Status Flags

The `FLAGS` register contains 8 bits, with the following bits defined:

- **Bit 0 (Z):** Zero Flag - Set if the result of the last operation was zero.
- **Bit 1 (C):** Carry Flag - Set if the last operation resulted in a carry/borrow.
- **Bit 2 (S):** Sign Flag - Set if the result of the last operation was negative (MSB is 1).
- **Bit 3 (O):** Overflow Flag - Set if an arithmetic overflow occurred.
- **Bits 4-7:** Reserved

## Execution Cycle

1. **Fetch:** Read the 16-bit opcode from memory at the address pointed to by the `PC`. Because the architecture is Big-Endian, the first byte read is shifted left by 8 bits and ORed with the second byte. `PC` is incremented by 2.
2. **Decode:** Parse the opcode to determine the instruction type and operands.
3. **Execute:** Perform the requested operation, updating registers, memory, and flags as necessary.
