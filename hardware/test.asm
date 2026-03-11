; IBN-5100-A Test Program
; Multiplies 10 by 5, subtracts 16, and loops until zero

START:
    LDI R0, 10      ; Load 10 into R0
    LDI R1, 5       ; Load 5 into R1
    MUL R0, R1      ; R0 = 10 * 5 = 50

    LDI R2, 16      ; Load 16 into R2
    SUB R0, R2      ; R0 = 50 - 16 = 34

    LDI R3, 1       ; Decrement value
    LDI R4, 0       ; Compare value for JZ

LOOP:
    SUB R0, R3      ; Subtract 1 from R0
    CMP R0, R4      ; Check if R0 is 0
    JZ DONE         ; If R0 == 0, jump to DONE
    JMP LOOP        ; Otherwise, jump back to LOOP

DONE:
    ST 0x2800, R0   ; Store the final 0 into Fixed RAM
    HLT             ; Halt execution
