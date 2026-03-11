; IBN-5100-A "Hello World" Graphics Test

; VRAM starts at 0x2000
; We will write "HELLO WORLD!" into the screen manually by directly assigning ASCII values to bytes in VRAM.

START:
    ; H (Ascii 72 / 0x48) -> VRAM 0x2000
    LDI R0, 72
    ST 0x2000, R0

    ; E (Ascii 69 / 0x45) -> VRAM 0x2001
    ; Wait, our 'ST' instruction writes 16 bits!
    ; ST 0x2000, R0 writes R0 High Byte to 0x2000, and R0 Low Byte to 0x2001.
    ; This means one ST writes TWO characters to the screen at once!

    ; Let's build "H E" in R0
    ; H (72) = 0x48, E (69) = 0x45
    ; High byte = 0x48, Low byte = 0x45 => 0x4845
    ; Since we don't have a 16-bit LDI, we shift:
    LDI R0, 0x48    ; H
    LDI R1, 8
    SHL R0, R1      ; R0 is now 0x4800
    LDI R2, 0x45    ; E
    OR R0, R2       ; R0 is now 0x4845
    ST 0x2000, R0   ; Write "HE" to the first two chars of screen

    ; "L L" (0x4C4C)
    LDI R0, 0x4C
    SHL R0, R1
    LDI R2, 0x4C
    OR R0, R2
    ST 0x2002, R0   ; Write "LL"

    ; "O " (0x4F20)
    LDI R0, 0x4F
    SHL R0, R1
    LDI R2, 0x20
    OR R0, R2
    ST 0x2004, R0   ; Write "O "

    ; "W O" (0x574F)
    LDI R0, 0x57
    SHL R0, R1
    LDI R2, 0x4F
    OR R0, R2
    ST 0x2006, R0   ; Write "WO"

    ; "R L" (0x524C)
    LDI R0, 0x52
    SHL R0, R1
    LDI R2, 0x4C
    OR R0, R2
    ST 0x2008, R0   ; Write "RL"

    ; "D !" (0x4421)
    LDI R0, 0x44
    SHL R0, R1
    LDI R2, 0x21
    OR R0, R2
    ST 0x200A, R0   ; Write "D!"

    ; End the program by jumping into an infinite loop to keep the screen open
HANG:
    JMP HANG
