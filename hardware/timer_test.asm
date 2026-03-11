; Hardware Timer and Interrupt Test Program

; Main entry point at 0x0000
START:
    JMP MAIN

; --- INTERRUPT VECTOR TABLE ---
; We will forcefully jump the assembler address pointer to 0x0010.
; Since we don't have an ORG directive yet, we pad with NOPs until 0x0010.
; START = 4 bytes (JMP Addr). Need 12 bytes (6 NOPs) to hit 0x0010.
    NOP
    NOP
    NOP
    NOP
    NOP
    NOP

TIMER_ISR:
    ; This is address 0x0010. The CPU jumps here when the timer ticks.
    ; Increment a counter in RAM at 0x2800

    ; Save registers we are about to use (R0, R1)
    ; Since we don't have PUSH/POP yet, we just assume they are safe for this test.
    LD R0, 0x2800
    LDI R1, 1
    ADD R0, R1
    ST 0x2800, R0

    IRET ; Return from interrupt

MAIN:
    ; Initialize RAM counter to 0
    LDI R0, 0
    ST 0x2800, R0

    ; Configure Timer hardware
    ; IO_TIMER_DIVIDER is 0x100A (16-bit). Let's set it to 10 cycles.
    ; We write 0 to 0x100A (High byte) and 10 to 0x100B (Low byte)
    LDI R0, 0
    ST 0x100A, R0 ; Wait, our ST instruction expects a 16-bit write.
    ; Since ST writes a 16-bit value from a register to Addr and Addr+1:
    ; R0 = 0x000A (10)
    LDI R0, 10
    ST 0x100A, R0

    ; Enable Timer (IO_TIMER_CONTROL is 0x1008). Write 1 to enable.
    ; ST writes 16 bits, so writing 0x0001 to 0x1008 writes:
    ; 0x1008 = 0x00, 0x1009 = 0x01
    ; But our timer logic checks 0x1008 == 1.
    ; So we need R0 = 0x0100 to write 0x01 to 0x1008.
    ; Wait, we don't have a LDI that takes 16 bit. We only have 8 bit LDI!
    ; We need to construct 0x0100 in R0:
    LDI R0, 1
    LDI R1, 8
    SHL R0, R1 ; R0 is now 0x0100
    ST 0x1008, R0

    ; Enable CPU Interrupts
    EI

    ; Initialize a loop counter to waste time
    LDI R2, 0
    LDI R3, 1

WAIT_LOOP:
    ADD R2, R3
    LDI R4, 15
    CMP R2, R4
    JZ DONE
    JMP WAIT_LOOP

DONE:
    DI      ; Disable interrupts before halting
    HLT
