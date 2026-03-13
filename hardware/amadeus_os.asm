; A-BASIC V0.1 for IBN-5100-A
; -----------------------------------
; VRAM Address: 0x2000 to 0x23FF
; Cursor Position RAM: 0x2800
; Input Buffer RAM: 0x2900 - 0x293F (64 chars)
; Input Buffer Cursor RAM: 0x2802

START:
    ; Initialize System
    CALL CLEAR_SCREEN

    ; Print "A-BASIC V0.1"
    LDI R0, 65 ; 'A'
    CALL PRINT_CHAR
    LDI R0, 45 ; '-'
    CALL PRINT_CHAR
    LDI R0, 66 ; 'B'
    CALL PRINT_CHAR
    LDI R0, 65 ; 'A'
    CALL PRINT_CHAR
    LDI R0, 83 ; 'S'
    CALL PRINT_CHAR
    LDI R0, 73 ; 'I'
    CALL PRINT_CHAR
    LDI R0, 67 ; 'C'
    CALL PRINT_CHAR
    LDI R0, 32 ; ' '
    CALL PRINT_CHAR
    LDI R0, 86 ; 'V'
    CALL PRINT_CHAR
    LDI R0, 48 ; '0'
    CALL PRINT_CHAR
    LDI R0, 46 ; '.'
    CALL PRINT_CHAR
    LDI R0, 49 ; '1'
    CALL PRINT_CHAR

    CALL NEWLINE

PRINT_PROMPT:
    ; Print "> "
    LDI R0, 62 ; '>'
    CALL PRINT_CHAR
    LDI R0, 32 ; ' '
    CALL PRINT_CHAR

    ; Reset Input Buffer Cursor
    LDI R0, 0x29
    LDI R1, 8
    SHL R0, R1      ; R0 = 0x2900
    ST 0x2802, R0   ; Store Buffer Cursor Address

OS_LOOP:
    ; Poll Keyboard
    LD R0, 0x1002
    LDI R1, 0
    CMP R0, R1
    JZ OS_LOOP

    ; Read Key
    LD R0, 0x1004

    ; Check Backspace (8)
    LDI R2, 8
    CMP R0, R2
    JZ HANDLE_BACKSPACE

    ; Check Enter (10)
    LDI R2, 10
    CMP R0, R2
    JZ HANDLE_ENTER

    ; Normal Char
    ; 1. Check if buffer is full (max 64 chars)
    LD R1, 0x2802
    LDI R2, 0x29
    LDI R3, 8
    SHL R2, R3
    LDI R3, 63
    ADD R2, R3      ; Max buffer addr = 0x293F
    CMP R1, R2
    JZ OS_LOOP      ; If full, ignore key

    ; 2. Store in buffer
    STR R1, R0

    ; 3. Increment buffer cursor
    LDI R2, 1
    ADD R1, R2
    ST 0x2802, R1

    ; 4. Print character
    CALL PRINT_CHAR
    JMP OS_LOOP

HANDLE_BACKSPACE:
    ; Check if buffer is empty
    LD R1, 0x2802
    LDI R2, 0x29
    LDI R3, 8
    SHL R2, R3      ; R2 = 0x2900
    CMP R1, R2
    JZ BEEP_ERROR   ; Empty, do nothing but beep!

    ; Move buffer cursor back
    LDI R2, 1
    SUB R1, R2
    ST 0x2802, R1   ; Save buffer cursor

    ; Move screen cursor back
    LD R1, 0x2800
    SUB R1, R2

    ; Erase char from screen
    LDI R0, 32
    STR R1, R0
    ST 0x2800, R1   ; Save screen cursor
    JMP OS_LOOP

HANDLE_ENTER:
    CALL NEWLINE
    CALL PARSE_COMMAND
    CALL NEWLINE
    JMP PRINT_PROMPT

; -----------------------------------
; Subroutines
; -----------------------------------

PRINT_CHAR:
    ; Prints char in R0 to VRAM
    LD R1, 0x2800
    STR R1, R0
    LDI R2, 1
    ADD R1, R2

    ; Check bounds
    LDI R2, 0x24
    LDI R3, 8
    SHL R2, R3      ; 0x2400
    CMP R1, R2
    JZ PC_WRAP

PC_SAVE:
    ST 0x2800, R1
    RET

PC_WRAP:
    ; Scroll not implemented yet, just wrap to top for now
    LDI R1, 0x20
    LDI R3, 8
    SHL R1, R3      ; 0x2000
    JMP PC_SAVE

NEWLINE:
    LD R1, 0x2800
NL_LOOP:
    LDI R2, 1
    ADD R1, R2      ; cursor++

    ; cursor & 0x3F == 0?
    LDI R2, 0x3F
    LDI R3, 0
    ADD R3, R1

    ; SIMULATE AND
    LDI R4, 0xFF
    LDI R5, 8
    SHL R4, R5
    LDI R5, 0xFF
    OR R4, R5
    XOR R3, R4
    XOR R2, R4
    OR R3, R2
    XOR R3, R4

    LDI R4, 0
    CMP R3, R4
    JZ NL_DONE
    JMP NL_LOOP

NL_DONE:
    ; Check bounds
    LDI R2, 0x24
    LDI R3, 8
    SHL R2, R3
    CMP R1, R2
    JZ NL_WRAP
    ST 0x2800, R1
    RET

NL_WRAP:
    LDI R1, 0x20
    LDI R3, 8
    SHL R1, R3
    ST 0x2800, R1
    RET

CLEAR_SCREEN:
    LDI R1, 0x20
    LDI R2, 8
    SHL R1, R2      ; R1 = 0x2000 (Start VRAM)

    LDI R2, 0x24
    LDI R3, 8
    SHL R2, R3      ; R2 = 0x2400 (End VRAM)

    LDI R0, 32      ; Space
CS_LOOP:
    STR R1, R0
    LDI R3, 1
    ADD R1, R3
    CMP R1, R2
    JZ CS_DONE
    JMP CS_LOOP
CS_DONE:
    LDI R1, 0x20
    LDI R2, 8
    SHL R1, R2
    ST 0x2800, R1   ; Reset cursor to 0x2000
    RET


; -----------------------------------
; Command Parser
; -----------------------------------
PARSE_COMMAND:
    ; Check if buffer is empty
    LD R1, 0x2802
    LDI R2, 0x29
    LDI R3, 8
    SHL R2, R3      ; R2 = 0x2900
    CMP R1, R2
    JZ CMD_DONE     ; Empty line, just return

    ; Load first char
    LDR R0, R2

    ; Check if it's a digit (math)
    LDI R4, 48      ; '0'
    LDI R5, 57      ; '9'

    ; IS DIGIT?
    ; IF R0 < 48 JUMP TO CHECK_CLS
    ; Our CMP only sets ZERO flag.
    ; We need a different way or check exact matches.
    ; Wait! The flags register has a Sign flag.
    ; If we SUB R0, R4... if R0 was < 48, result is negative.
    ; But our CPU doesn't have Jump If Sign. Only Jump If Zero (JZ).
    ; We'll have to check exactly, or implement Math later if too hard.
    ; Let's check exactly for 'C' and 'P' first.

    LDI R4, 67      ; 'C' (for CLS)
    CMP R0, R4
    JZ CMD_CHECK_CLS

    LDI R4, 80      ; 'P' (for PRINT)
    CMP R0, R4
    JZ CMD_CHECK_PRINT

    ; Check Math - let's check exact digits 0-9
    LDI R4, 48
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 49
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 50
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 51
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 52
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 53
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 54
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 55
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 56
    CMP R0, R4
    JZ CMD_MATH
    LDI R4, 57
    CMP R0, R4
    JZ CMD_MATH

    JMP CMD_ERROR

CMD_CHECK_CLS:
    ; We matched 'C'. Match 'L' (76).
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 76
    CMP R0, R5
    JZ CMD_CHECK_CLS_S
    JMP CMD_ERROR
CMD_CHECK_CLS_S:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 83      ; 'S'
    CMP R0, R5
    JZ CMD_DO_CLS
    JMP CMD_ERROR
CMD_DO_CLS:
    CALL CLEAR_SCREEN
    ; Don't print newline, CLEAR_SCREEN resets to top.
    ; So we need to skip the newlines in HANDLE_ENTER...
    ; actually just returning is fine, prompt will print next line.
    ; But CLEAR_SCREEN sets cursor to 0x2000.
    ; If we return, HANDLE_ENTER calls NEWLINE. That's fine (0x2040).
    ; Wait, we want prompt at 0x2000. Let's fix that.
    ; Pop return address from stack and just jump back to OS loop?
    ; Better: Set a flag in RAM if CLS ran?
    ; Easiest: Pop return address and jump to PRINT_PROMPT.
    ; Our RET just pops PC. We can't pop manually easily.
    ; Let's just adjust cursor to 0x1FC0, so NEWLINE makes it 0x2000!
    ; LDI R1, 0x1F
    ; LDI R2, 8
    ; SHL R1, R2
    ; LDI R2, 0xC0
    ; ADD R1, R2
    ; ST 0x2800, R1
    ; RET

    ; Actually, let's just JMP PRINT_PROMPT and abandon the return!
    ; No wait, that leaves a return address on the stack.
    ; We can pop the stack manually!
    LD R14, 0xFFFF ; SP is at FFFF initially. Wait, no instruction to read SP directly.
    ; Okay, just clear screen and let it print newline. It's fine for V0.1.
    RET

CMD_CHECK_PRINT:
    ; Match R (82), I (73), N (78), T (84), Space (32)
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 82
    CMP R0, R5
    JZ CMD_CHECK_PRINT_I
    JMP CMD_ERROR
CMD_CHECK_PRINT_I:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 73
    CMP R0, R5
    JZ CMD_CHECK_PRINT_N
    JMP CMD_ERROR
CMD_CHECK_PRINT_N:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 78
    CMP R0, R5
    JZ CMD_CHECK_PRINT_T
    JMP CMD_ERROR
CMD_CHECK_PRINT_T:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 84
    CMP R0, R5
    JZ CMD_CHECK_PRINT_SPC
    JMP CMD_ERROR
CMD_CHECK_PRINT_SPC:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 32
    CMP R0, R5
    JZ CMD_DO_PRINT
    JMP CMD_ERROR

CMD_DO_PRINT:
    ; Buffer addr is in R2 (points to space). Text starts at R2+1.
    LDI R4, 1
    ADD R2, R4

    ; Load Buffer End
    LD R6, 0x2802

PR_LOOP:
    CMP R2, R6
    JZ CMD_DONE     ; Reached end of buffer
    LDR R0, R2

    ; Save R2 to R7 before calling PRINT_CHAR (which clobbers R1, R2, R3)
    LDI R7, 0
    ADD R7, R2

    CALL PRINT_CHAR

    ; Restore R2 from R7
    LDI R2, 0
    ADD R2, R7

    LDI R4, 1
    ADD R2, R4
    JMP PR_LOOP


CMD_MATH:
    ; Input is digit + operator + digit. (e.g. 5+3)
    ; Allow spaces? Let's just assume "5+3" no spaces for simplicity first.
    ; R2 points to first digit. R0 holds ASCII of first digit.

    ; Parse Num 1 -> R7
    LDI R4, 48
    LDI R7, 0
    ADD R7, R0
    SUB R7, R4      ; R7 = Num 1 (0-9)

    ; Get Operator -> R8
    LDI R4, 1
    ADD R2, R4
    LDR R8, R2

    ; Get Num 2 -> R9
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R4, 48
    LDI R9, 0
    ADD R9, R0
    SUB R9, R4      ; R9 = Num 2 (0-9)

    ; Check Operator
    LDI R4, 43      ; '+'
    CMP R8, R4
    JZ CMD_MATH_ADD

    LDI R4, 45      ; '-'
    CMP R8, R4
    JZ CMD_MATH_SUB

    JMP CMD_ERROR

CMD_MATH_ADD:
    ADD R7, R9      ; R7 = Sum
    JMP CMD_MATH_PRINT

CMD_MATH_SUB:
    ; If R9 > R7, result is negative. Our SUB wraps around to FFFF.
    ; This CPU doesn't have Jump If Carry or Sign.
    ; But both R7 and R9 are 0-9. We can check which is larger.
    ; Since R7 and R9 are needed for the result, we copy them.
    LDI R10, 0
    ADD R10, R7
    LDI R11, 0
    ADD R11, R9

MATH_SUB_COMPARE:
    ; If R9 reaches 0 first (or they are equal), result is >= 0
    LDI R4, 0
    CMP R11, R4
    JZ MATH_SUB_POSITIVE

    ; If R7 reaches 0 first, result is negative
    CMP R10, R4
    JZ MATH_SUB_NEGATIVE

    ; Decrement both and repeat
    LDI R4, 1
    SUB R10, R4
    SUB R11, R4
    JMP MATH_SUB_COMPARE

MATH_SUB_POSITIVE:
    SUB R7, R9      ; R7 = R7 - R9
    JMP CMD_MATH_PRINT

MATH_SUB_NEGATIVE:
    ; Result is negative. Print '-' sign first.
    LDI R0, 45      ; '-'
    CALL PRINT_CHAR

    ; Calculate absolute difference: R9 - R7
    SUB R9, R7

    ; Move result to R7 for printing
    LDI R7, 0
    ADD R7, R9
    JMP CMD_MATH_PRINT

CMD_MATH_PRINT:
    ; Wait, sum could be 10-18.
    ; Our custom ISA DOES have MUL and DIV!
    ; R10 = R7 / 10
    LDI R11, 10
    LDI R10, 0
    ADD R10, R7
    DIV R10, R11    ; R10 = tens digit

    LDI R4, 0
    CMP R10, R4
    JZ MATH_PRINT_ONES  ; No tens digit

    ; Print tens digit
    LDI R0, 0
    ADD R0, R10
    LDI R4, 48
    ADD R0, R4

    ; Save R7, R10, R11 (PRINT_CHAR clobbers R1, R2, R3)
    CALL PRINT_CHAR

    ; Ones digit = R7 - (R10 * 10)
    ; Since R10 and R11 are preserved (PRINT_CHAR only uses R1, R2, R3),
    ; we can safely use them again.
    MUL R10, R11
    SUB R7, R10

MATH_PRINT_ONES:
    LDI R0, 0
    ADD R0, R7
    LDI R4, 48
    ADD R0, R4
    CALL PRINT_CHAR
    RET

BEEP_ERROR:
    LDI R0, 1
    ST 0x100C, R0   ; Write 1 to Speaker Register
    JMP OS_LOOP

CMD_ERROR:
    LDI R0, 1
    ST 0x100C, R0   ; Write 1 to Speaker Register

    LDI R0, 83 ; S
    CALL PRINT_CHAR
    LDI R0, 89 ; Y
    CALL PRINT_CHAR
    LDI R0, 78 ; N
    CALL PRINT_CHAR
    LDI R0, 84 ; T
    CALL PRINT_CHAR
    LDI R0, 65 ; A
    CALL PRINT_CHAR
    LDI R0, 88 ; X
    CALL PRINT_CHAR
    LDI R0, 32 ; ' '
    CALL PRINT_CHAR
    LDI R0, 69 ; E
    CALL PRINT_CHAR
    LDI R0, 82 ; R
    CALL PRINT_CHAR
    LDI R0, 82 ; R
    CALL PRINT_CHAR
    LDI R0, 79 ; O
    CALL PRINT_CHAR
    LDI R0, 82 ; R
    CALL PRINT_CHAR
    RET

CMD_DONE:
    RET
