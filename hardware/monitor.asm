; =============================================================================
; IBN-5100-A Machine-Code Hex Monitor ROM V1.0 (Bank 1 ROM, .ORG 0x8000)
; Classic 1975 service/hex monitor for inspecting & poking live memory
;
; Commands:
;   D <HEX_ADDR>            - Dump 64 bytes (4x16) of hex starting at address
;   W <HEX_ADDR> <HEX_BYTE> - Write 8-bit hex byte to memory address
;   T <HEX_HZ>              - Test buzzer tone (e.g., T 01B8 = 440 Hz)
;   C                       - Clear CRT screen
;   B                       - Switch to Bank 0 (A-BASIC V1.0)
;   R                       - Return to Executive BIOS Boot Menu
; =============================================================================

.ORG 0x8000

MON_START:
    CALL 0x0040             ; BIOS CLEAR_SCREEN
    LDI16 R1, MSG_TITLE
    CALL 0x004C
    CALL 0x0048
    LDI16 R1, MSG_HELP
    CALL 0x004C
    CALL 0x0048

MON_PROMPT:
    LDI16 R1, MSG_PROMPT
    CALL 0x004C
    LDI16 R0, 0x2900
    ST 0x2802, R0

MON_INPUT_LOOP:
    CALL 0x0050             ; BIOS POLL_KEY -> R0
    LDI R1, 0
    CMP R0, R1
    JZ MON_INPUT_LOOP

    ; Backspace
    LDI R1, 8
    CMP R0, R1
    JZ MON_BS

    ; Enter
    LDI R1, 10
    CMP R0, R1
    JZ MON_EXEC
    LDI R1, 13
    CMP R0, R1
    JZ MON_EXEC

    ; Store char in 0x2900..0x293F
    LD R1, 0x2802
    LDI16 R2, 0x293F
    CMP R1, R2
    JGE MON_INPUT_LOOP

    STR R1, R0
    LDI R2, 1
    ADD R1, R2
    ST 0x2802, R1
    CALL 0x0044
    JMP MON_INPUT_LOOP

MON_BS:
    LD R1, 0x2802
    LDI16 R2, 0x2900
    CMP R1, R2
    JZ MON_BS_BEEP
    LDI R2, 1
    SUB R1, R2
    ST 0x2802, R1
    LD R1, 0x2800
    SUB R1, R2
    LDI R0, ' '
    STR R1, R0
    ST 0x2800, R1
    JMP MON_INPUT_LOOP

MON_BS_BEEP:
    LDI R0, 1
    ST 0x100C, R0
    JMP MON_INPUT_LOOP

MON_EXEC:
    CALL 0x0048             ; NEWLINE
    LDI16 R2, 0x2900
    LD R6, 0x2802
    CALL MON_SKIP_SPACES
    CMP R2, R6
    JZ MON_PROMPT

    ; Read command letter and normalize lowercase -> uppercase
    LDR R0, R2
    LDI R1, 'a'
    CMP R0, R1
    JL MON_CMD_UPPER
    LDI R1, 'z'
    CMP R0, R1
    JG MON_CMD_UPPER
    LDI R1, 32
    SUB R0, R1

MON_CMD_UPPER:
    LDI R1, 1
    ADD R2, R1              ; Consume command letter

    LDI R1, 'D'
    CMP R0, R1
    JZ CMD_DUMP
    LDI R1, 'W'
    CMP R0, R1
    JZ CMD_WRITE
    LDI R1, 'T'
    CMP R0, R1
    JZ CMD_TONE
    LDI R1, 'C'
    CMP R0, R1
    JZ CMD_CLS
    LDI R1, 'B'
    CMP R0, R1
    JZ CMD_BASIC
    LDI R1, 'R'
    CMP R0, R1
    JZ CMD_BIOS

MON_SYNTAX_ERR:
    LDI R0, 1
    ST 0x100C, R0
    LDI16 R1, MSG_ERR
    CALL 0x004C
    CALL 0x0048
    JMP MON_PROMPT

CMD_CLS:
    CALL 0x0040
    JMP MON_PROMPT

CMD_BASIC:
    JMP 0x0058              ; BIOS trampoline -> Bank 0 (A-BASIC) at 0x8000

CMD_BIOS:
    JMP 0x0000

; --- D <HEX_ADDR> : Dump 4 rows x 16 bytes ---
CMD_DUMP:
    CALL PARSE_HEX
    LDI R1, 0
    CMP R9, R1
    JNZ MON_SYNTAX_ERR

    MOV R10, R8             ; R10 = base address
    LDI R11, 4              ; 4 rows
DUMP_ROW_LOOP:
    MOV R8, R10
    CALL PRINT_HEX16
    LDI R0, ':'
    CALL 0x0044

    LDI R12, 16             ; 16 bytes per row
    LDI R13, 1
DUMP_BYTE_LOOP:
    LDI R0, ' '
    CALL 0x0044
    LDR R8, R10
    CALL PRINT_HEX8
    ADD R10, R13
    SUB R12, R13
    LDI R0, 0
    CMP R12, R0
    JNZ DUMP_BYTE_LOOP

    CALL 0x0048             ; NEWLINE
    SUB R11, R13
    LDI R0, 0
    CMP R11, R0
    JNZ DUMP_ROW_LOOP
    JMP MON_PROMPT

; --- W <HEX_ADDR> <HEX_BYTE> : Poke 1 byte into memory ---
CMD_WRITE:
    CALL PARSE_HEX
    LDI R1, 0
    CMP R9, R1
    JNZ MON_SYNTAX_ERR
    MOV R10, R8             ; Target address

    CALL PARSE_HEX
    LDI R1, 0
    CMP R9, R1
    JNZ MON_SYNTAX_ERR

    STR R10, R8
    LDI16 R1, MSG_OK
    CALL 0x004C
    CALL 0x0048
    JMP MON_PROMPT

; --- T <HEX_HZ> : Play test tone on buzzer ---
CMD_TONE:
    CALL PARSE_HEX
    LDI R1, 0
    CMP R9, R1
    JNZ MON_SYNTAX_ERR
    ST 0x100C, R8
    LDI16 R1, MSG_OK
    CALL 0x004C
    CALL 0x0048
    JMP MON_PROMPT

; -----------------------------------------------------------------------------
; Helpers: MON_SKIP_SPACES, PARSE_HEX, PRINT_HEX16, PRINT_HEX8
; -----------------------------------------------------------------------------
MON_SKIP_SPACES:
    PUSH R0
    PUSH R1
    PUSH R3
    LDI R1, ' '
    LDI R3, 1
MSS_LOOP:
    CMP R2, R6
    JZ MSS_DONE
    LDR R0, R2
    CMP R0, R1
    JNZ MSS_DONE
    ADD R2, R3
    JMP MSS_LOOP
MSS_DONE:
    POP R3
    POP R1
    POP R0
    RET

; Parses hex digits at R2 -> R8 (16-bit), R9 = 0 on success, 1 on error
PARSE_HEX:
    PUSH R0
    PUSH R1
    PUSH R3
    PUSH R4

    CALL MON_SKIP_SPACES
    LDI R8, 0
    LDI R9, 1
    LDI R3, 4               ; Shift 4 bits per hex digit
    LDI R4, 1

PH_LOOP:
    CMP R2, R6
    JZ PH_DONE
    LDR R0, R2

    ; '0'..'9'
    LDI R1, '0'
    CMP R0, R1
    JL PH_DONE
    LDI R1, '9'
    CMP R0, R1
    JLE PH_DIGIT

    ; 'A'..'F'
    LDI R1, 'A'
    CMP R0, R1
    JL PH_DONE
    LDI R1, 'F'
    CMP R0, R1
    JLE PH_UPPER

    ; 'a'..'f'
    LDI R1, 'a'
    CMP R0, R1
    JL PH_DONE
    LDI R1, 'f'
    CMP R0, R1
    JG PH_DONE
    LDI R1, 87              ; 'a' - 10
    SUB R0, R1
    JMP PH_ADD

PH_DIGIT:
    LDI R1, '0'
    SUB R0, R1
    JMP PH_ADD

PH_UPPER:
    LDI R1, 55              ; 'A' - 10
    SUB R0, R1

PH_ADD:
    LDI R9, 0
    SHL R8, R3
    OR R8, R0
    ADD R2, R4
    JMP PH_LOOP

PH_DONE:
    POP R4
    POP R3
    POP R1
    POP R0
    RET

PRINT_HEX16:
    PUSH R8
    PUSH R1
    MOV R1, R8
    LDI R8, 8
    SHR R1, R8
    MOV R8, R1
    CALL PRINT_HEX8
    POP R1
    POP R8
    CALL PRINT_HEX8
    RET

PRINT_HEX8:
    PUSH R0
    PUSH R1
    PUSH R2
    PUSH R8

    LDI16 R2, HEX_DIGITS
    MOV R1, R8
    LDI R0, 4
    SHR R1, R0
    LDI R0, 0x0F
    AND R1, R0
    ADD R1, R2
    LDR R0, R1
    CALL 0x0044

    MOV R1, R8
    LDI R0, 0x0F
    AND R1, R0
    ADD R1, R2
    LDR R0, R1
    CALL 0x0044

    POP R8
    POP R2
    POP R1
    POP R0
    RET

; =============================================================================
; Read-Only Data Tables
; =============================================================================
HEX_DIGITS: .ASCIZ "0123456789ABCDEF"
MSG_TITLE:  .ASCIZ "IBN-5100-A MACHINE MONITOR V1.0 (BANK 1)"
MSG_HELP:   .ASCIZ "CMDS: D <ADDR> | W <ADDR> <VAL> | T <HZ> | C | B:BASIC | R:BIOS"
MSG_PROMPT: .ASCIZ "* "
MSG_OK:     .ASCIZ "OK"
MSG_ERR:    .ASCIZ "ERR?"
