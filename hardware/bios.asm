; =============================================================================
; IBN-5100-A (Amadeus) Executive ROS (BIOS) — Rev 2.0
; Maps to 0x0000 - 0x0FFF (4 KB Read-Only)
;
; Standard BIOS Jump Table (callable from any 32 KB Language ROS / Cartridge):
;   0x0040  BIOS_CLEAR_SCREEN  - Clear 64x16 VRAM to spaces, cursor = 0x2000
;   0x0044  BIOS_PRINT_CHAR    - Print ASCII char in R0 (scrolls at bottom)
;   0x0048  BIOS_NEWLINE       - Advance cursor to start of next row (scrolls)
;   0x004C  BIOS_PRINT_STR     - Print null-terminated string at address R1
;   0x0050  BIOS_POLL_KEY      - Non-blocking read: R0 = ASCII key or 0 if empty
;   0x0054  BIOS_SCROLL_UP     - Scroll VRAM up 1 row, clear bottom row
;   0x0058  BIOS_BOOT_BANK0    - Trampoline: switch to Bank 0 and JMP 0x8000
;   0x005C  BIOS_BOOT_BANK1    - Trampoline: switch to Bank 1 and JMP 0x8000
;
; System RAM used by BIOS:
;   0x2800  Cursor VRAM pointer (0x2000 - 0x23FF)
;   0x2820  Hardware timer tick counter (incremented by TIMER_ISR)
; =============================================================================

.ORG 0x0000
RESET_VECTOR:
    JMP BIOS_BOOT

; --- Interrupt Vector Table ---
.ORG 0x0010
TIMER_ISR:
    PUSH R0
    PUSH R1
    LD R0, 0x2820
    LDI R1, 1
    ADD R0, R1
    ST 0x2820, R0
    POP R1
    POP R0
    IRET

; --- Fixed BIOS Jump Table ---
.ORG 0x0040
JT_CLEAR_SCREEN:
    JMP BIOS_CLEAR_SCREEN
JT_PRINT_CHAR:
    JMP BIOS_PRINT_CHAR
JT_NEWLINE:
    JMP BIOS_NEWLINE
JT_PRINT_STR:
    JMP BIOS_PRINT_STR
JT_POLL_KEY:
    JMP BIOS_POLL_KEY
JT_SCROLL_UP:
    JMP BIOS_SCROLL_UP
JT_BOOT_BANK0:
    JMP BIOS_BOOT_BANK0
JT_BOOT_BANK1:
    JMP BIOS_BOOT_BANK1

; --- Boot Sequence ---
BIOS_BOOT:
    ; Zero timer tick counter & start 60 Hz hardware timer (16,600 cycles @ ~1 MHz)
    LDI R0, 0
    ST 0x2820, R0
    LDI16 R0, 16600
    ST 0x100A, R0       ; IO_TIMER_DIVIDER
    LDI R0, 1
    ST 0x1008, R0       ; IO_TIMER_CONTROL = On

    ; Clear CRT screen
    CALL BIOS_CLEAR_SCREEN

    ; Check if Bank 1 has a Cartridge / Language ROM loaded (word at 0x8000 != 0)
    LDI R0, 1
    ST 0x1000, R0
    LD R2, 0x8000

    ; Check if Bank 0 (A-BASIC) is loaded
    LDI R0, 0
    ST 0x1000, R0
    LD R1, 0x8000

    LDI R3, 0
    CMP R2, R3
    JNZ BIOS_HAS_BANK1

    ; Only Bank 0 present -> boot immediately into A-BASIC
    CMP R1, R3
    JZ BIOS_NO_ROM
    EI
    JMP 0x8000

BIOS_HAS_BANK1:
    ; If Bank 0 is empty, boot directly into Bank 1
    CMP R1, R3
    JZ BIOS_BOOT_BANK1

    ; Both Bank 0 and Bank 1 are present -> show IBM 5100 Dual-ROS Selector
    EI
    LDI16 R1, MSG_MENU_1
    CALL BIOS_PRINT_STR
    CALL BIOS_NEWLINE
    LDI16 R1, MSG_MENU_2
    CALL BIOS_PRINT_STR
    CALL BIOS_NEWLINE
    LDI16 R1, MSG_MENU_1
    CALL BIOS_PRINT_STR
    CALL BIOS_NEWLINE
    CALL BIOS_NEWLINE
    LDI16 R1, MSG_MENU_3
    CALL BIOS_PRINT_STR
    CALL BIOS_NEWLINE
    CALL BIOS_NEWLINE
    LDI16 R1, MSG_MENU_4
    CALL BIOS_PRINT_STR
    CALL BIOS_NEWLINE
    LDI16 R1, MSG_MENU_5
    CALL BIOS_PRINT_STR
    CALL BIOS_NEWLINE
    CALL BIOS_NEWLINE
    LDI16 R1, MSG_MENU_6
    CALL BIOS_PRINT_STR

BIOS_MENU_WAIT:
    CALL BIOS_POLL_KEY
    LDI R1, '1'
    CMP R0, R1
    JZ BIOS_BOOT_BANK0
    LDI R1, '2'
    CMP R0, R1
    JZ BIOS_BOOT_BANK1
    JMP BIOS_MENU_WAIT

BIOS_BOOT_BANK0:
    LDI R0, 0
    ST 0x1000, R0
    EI
    JMP 0x8000

BIOS_BOOT_BANK1:
    LDI R0, 1
    ST 0x1000, R0
    EI
    JMP 0x8000

BIOS_NO_ROM:
    LDI16 R1, MSG_NO_ROM
    CALL BIOS_PRINT_STR
    HLT

; --- BIOS_CLEAR_SCREEN (preserves all registers) ---
BIOS_CLEAR_SCREEN:
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4

    LDI16 R1, 0x2000
    LDI16 R2, 0x2400
    LDI16 R3, 0x2020    ; Two ASCII spaces ('  ')
    LDI R4, 2
CS_LOOP:
    CMP R1, R2
    JZ CS_DONE
    STW R1, R3
    ADD R1, R4
    JMP CS_LOOP
CS_DONE:
    LDI16 R1, 0x2000
    ST 0x2800, R1

    POP R4
    POP R3
    POP R2
    POP R1
    RET

; --- BIOS_SCROLL_UP (preserves all registers) ---
; Copies rows 1..15 (0x2040..0x23FF) to rows 0..14 (0x2000..0x23BF),
; clears row 15 (0x23C0..0x23FF) to spaces, and sets cursor = 0x23C0.
BIOS_SCROLL_UP:
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4
    PUSH R5

    LDI16 R1, 0x2000    ; Dest = row 0
    LDI16 R2, 0x2040    ; Src  = row 1
    LDI16 R3, 0x2400    ; End
    LDI R4, 2
SCROLL_COPY_LOOP:
    CMP R2, R3
    JZ SCROLL_CLEAR_ROW
    LDW R5, R2
    STW R1, R5
    ADD R1, R4
    ADD R2, R4
    JMP SCROLL_COPY_LOOP

SCROLL_CLEAR_ROW:
    ; R1 is now 0x23C0, R3 is 0x2400
    LDI16 R5, 0x2020    ; Two spaces
SCROLL_CLEAR_LOOP:
    CMP R1, R3
    JZ SCROLL_DONE
    STW R1, R5
    ADD R1, R4
    JMP SCROLL_CLEAR_LOOP

SCROLL_DONE:
    LDI16 R1, 0x23C0
    ST 0x2800, R1

    POP R5
    POP R4
    POP R3
    POP R2
    POP R1
    RET

; --- BIOS_PRINT_CHAR (R0 = ASCII char; preserves all registers) ---
BIOS_PRINT_CHAR:
    PUSH R1
    PUSH R2

    LD R1, 0x2800
    STR R1, R0
    LDI R2, 1
    ADD R1, R2

    LDI16 R2, 0x2400
    CMP R1, R2
    JNZ PC_SAVE
    CALL BIOS_SCROLL_UP
    JMP PC_EXIT
PC_SAVE:
    ST 0x2800, R1
PC_EXIT:
    POP R2
    POP R1
    RET

; --- BIOS_NEWLINE (preserves all registers) ---
BIOS_NEWLINE:
    PUSH R1
    PUSH R2

    LD R1, 0x2800
    LDI16 R2, 0xFFC0    ; Align down to start of current 64-byte row
    AND R1, R2
    LDI R2, 64
    ADD R1, R2          ; Start of next row

    LDI16 R2, 0x2400
    CMP R1, R2
    JNZ NL_SAVE
    CALL BIOS_SCROLL_UP
    JMP NL_EXIT
NL_SAVE:
    ST 0x2800, R1
NL_EXIT:
    POP R2
    POP R1
    RET

; --- BIOS_PRINT_STR (R1 = pointer to null-terminated string; preserves all registers) ---
BIOS_PRINT_STR:
    PUSH R0
    PUSH R1
    PUSH R2
    PUSH R3
    LDI R2, 1
    LDI R3, 0
PS_LOOP:
    LDR R0, R1
    CMP R0, R3
    JZ PS_DONE
    CALL BIOS_PRINT_CHAR
    ADD R1, R2
    JMP PS_LOOP
PS_DONE:
    POP R3
    POP R2
    POP R1
    POP R0
    RET

; --- BIOS_POLL_KEY (returns R0 = ASCII key or 0 if empty) ---
BIOS_POLL_KEY:
    PUSH R1
    LD R0, 0x1002       ; IO_KBD_STATUS
    LDI R1, 0
    CMP R0, R1
    JZ PK_EMPTY
    LD R0, 0x1004       ; IO_KBD_DATA (pops queue)
    POP R1
    RET
PK_EMPTY:
    LDI R0, 0
    POP R1
    RET

; --- Strings ---
MSG_NO_ROM:
    .ASCIZ "IBN-5100-A: NO LANGUAGE ROM IN BANK 0"
MSG_MENU_1:
    .ASCIZ "========================================"
MSG_MENU_2:
    .ASCIZ "IBN-5100-A (AMADEUS) EXECUTIVE ROS V2.0"
MSG_MENU_3:
    .ASCIZ "SELECT ROM BANK TO BOOT:"
MSG_MENU_4:
    .ASCIZ "  [1] BANK 0 : A-BASIC V1.0"
MSG_MENU_5:
    .ASCIZ "  [2] BANK 1 : PLUG-IN ROM / CARTRIDGE"
MSG_MENU_6:
    .ASCIZ "PRESS 1 OR 2... "
