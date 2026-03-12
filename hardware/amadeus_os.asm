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
    ; Now, we need to get the current cursor address.
    LD R1, 0x2800

    ; We need to write R0 to the address pointed to by R1.
    ; BUT WAIT! Our ISA doesn't have Register Indirect Addressing yet!
    ; We'll use STR and LDR instructions once they are added in the next step.

    STR R1, R0      ; Store Character (R0) to VRAM (address in R1)

    ; Increment Cursor
    LDI R2, 1
    ADD R1, R2

    ; Check if we hit the end of the screen (0x2400)
    LDI R2, 0x24
    LDI R3, 8
    SHL R2, R3      ; R2 = 0x2400
    CMP R1, R2
    JZ RESET_CURSOR ; If we passed the screen, wrap around
    JMP SAVE_CURSOR

RESET_CURSOR:
    LDI R1, 0x20
    SHL R1, R3      ; R1 = 0x2000

SAVE_CURSOR:
    ST 0x2800, R1   ; Save the updated cursor address back to RAM

    JMP OS_LOOP
