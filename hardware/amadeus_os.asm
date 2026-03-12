; Amadeus OS - Initial Skeleton
; VRAM Address: 0x2000 to 0x23FF
; Cursor Position Address in RAM: 0x2800

START:
    ; Initialize Cursor Address to Start of VRAM (0x2000)
    LDI R0, 0x20
    LDI R1, 8
    SHL R0, R1      ; R0 = 0x2000
    ST 0x2800, R0   ; Store Cursor Address at 0x2800

OS_LOOP:
    ; Poll Keyboard Status
    ; Register IO_KBD_STATUS is now at 0x1002 (16-bit word at 1002/1003)
    LD R0, 0x1002
    LDI R1, 0
    CMP R0, R1
    JZ OS_LOOP      ; If Status == 0 (No Key), keep waiting

    ; Key was pressed! Read it.
    ; IO_KBD_DATA is now at 0x1004 (16-bit word at 1004/1005)
    LD R0, 0x1004

    ; We have the ASCII code in R0!
    ; Load the current cursor address into R1.
    LD R1, 0x2800

    ; --- CHECK FOR BACKSPACE (ASCII 8) ---
    LDI R2, 8
    CMP R0, R2
    JZ HANDLE_BACKSPACE

    ; --- CHECK FOR ENTER (ASCII 10) ---
    LDI R2, 10
    CMP R0, R2
    JZ HANDLE_ENTER

    ; --- NORMAL PRINTABLE CHARACTER ---
    STR R1, R0      ; Store Character (R0) to VRAM (address in R1)

    ; Increment Cursor
    LDI R2, 1
    ADD R1, R2
    JMP CHECK_BOUNDS

HANDLE_BACKSPACE:
    ; Don't backspace if we are at the top left of the screen (0x2000)
    LDI R2, 0x20
    LDI R3, 8
    SHL R2, R3      ; R2 = 0x2000
    CMP R1, R2
    JZ SAVE_CURSOR  ; If cursor == 0x2000, do nothing

    ; Move cursor back by 1
    LDI R2, 1
    SUB R1, R2

    ; Erase the character at the new position by writing a Space (ASCII 32)
    LDI R0, 32
    STR R1, R0
    JMP SAVE_CURSOR

HANDLE_ENTER:
    ; To jump to the next line, we add 1 to the cursor until it hits the next row.
    ; Rows are 64 characters wide. This means a new row starts when the lower 6 bits are 0.
ENTER_LOOP:
    LDI R2, 1
    ADD R1, R2      ; cursor++

    ; Check if lower 6 bits are 0. We can do this by: cursor & 0x3F
    LDI R2, 0x3F    ; 0011 1111 in binary

    ; We need to preserve R1, so copy it to R3
    LDI R3, 0
    ADD R3, R1

    ; R3 = R3 AND R2
    ; Wait, our ISA doesn't have an AND instruction! It only has OR, XOR.
    ; How to simulate AND with XOR and OR?
    ; A AND B = NOT( NOT(A) OR NOT(B) )
    ; To do NOT(A), we XOR with 0xFFFF.
    LDI R4, 0xFF
    LDI R5, 8
    SHL R4, R5
    LDI R5, 0xFF
    OR R4, R5       ; R4 is now 0xFFFF

    ; R3 = NOT R3
    XOR R3, R4

    ; R2 = NOT R2
    XOR R2, R4

    ; R3 = R3 OR R2
    OR R3, R2

    ; R3 = NOT R3 (This is now R1 AND 0x3F)
    XOR R3, R4

    ; If R3 == 0, we hit the next line!
    LDI R4, 0
    CMP R3, R4
    JZ CHECK_BOUNDS
    JMP ENTER_LOOP


CHECK_BOUNDS:
    ; Check if we hit the end of the screen (0x2400)
    LDI R2, 0x24
    LDI R3, 8
    SHL R2, R3      ; R2 = 0x2400
    CMP R1, R2
    JZ RESET_CURSOR ; If we passed the screen, wrap around
    JMP SAVE_CURSOR

RESET_CURSOR:
    LDI R1, 0x20
    LDI R3, 8
    SHL R1, R3      ; R1 = 0x2000

SAVE_CURSOR:
    ST 0x2800, R1   ; Save the updated cursor address back to RAM

    JMP OS_LOOP
