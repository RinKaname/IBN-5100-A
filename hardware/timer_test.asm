; Hardware Timer and Interrupt Test Program (IBN-5100-A Rev 2.0)

; Main entry point at 0x0000
START:
    JMP MAIN

; --- INTERRUPT VECTOR TABLE ---
.ORG 0x0010
TIMER_ISR:
    ; Save registers used by the ISR
    PUSH R0
    PUSH R1

    ; Increment counter in Fixed RAM at 0x2800
    LD R0, 0x2800
    LDI R1, 1
    ADD R0, R1
    ST 0x2800, R0

    POP R1
    POP R0
    IRET

MAIN:
    ; Initialize RAM counter to 0
    LDI R0, 0
    ST 0x2800, R0

    ; Configure Timer hardware: divider = 10 cycles
    LDI R0, 10
    ST 0x100A, R0

    ; Enable Timer (IO_TIMER_CONTROL at 0x1008; low byte 0x1009 = 1)
    LDI R0, 1
    ST 0x1008, R0

    ; Enable CPU Interrupts
    EI

    ; Busy loop
    LDI R2, 0
    LDI R3, 1
    LDI R4, 15

WAIT_LOOP:
    ADD R2, R3
    CMP R2, R4
    JNZ WAIT_LOOP

DONE:
    DI
    HLT
