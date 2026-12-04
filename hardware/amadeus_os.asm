; =============================================================================
; A-BASIC (Amadeus BASIC) V1.0 for IBN-5100-A (Rev 2.0)
; Runs from Bank 0 Language ROS at 0x8000 - 0xFFFF (32 KB Read-Only)
;
; BIOS Jump Table (in 4 KB Executive ROS at 0x0000 - 0x0FFF):
;   0x0040  CLEAR_SCREEN
;   0x0044  PRINT_CHAR    (R0 = ASCII char)
;   0x0048  NEWLINE
;   0x004C  PRINT_STR     (R1 = ptr to null-terminated string)
;   0x0050  POLL_KEY      (-> R0 = ASCII key or 0)
;
; Fixed RAM Memory Map (0x2800 - 0x7FFF):
;   0x2800  Cursor VRAM address (BIOS)
;   0x2802  Input Buffer End pointer (0x2900..0x293F)
;   0x2804  LET target variable/element address
;   0x2806  FOR Stack Pointer (0x2C00..0x2C40, 8 frames x 8 bytes)
;   0x2808  Program Free Memory Pointer (starts at 0x3000, max 0x5000)
;   0x280A  Program Start Pointer (0x0000 = empty)
;   0x280C  Run Mode Flag (0 = REPL, 1 = Running, 2 = Input Wait)
;   0x280E  Run Next Line Pointer
;   0x2810  INPUT target variable address
;   0x2812  LFSR Random Seed (16-bit, init 0xDEAD)
;   0x2814  Array Pool Next Free Pointer (starts at 0x5000, max 0x6000)
;   0x2816  IF LHS temp (16-bit)
;   0x2818  IF Operator temp (1:=, 2:<, 3:>, 4:<=, 5:>=, 6:<>)
;   0x281A  GOSUB Stack Pointer (0x2C40..0x2C80, 32 frames x 2 bytes)
;   0x281C  FOR temp variable address
;   0x281E  FOR temp limit value
;   0x2820  60 Hz System Timer Tick Counter (BIOS ISR)
;   0x2900 - 0x293F  Input Line Buffer (64 bytes)
;   0x2A00 - 0x2A1F  ITOA Digit Scratch Buffer (32 bytes)
;   0x2B00 - 0x2B33  Scalar Variables A-Z (26 x 2 bytes = 52 bytes)
;   0x2B34 - 0x2B9B  Array Metadata A-Z (26 x 4 bytes: [Size: u16, Ptr: u16])
;   0x2C00 - 0x2C3F  FOR Loop Stack (8 nested loops x [VarAddr, Limit, Step, BodyPtr])
;   0x2C40 - 0x2C7F  GOSUB Return Stack (32 nested calls x [NextLinePtr])
;   0x3000 - 0x4FFF  Program Line Storage (8 KB sorted linked list)
;   0x5000 - 0x5FFF  Array Data Pool (4 KB = 2,048 signed 16-bit integers)
;   0x6000 - 0x7FFE  Hardware Stack (8 KB, SP resets to 0x7FFE)
; =============================================================================

.ORG 0x8000

START:
    CALL 0x0040             ; BIOS CLEAR_SCREEN
    CALL RESET_STATE

    ; Print boot banner
    LDI16 R1, MSG_BANNER
    CALL 0x004C             ; BIOS PRINT_STR
    CALL 0x0048             ; BIOS NEWLINE

PRINT_PROMPT:
    LDI16 R1, MSG_PROMPT
    CALL 0x004C             ; Print "> "

    ; Reset input buffer cursor to 0x2900
    LDI16 R0, 0x2900
    ST 0x2802, R0

; -----------------------------------------------------------------------------
; Main OS Loop
; -----------------------------------------------------------------------------
OS_LOOP:
    ; If Run Mode == 1, execute next program line
    LD R0, 0x280C
    LDI R1, 1
    CMP R0, R1
    JZ RUN_NEXT_LINE

    ; Poll keyboard (non-blocking)
    CALL 0x0050             ; BIOS POLL_KEY -> R0
    LDI R1, 0
    CMP R0, R1
    JZ OS_LOOP

    ; Backspace (0x08)
    LDI R1, 8
    CMP R0, R1
    JZ HANDLE_BACKSPACE

    ; Enter ('\n' = 10 or '\r' = 13)
    LDI R1, 10
    CMP R0, R1
    JZ HANDLE_ENTER
    LDI R1, 13
    CMP R0, R1
    JZ HANDLE_ENTER

    ; Normal character: check buffer capacity (max 63 chars -> 0x293F)
    LD R1, 0x2802
    LDI16 R2, 0x293F
    CMP R1, R2
    JGE OS_LOOP

    ; Store in input buffer & advance cursor
    STR R1, R0
    LDI R2, 1
    ADD R1, R2
    ST 0x2802, R1

    ; Echo to CRT
    CALL 0x0044             ; BIOS PRINT_CHAR
    JMP OS_LOOP

HANDLE_BACKSPACE:
    LD R1, 0x2802
    LDI16 R2, 0x2900
    CMP R1, R2
    JZ BACKSPACE_BEEP

    LDI R2, 1
    SUB R1, R2
    ST 0x2802, R1

    LD R1, 0x2800
    SUB R1, R2
    LDI R0, ' '
    STR R1, R0
    ST 0x2800, R1
    JMP OS_LOOP

BACKSPACE_BEEP:
    LDI R0, 1
    ST 0x100C, R0           ; Buzzer beep
    JMP OS_LOOP

HANDLE_ENTER:
    CALL 0x0048             ; BIOS NEWLINE

    ; Check if waiting for INPUT (Run Mode == 2)
    LD R0, 0x280C
    LDI R1, 2
    CMP R0, R1
    JZ HANDLE_INPUT_SUBMIT

    CALL PARSE_COMMAND

    ; If we entered RUN mode (1) or INPUT wait (2), return to OS_LOOP without prompt
    LD R0, 0x280C
    LDI R1, 0
    CMP R0, R1
    JNZ OS_LOOP

    JMP PRINT_PROMPT

HANDLE_INPUT_SUBMIT:
    LDI16 R2, 0x2900
    LD R6, 0x2802
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ INPUT_ERR

    ; Store parsed value into target variable
    LD R4, 0x2810
    STW R4, R8

    ; Resume program execution (Run Mode = 1)
    LDI R4, 1
    ST 0x280C, R4
    JMP OS_LOOP

INPUT_ERR:
    CALL REPORT_ERROR
    JMP PRINT_PROMPT

; -----------------------------------------------------------------------------
; Reset Variables, Arrays, Stacks, Program Memory & RNG Seed
; -----------------------------------------------------------------------------
RESET_STATE:
    PUSH R0
    PUSH R1
    PUSH R2
    PUSH R3

    ; Zero variables A-Z + array metadata (0x2B00 .. 0x2B9C)
    LDI16 R1, 0x2B00
    LDI16 R2, 0x2B9C
    LDI R0, 0
    LDI R3, 2
RS_ZERO_LOOP:
    CMP R1, R2
    JZ RS_ZERO_DONE
    STW R1, R0
    ADD R1, R3
    JMP RS_ZERO_LOOP
RS_ZERO_DONE:
    ; Program Free Pointer = 0x3000, Program Start = 0x0000
    LDI16 R0, 0x3000
    ST 0x2808, R0
    LDI R0, 0
    ST 0x280A, R0
    ST 0x280C, R0
    ST 0x280E, R0

    ; FOR Stack = 0x2C00, GOSUB Stack = 0x2C40
    LDI16 R0, 0x2C00
    ST 0x2806, R0
    LDI16 R0, 0x2C40
    ST 0x281A, R0

    ; Array Data Pool Free Pointer = 0x5000
    LDI16 R0, 0x5000
    ST 0x2814, R0

    ; LFSR Seed = 0xDEAD
    LDI16 R0, 0xDEAD
    ST 0x2812, R0

    POP R3
    POP R2
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; Program Execution Loop (Run Mode == 1)
; Node format: [LineNo: u16] [NextPtr: u16] [ASCII text...] [0x00]
; -----------------------------------------------------------------------------
RUN_NEXT_LINE:
    LD R4, 0x280E
    LDI R0, 0
    CMP R4, R0
    JZ RUN_FINISH

    ; Advance Run Next Line Pointer to Node.NextPtr (offset +2)
    LDI R5, 2
    ADD R4, R5
    LDW R6, R4
    ST 0x280E, R6

    ; Copy line text (offset +4) into input buffer 0x2900
    ADD R4, R5              ; R4 = Node + 4
    LDI16 R7, 0x2900
    LDI R1, 1
    LDI R3, 0
RUN_COPY_LOOP:
    LDR R0, R4
    CMP R0, R3
    JZ RUN_EXECUTE
    STR R7, R0
    ADD R4, R1
    ADD R7, R1
    JMP RUN_COPY_LOOP

RUN_EXECUTE:
    ST 0x2802, R7
    CALL PARSE_COMMAND

    ; If END or an error halted Run Mode (0x280C == 0), return to prompt
    LD R0, 0x280C
    LDI R1, 0
    CMP R0, R1
    JZ PRINT_PROMPT

    JMP OS_LOOP

RUN_FINISH:
    LDI R0, 0
    ST 0x280C, R0
    JMP PRINT_PROMPT

; -----------------------------------------------------------------------------
; Command Parser & Dispatcher
; -----------------------------------------------------------------------------
PARSE_COMMAND:
    LDI16 R2, 0x2900
    LD R6, 0x2802
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_RET

CMD_DISPATCH:
    ; 1. Leading digit ('0'..'9') -> Insert / Replace / Delete numbered line
    LDR R0, R2
    LDI R1, '0'
    CMP R0, R1
    JL CMD_CHECK_KEYWORDS
    LDI R1, '9'
    CMP R0, R1
    JLE CMD_EDIT_LINE

CMD_CHECK_KEYWORDS:
    LDI16 R1, KW_REM
    CALL MATCH_KEYWORD
    JNZ CMD_RET             ; Comment line: ignore rest of line

    LDI16 R1, KW_PRINT
    CALL MATCH_KEYWORD
    JNZ CMD_DO_PRINT

    LDI16 R1, KW_LET
    CALL MATCH_KEYWORD
    JNZ CMD_DO_LET

    LDI16 R1, KW_IF
    CALL MATCH_KEYWORD
    JNZ CMD_DO_IF

    LDI16 R1, KW_FOR
    CALL MATCH_KEYWORD
    JNZ CMD_DO_FOR

    LDI16 R1, KW_NEXT
    CALL MATCH_KEYWORD
    JNZ CMD_DO_NEXT

    LDI16 R1, KW_GOSUB
    CALL MATCH_KEYWORD
    JNZ CMD_DO_GOSUB

    LDI16 R1, KW_RETURN
    CALL MATCH_KEYWORD
    JNZ CMD_DO_RETURN

    LDI16 R1, KW_GOTO
    CALL MATCH_KEYWORD
    JNZ CMD_DO_GOTO

    LDI16 R1, KW_END
    CALL MATCH_KEYWORD
    JNZ CMD_DO_END

    LDI16 R1, KW_LOCATE
    CALL MATCH_KEYWORD
    JNZ CMD_DO_LOCATE

    LDI16 R1, KW_WAIT
    CALL MATCH_KEYWORD
    JNZ CMD_DO_WAIT

    LDI16 R1, KW_BEEP
    CALL MATCH_KEYWORD
    JNZ CMD_DO_BEEP

    LDI16 R1, KW_INPUT
    CALL MATCH_KEYWORD
    JNZ CMD_DO_INPUT

    LDI16 R1, KW_DIM
    CALL MATCH_KEYWORD
    JNZ CMD_DO_DIM

    LDI16 R1, KW_LIST
    CALL MATCH_KEYWORD
    JNZ CMD_DO_LIST

    LDI16 R1, KW_RUN
    CALL MATCH_KEYWORD
    JNZ CMD_DO_RUN

    LDI16 R1, KW_CLS
    CALL MATCH_KEYWORD
    JNZ CMD_DO_CLS

    LDI16 R1, KW_NEW
    CALL MATCH_KEYWORD
    JNZ CMD_DO_NEW

    LDI16 R1, KW_CSAVE
    CALL MATCH_KEYWORD
    JNZ CMD_DO_CSAVE

    LDI16 R1, KW_CLOAD
    CALL MATCH_KEYWORD
    JNZ CMD_DO_CLOAD

    ; Otherwise: evaluate as immediate expression and print result
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    CALL SKIP_SPACES
    CMP R2, R6
    JNZ CMD_SYNTAX_ERR
    CALL ITOA
    CALL 0x0048             ; NEWLINE
CMD_RET:
    RET

CMD_SYNTAX_ERR:
    LDI R9, 1
CMD_REPORT_ERR:
    CALL REPORT_ERROR
    RET

; -----------------------------------------------------------------------------
; Helper: MATCH_KEYWORD
; Checks if buffer at R2 matches null-terminated keyword at R1, followed by
; end-of-line or space (' ').
; On match: advances R2 past keyword, sets Z=0 (JNZ taken).
; On mismatch: preserves R2, sets Z=1 (JZ taken).
; -----------------------------------------------------------------------------
MATCH_KEYWORD:
    PUSH R1
    PUSH R3
    PUSH R4
    PUSH R5
    PUSH R7

    MOV R3, R2
    LDI R7, 1
    LDI R5, 0
MK_LOOP:
    LDR R4, R1
    CMP R4, R5
    JZ MK_END_OF_KW

    CMP R3, R6
    JZ MK_FAIL

    LDR R0, R3
    CMP R0, R4
    JNZ MK_FAIL

    ADD R1, R7
    ADD R3, R7
    JMP MK_LOOP

MK_END_OF_KW:
    CMP R3, R6
    JZ MK_OK
    LDR R0, R3
    LDI R4, ' '
    CMP R0, R4
    JNZ MK_FAIL

MK_OK:
    MOV R2, R3
    LDI R0, 1
    CMP R0, R5              ; Z = 0 (match)
    JMP MK_EXIT

MK_FAIL:
    LDI R0, 0
    CMP R0, R5              ; Z = 1 (no match)

MK_EXIT:
    POP R7
    POP R5
    POP R4
    POP R3
    POP R1
    RET

; -----------------------------------------------------------------------------
; Helper: SKIP_SPACES (advances R2 past ASCII ' '; preserves other registers)
; -----------------------------------------------------------------------------
SKIP_SPACES:
    PUSH R0
    PUSH R1
    PUSH R3
    LDI R1, ' '
    LDI R3, 1
SS_LOOP:
    CMP R2, R6
    JZ SS_DONE
    LDR R0, R2
    CMP R0, R1
    JNZ SS_DONE
    ADD R2, R3
    JMP SS_LOOP
SS_DONE:
    POP R3
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; Helper: PARSE_LETTER
; Reads uppercase letter 'A'-'Z' at R2, returns index 0..25 in R5 and advances R2.
; Sets R9 = 0 on success, 1 on error.
; -----------------------------------------------------------------------------
PARSE_LETTER:
    PUSH R0
    PUSH R1
    CMP R2, R6
    JZ PL_ERR
    LDR R0, R2
    LDI R1, 'A'
    CMP R0, R1
    JL PL_ERR
    LDI R1, 'Z'
    CMP R0, R1
    JG PL_ERR

    MOV R5, R0
    LDI R1, 'A'
    SUB R5, R1
    LDI R1, 1
    ADD R2, R1
    LDI R9, 0
    POP R1
    POP R0
    RET
PL_ERR:
    LDI R9, 1
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; CLS, NEW, END Commands
; -----------------------------------------------------------------------------
CMD_DO_CLS:
    CALL 0x0040             ; BIOS CLEAR_SCREEN
    RET

CMD_DO_NEW:
    CALL RESET_STATE
    RET

CMD_DO_END:
    LDI R0, 0
    ST 0x280C, R0           ; Halt RUN mode cleanly
    RET

; -----------------------------------------------------------------------------
; LOCATE Command: LOCATE <col_expr>, <row_expr>
; Positions CRT cursor at column X (0..63), row Y (0..15)
; -----------------------------------------------------------------------------
CMD_DO_LOCATE:
    CALL EVAL_EXPR          ; R8 = X (col)
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR

    ; Validate 0 <= X < 64
    CMP R8, R4
    JL CMD_SYNTAX_ERR
    LDI R4, 64
    CMP R8, R4
    JGE CMD_SYNTAX_ERR
    PUSH R8                 ; Save X

    ; Expect ','
    CALL SKIP_SPACES
    CMP R2, R6
    JZ LOCATE_ERR_POP
    LDR R0, R2
    LDI R1, ','
    CMP R0, R1
    JNZ LOCATE_ERR_POP
    LDI R1, 1
    ADD R2, R1              ; Consume ','

    CALL EVAL_EXPR          ; R8 = Y (row)
    LDI R4, 0
    CMP R9, R4
    JNZ LOCATE_REPORT_POP

    ; Validate 0 <= Y < 16
    CMP R8, R4
    JL LOCATE_ERR_POP
    LDI R4, 16
    CMP R8, R4
    JGE LOCATE_ERR_POP

    ; Cursor = 0x2000 + Y * 64 + X
    LDI R1, 6
    SHL R8, R1              ; Y * 64
    POP R0                  ; Restore X
    ADD R8, R0
    LDI16 R1, 0x2000
    ADD R8, R1
    ST 0x2800, R8
    RET

LOCATE_ERR_POP:
    POP R0
    JMP CMD_SYNTAX_ERR
LOCATE_REPORT_POP:
    POP R0
    JMP CMD_REPORT_ERR

; -----------------------------------------------------------------------------
; WAIT Command: WAIT <ticks_expr>
; Pauses for N ticks of the 60 Hz BIOS hardware timer (0x2820)
; -----------------------------------------------------------------------------
CMD_DO_WAIT:
    CALL EVAL_EXPR          ; R8 = ticks
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    CMP R8, R4
    JLE CMD_RET             ; WAIT <= 0 returns immediately

    LD R10, 0x2820          ; Start tick
    ADD R10, R8             ; Target tick (wrapping 16-bit)
WAIT_TICK_LOOP:
    LD R11, 0x2820
    SUB R11, R10            ; Signed (now - target) >= 0 means reached!
    LDI R4, 0
    CMP R11, R4
    JL WAIT_TICK_LOOP
    RET

; -----------------------------------------------------------------------------
; BEEP Command: BEEP [<tone_expr>]
; Writes frequency/tone value (default 1) to IO_BUZZER_CTRL (0x100C)
; -----------------------------------------------------------------------------
CMD_DO_BEEP:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ BEEP_DEFAULT
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    ST 0x100C, R8
    RET
BEEP_DEFAULT:
    LDI R0, 1
    ST 0x100C, R0
    RET

; -----------------------------------------------------------------------------
; PRINT Command: Mixed strings & expressions separated by ';' or ','
;   PRINT "SCORE: "; S
;   PRINT "X="; X; " Y="; Y;   (trailing ';' suppresses newline)
;   PRINT                      (prints blank line)
; -----------------------------------------------------------------------------
CMD_DO_PRINT:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ PRINT_JUST_NL

PRINT_ITEM_LOOP:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ PRINT_JUST_NL

    LDR R0, R2
    LDI R1, 34              ; '"'
    CMP R0, R1
    JZ PRINT_STR_ITEM

    ; Expression item
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    CALL ITOA
    JMP PRINT_AFTER_ITEM

PRINT_STR_ITEM:
    LDI R1, 1
    ADD R2, R1              ; Consume opening '"'
    LDI R3, 34              ; Closing '"'
PSI_LOOP:
    CMP R2, R6
    JZ PRINT_AFTER_ITEM
    LDR R0, R2
    CMP R0, R3
    JZ PSI_CLOSE_QUOTE
    CALL 0x0044             ; BIOS PRINT_CHAR
    ADD R2, R1
    JMP PSI_LOOP
PSI_CLOSE_QUOTE:
    ADD R2, R1              ; Consume closing '"'

PRINT_AFTER_ITEM:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ PRINT_JUST_NL

    LDR R0, R2
    LDI R1, ';'
    CMP R0, R1
    JZ PRINT_SEMI
    LDI R1, ','
    CMP R0, R1
    JZ PRINT_COMMA
    JMP CMD_SYNTAX_ERR

PRINT_SEMI:
    LDI R1, 1
    ADD R2, R1              ; Consume ';'
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_RET              ; Trailing ';' suppresses newline!
    JMP PRINT_ITEM_LOOP

PRINT_COMMA:
    LDI R1, 1
    ADD R2, R1              ; Consume ','
    LDI R0, ' '
    CALL 0x0044             ; Print space separator
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_RET              ; Trailing ',' suppresses newline!
    JMP PRINT_ITEM_LOOP

PRINT_JUST_NL:
    CALL 0x0048             ; BIOS NEWLINE
    RET

; -----------------------------------------------------------------------------
; LET Command: LET X = <expr>  OR  LET X(<idx_expr>) = <expr>
; -----------------------------------------------------------------------------
CMD_DO_LET:
    CALL SKIP_SPACES
    CALL PARSE_LETTER
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_SYNTAX_ERR

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_SYNTAX_ERR

    LDR R0, R2
    LDI R1, '('
    CMP R0, R1
    JZ LET_ARRAY_TARGET

    LDI R1, 2
    MUL R5, R1
    LDI16 R4, 0x2B00
    ADD R4, R5
    ST 0x2804, R4
    JMP LET_EXPECT_EQ

LET_ARRAY_TARGET:
    LDI R1, 1
    ADD R2, R1
    PUSH R5
    CALL EVAL_EXPR
    POP R5
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_SYNTAX_ERR
    LDR R0, R2
    LDI R1, ')'
    CMP R0, R1
    JNZ CMD_SYNTAX_ERR
    LDI R1, 1
    ADD R2, R1

    CALL RESOLVE_ARRAY_ELEM
    LDI R1, 0
    CMP R9, R1
    JNZ CMD_REPORT_ERR
    ST 0x2804, R4

LET_EXPECT_EQ:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_SYNTAX_ERR
    LDR R0, R2
    LDI R1, '='
    CMP R0, R1
    JNZ CMD_SYNTAX_ERR
    LDI R1, 1
    ADD R2, R1

    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR

    LD R4, 0x2804
    STW R4, R8
    RET

; -----------------------------------------------------------------------------
; Helper: RESOLVE_ARRAY_ELEM
; Input:  R5 = array letter (0..25), R8 = signed element index
; Output: R4 = 16-bit RAM address of element, R9 = 0 (OK) or 4 (ARRAY INDEX ERROR)
; -----------------------------------------------------------------------------
RESOLVE_ARRAY_ELEM:
    PUSH R0
    PUSH R1
    PUSH R3
    PUSH R5

    LDI R0, 0
    CMP R8, R0
    JL RAE_OOB

    LDI R1, 4
    MUL R5, R1
    LDI16 R3, 0x2B34
    ADD R3, R5

    LDW R0, R3
    CMP R8, R0
    JGE RAE_OOB

    LDI R1, 2
    ADD R3, R1
    LDW R4, R3

    MOV R0, R8
    MUL R0, R1
    ADD R4, R0
    LDI R9, 0
    JMP RAE_EXIT

RAE_OOB:
    LDI R9, 4
RAE_EXIT:
    POP R5
    POP R3
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; DIM Command: DIM X(<size_expr>)
; -----------------------------------------------------------------------------
CMD_DO_DIM:
    CALL SKIP_SPACES
    CALL PARSE_LETTER
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_SYNTAX_ERR

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_SYNTAX_ERR
    LDR R0, R2
    LDI R1, '('
    CMP R0, R1
    JNZ CMD_SYNTAX_ERR
    LDI R1, 1
    ADD R2, R1

    PUSH R5
    CALL EVAL_EXPR
    POP R5
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR

    LDI R0, 0
    CMP R8, R0
    JLE CMD_SYNTAX_ERR
    LDI16 R0, 256
    CMP R8, R0
    JG CMD_SYNTAX_ERR

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_SYNTAX_ERR
    LDR R0, R2
    LDI R1, ')'
    CMP R0, R1
    JNZ CMD_SYNTAX_ERR
    LDI R1, 1
    ADD R2, R1

    LD R10, 0x2814
    MOV R11, R8
    LDI R1, 2
    MUL R11, R1
    MOV R12, R10
    ADD R12, R11
    LDI16 R0, 0x6000
    CMP R12, R0
    JG DIM_OOM

    ST 0x2814, R12

    MOV R13, R10
    LDI R0, 0
    LDI R1, 2
DIM_ZERO_LOOP:
    CMP R13, R12
    JZ DIM_STORE_META
    STW R13, R0
    ADD R13, R1
    JMP DIM_ZERO_LOOP

DIM_STORE_META:
    LDI R1, 4
    MUL R5, R1
    LDI16 R4, 0x2B34
    ADD R4, R5
    STW R4, R8
    LDI R1, 2
    ADD R4, R1
    STW R4, R10
    RET

DIM_OOM:
    LDI R9, 4
    CALL REPORT_ERROR
    RET

; -----------------------------------------------------------------------------
; Sorted Line Editing: Insert, Replace, or Delete (bare line number)
; Node format: [LineNo: u16][NextPtr: u16][String...][0x00]
; -----------------------------------------------------------------------------
CMD_EDIT_LINE:
    CALL EVAL_ATOM          ; R8 = line number
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_SYNTAX_ERR

    CALL SKIP_SPACES
    CMP R2, R6
    JZ EDIT_DELETE_LINE     ; Bare line number -> delete line!

    ; Allocate new node at Program Free Pointer (0x2808)
    LD R14, 0x2808
    MOV R13, R14            ; R13 = new node address

    STW R14, R8             ; Node.LineNo = R8
    LDI R1, 2
    ADD R14, R1
    LDI R0, 0
    STW R14, R0             ; Node.NextPtr = 0
    ADD R14, R1             ; R14 = Node + 4

    ; Copy text string
    LDI R1, 1
EDIT_COPY_LOOP:
    CMP R2, R6
    JZ EDIT_COPY_DONE
    LDR R0, R2
    STR R14, R0
    ADD R2, R1
    ADD R14, R1
    JMP EDIT_COPY_LOOP

EDIT_COPY_DONE:
    LDI R0, 0
    STR R14, R0
    ADD R14, R1

    ; Align Free Pointer to 2 bytes
    MOV R0, R14
    LDI R1, 1
    AND R0, R1
    JZ EDIT_ALIGNED
    ADD R14, R1
EDIT_ALIGNED:
    ST 0x2808, R14

    ; Sorted insert / replace in linked list (head at 0x280A)
    LDI R10, 0              ; prev = NULL
    LD R11, 0x280A          ; curr = head
    LDI R0, 0
    LDI R1, 2

EDIT_WALK:
    CMP R11, R0
    JZ EDIT_LINK_END        ; Reached end of list

    LDW R4, R11             ; R4 = curr.LineNo
    CMP R4, R8
    JZ EDIT_REPLACE         ; Exact match -> replace curr
    JG EDIT_INSERT_BEFORE   ; curr.LineNo > new -> insert before curr

    ; Advance: prev = curr, curr = curr.NextPtr
    MOV R10, R11
    MOV R5, R11
    ADD R5, R1
    LDW R11, R5
    JMP EDIT_WALK

EDIT_REPLACE:
    ; new.NextPtr = curr.NextPtr
    MOV R5, R11
    ADD R5, R1
    LDW R4, R5              ; R4 = curr.NextPtr
    MOV R5, R13
    ADD R5, R1
    STW R5, R4
    JMP EDIT_HOOK_PREV

EDIT_INSERT_BEFORE:
    ; new.NextPtr = curr
    MOV R5, R13
    ADD R5, R1
    STW R5, R11
    JMP EDIT_HOOK_PREV

EDIT_LINK_END:
    ; new.NextPtr is already 0
EDIT_HOOK_PREV:
    CMP R10, R0
    JZ EDIT_SET_HEAD
    MOV R5, R10
    ADD R5, R1
    STW R5, R13
    RET
EDIT_SET_HEAD:
    ST 0x280A, R13
    RET

EDIT_DELETE_LINE:
    LDI R10, 0              ; prev = NULL
    LD R11, 0x280A          ; curr = head
    LDI R0, 0
    LDI R1, 2
DEL_WALK:
    CMP R11, R0
    JZ CMD_RET              ; Not found, nothing to delete
    LDW R4, R11
    CMP R4, R8
    JZ DEL_FOUND
    MOV R10, R11
    MOV R5, R11
    ADD R5, R1
    LDW R11, R5
    JMP DEL_WALK

DEL_FOUND:
    MOV R5, R11
    ADD R5, R1
    LDW R4, R5              ; R4 = curr.NextPtr
    CMP R10, R0
    JZ DEL_HEAD
    MOV R5, R10
    ADD R5, R1
    STW R5, R4
    RET
DEL_HEAD:
    ST 0x280A, R4
    RET

; -----------------------------------------------------------------------------
; LIST & RUN Commands
; -----------------------------------------------------------------------------
CMD_DO_LIST:
    LD R14, 0x280A
    LDI R0, 0
LIST_LOOP:
    CMP R14, R0
    JZ CMD_RET

    LDW R8, R14
    CALL ITOA
    LDI R0, ' '
    CALL 0x0044

    LDI R1, 2
    ADD R14, R1
    LDW R13, R14

    ADD R14, R1
    MOV R1, R14
    CALL 0x004C
    CALL 0x0048

    MOV R14, R13
    LDI R0, 0
    JMP LIST_LOOP

CMD_DO_RUN:
    LD R4, 0x280A
    LDI R0, 0
    CMP R4, R0
    JZ CMD_RET

    ; Reset FOR & GOSUB stacks for clean run
    LDI16 R0, 0x2C00
    ST 0x2806, R0
    LDI16 R0, 0x2C40
    ST 0x281A, R0

    ST 0x280E, R4
    LDI R4, 1
    ST 0x280C, R4
    RET

; -----------------------------------------------------------------------------
; Helper: FIND_LINE_NODE
; Input:  R10 = target line number
; Output: R14 = node address (or 0 if not found)
; -----------------------------------------------------------------------------
FIND_LINE_NODE:
    PUSH R0
    PUSH R1
    PUSH R8
    LD R14, 0x280A
    LDI R0, 0
    LDI R1, 2
FLN_LOOP:
    CMP R14, R0
    JZ FLN_DONE
    LDW R8, R14
    CMP R8, R10
    JZ FLN_DONE
    ADD R14, R1
    LDW R14, R14
    JMP FLN_LOOP
FLN_DONE:
    POP R8
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; GOTO, GOSUB & RETURN Commands
; -----------------------------------------------------------------------------
CMD_DO_GOTO:
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR

    MOV R10, R8
    CALL FIND_LINE_NODE
    LDI R0, 0
    CMP R14, R0
    JZ GOTO_LINE_ERR

    ST 0x280E, R14
    LDI R4, 1
    ST 0x280C, R4
    RET

CMD_DO_GOSUB:
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR

    MOV R10, R8
    CALL FIND_LINE_NODE
    LDI R0, 0
    CMP R14, R0
    JZ GOTO_LINE_ERR

    ; Push current Next Line Pointer (0x280E) onto GOSUB stack (0x2C40..0x2C80)
    LD R4, 0x281A
    LDI16 R5, 0x2C80
    CMP R4, R5
    JGE STACK_ERR

    LD R3, 0x280E
    STW R4, R3
    LDI R1, 2
    ADD R4, R1
    ST 0x281A, R4

    ; Jump to subroutine
    ST 0x280E, R14
    LDI R4, 1
    ST 0x280C, R4
    RET

CMD_DO_RETURN:
    LD R4, 0x281A
    LDI16 R5, 0x2C40
    CMP R4, R5
    JLE STACK_ERR

    LDI R1, 2
    SUB R4, R1
    ST 0x281A, R4
    LDW R3, R4
    ST 0x280E, R3
    RET

GOTO_LINE_ERR:
    LDI R9, 5               ; LINE ERROR
    CALL REPORT_ERROR
    RET

STACK_ERR:
    LDI R9, 6               ; STACK ERROR
    CALL REPORT_ERROR
    RET

; -----------------------------------------------------------------------------
; FOR & NEXT Commands
;   FOR I = <start> TO <limit> [STEP <step>]
;   NEXT [I]
; FOR Stack frame (8 bytes): [VarAddr: u16, Limit: u16, Step: u16, BodyPtr: u16]
; -----------------------------------------------------------------------------
CMD_DO_FOR:
    CALL SKIP_SPACES
    CALL PARSE_LETTER       ; R5 = 0..25
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_SYNTAX_ERR

    LDI R1, 2
    MUL R5, R1
    LDI16 R4, 0x2B00
    ADD R4, R5
    ST 0x281C, R4           ; Save VarAddr

    ; Expect '='
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_SYNTAX_ERR
    LDR R0, R2
    LDI R1, '='
    CMP R0, R1
    JNZ CMD_SYNTAX_ERR
    LDI R1, 1
    ADD R2, R1

    ; Evaluate start value & store in loop variable
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    LD R4, 0x281C
    STW R4, R8

    ; Expect TO
    CALL SKIP_SPACES
    LDI16 R1, KW_TO
    CALL MATCH_KEYWORD
    JZ CMD_SYNTAX_ERR

    ; Evaluate limit
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    ST 0x281E, R8           ; Save Limit

    ; Optional STEP (default = 1)
    LDI R10, 1
    CALL SKIP_SPACES
    CMP R2, R6
    JZ FOR_PUSH_FRAME

    LDI16 R1, KW_STEP
    CALL MATCH_KEYWORD
    JZ CMD_SYNTAX_ERR

    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    CMP R8, R4
    JZ CMD_SYNTAX_ERR       ; STEP 0 not allowed
    MOV R10, R8             ; R10 = Step

FOR_PUSH_FRAME:
    LD R4, 0x2806           ; FOR stack ptr
    LD R11, 0x281C          ; VarAddr

    ; If top frame already tracks this same variable, reuse it
    LDI16 R5, 0x2C00
    CMP R4, R5
    JZ FOR_ALLOC_NEW
    MOV R7, R4
    LDI R1, 8
    SUB R7, R1
    LDW R0, R7
    CMP R0, R11
    JZ FOR_WRITE_FRAME_AT_R7

FOR_ALLOC_NEW:
    LDI16 R5, 0x2C40
    CMP R4, R5
    JGE STACK_ERR
    MOV R7, R4
    LDI R1, 8
    ADD R4, R1
    ST 0x2806, R4

FOR_WRITE_FRAME_AT_R7:
    LDI R1, 2
    STW R7, R11             ; [0] VarAddr
    ADD R7, R1
    LD R0, 0x281E
    STW R7, R0              ; [2] Limit
    ADD R7, R1
    STW R7, R10             ; [4] Step
    ADD R7, R1
    LD R0, 0x280E
    STW R7, R0              ; [6] BodyPtr (line right after FOR)
    RET

CMD_DO_NEXT:
    LD R4, 0x2806
    LDI16 R5, 0x2C00
    CMP R4, R5
    JLE STACK_ERR

    MOV R14, R4
    LDI R1, 8
    SUB R14, R1             ; R14 = top frame base

    ; Read frame fields
    LDW R10, R14            ; R10 = VarAddr
    LDI R1, 2
    MOV R7, R14
    ADD R7, R1
    LDW R11, R7             ; R11 = Limit
    ADD R7, R1
    LDW R12, R7             ; R12 = Step
    ADD R7, R1
    LDW R13, R7             ; R13 = BodyPtr

    ; Optional variable name check
    CALL SKIP_SPACES
    CMP R2, R6
    JZ NEXT_STEP_VAR
    CALL PARSE_LETTER       ; R5 = 0..25
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_SYNTAX_ERR
    LDI R1, 2
    MUL R5, R1
    LDI16 R0, 0x2B00
    ADD R0, R5
    CMP R0, R10
    JNZ CMD_SYNTAX_ERR

NEXT_STEP_VAR:
    ; val = Var + Step
    LDW R8, R10
    ADD R8, R12
    JO NEXT_POP_DONE        ; Signed overflow ends loop cleanly
    STW R10, R8

    ; Check direction of Step
    LDI R0, 0
    CMP R12, R0
    JL NEXT_CHECK_NEG

    ; Positive step: continue if val <= limit
    CMP R8, R11
    JLE NEXT_LOOP_BACK
    JMP NEXT_POP_DONE

NEXT_CHECK_NEG:
    ; Negative step: continue if val >= limit
    CMP R8, R11
    JGE NEXT_LOOP_BACK

NEXT_POP_DONE:
    ST 0x2806, R14          ; Pop FOR frame
    RET

NEXT_LOOP_BACK:
    ST 0x280E, R13          ; Jump back to first line of loop body
    RET

; -----------------------------------------------------------------------------
; INPUT Command: INPUT X
; -----------------------------------------------------------------------------
CMD_DO_INPUT:
    CALL SKIP_SPACES
    CALL PARSE_LETTER
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_SYNTAX_ERR

    LDI R1, 2
    MUL R5, R1
    LDI16 R4, 0x2B00
    ADD R4, R5
    ST 0x2810, R4

    LDI R4, 2
    ST 0x280C, R4

    LDI16 R4, 0x2900
    ST 0x2802, R4

    LDI16 R1, MSG_INPUT_PROMPT
    CALL 0x004C
    RET

; -----------------------------------------------------------------------------
; IF Command: IF <expr> (=|<|>|<=|>=|<>) <expr> THEN <command>
; -----------------------------------------------------------------------------
CMD_DO_IF:
    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    ST 0x2816, R8

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_SYNTAX_ERR

    LDR R0, R2
    LDI R1, 1
    ADD R2, R1              ; Consume first operator char

    LDI R1, '='
    CMP R0, R1
    JZ IF_OP_EQ
    LDI R1, '<'
    CMP R0, R1
    JZ IF_OP_LT_FAMILY
    LDI R1, '>'
    CMP R0, R1
    JZ IF_OP_GT_FAMILY
    JMP CMD_SYNTAX_ERR

IF_OP_EQ:
    LDI R10, 1              ; '='
    JMP IF_SAVE_OP

IF_OP_LT_FAMILY:
    ; Check second char for '<=' or '<>'
    CMP R2, R6
    JZ IF_OP_LT
    LDR R0, R2
    LDI R1, '='
    CMP R0, R1
    JZ IF_OP_LE
    LDI R1, '>'
    CMP R0, R1
    JZ IF_OP_NE
IF_OP_LT:
    LDI R10, 2              ; '<'
    JMP IF_SAVE_OP
IF_OP_LE:
    LDI R1, 1
    ADD R2, R1
    LDI R10, 4              ; '<='
    JMP IF_SAVE_OP
IF_OP_NE:
    LDI R1, 1
    ADD R2, R1
    LDI R10, 6              ; '<>'
    JMP IF_SAVE_OP

IF_OP_GT_FAMILY:
    ; Check second char for '>='
    CMP R2, R6
    JZ IF_OP_GT
    LDR R0, R2
    LDI R1, '='
    CMP R0, R1
    JZ IF_OP_GE
IF_OP_GT:
    LDI R10, 3              ; '>'
    JMP IF_SAVE_OP
IF_OP_GE:
    LDI R1, 1
    ADD R2, R1
    LDI R10, 5              ; '>='

IF_SAVE_OP:
    ST 0x2818, R10

    CALL EVAL_EXPR
    LDI R4, 0
    CMP R9, R4
    JNZ CMD_REPORT_ERR
    MOV R12, R8             ; R12 = RHS

    CALL SKIP_SPACES
    LDI16 R1, KW_THEN
    CALL MATCH_KEYWORD
    JZ CMD_SYNTAX_ERR

    LD R11, 0x2816          ; R11 = LHS
    LD R10, 0x2818          ; R10 = Op (1..6)

    LDI R1, 1
    CMP R10, R1
    JZ IF_TEST_EQ
    LDI R1, 2
    CMP R10, R1
    JZ IF_TEST_LT
    LDI R1, 3
    CMP R10, R1
    JZ IF_TEST_GT
    LDI R1, 4
    CMP R10, R1
    JZ IF_TEST_LE
    LDI R1, 5
    CMP R10, R1
    JZ IF_TEST_GE

    ; Op == 6 ('<>')
    CMP R11, R12
    JNZ IF_COND_TRUE
    RET

IF_TEST_EQ:
    CMP R11, R12
    JZ IF_COND_TRUE
    RET
IF_TEST_LT:
    CMP R11, R12
    JL IF_COND_TRUE
    RET
IF_TEST_GT:
    CMP R11, R12
    JG IF_COND_TRUE
    RET
IF_TEST_LE:
    CMP R11, R12
    JLE IF_COND_TRUE
    RET
IF_TEST_GE:
    CMP R11, R12
    JGE IF_COND_TRUE
    RET

IF_COND_TRUE:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_RET
    JMP CMD_DISPATCH

; -----------------------------------------------------------------------------
; Expression Evaluator: EVAL_EXPR
; -----------------------------------------------------------------------------
EVAL_EXPR:
    PUSH R12
    PUSH R13
    PUSH R14

    CALL EVAL_ATOM
    LDI R4, 0
    CMP R9, R4
    JNZ EE_EXIT

    MOV R12, R8

EE_LOOP:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ EE_OK

    LDR R13, R2
    LDI R4, '+'
    CMP R13, R4
    JZ EE_HAS_OP
    LDI R4, '-'
    CMP R13, R4
    JZ EE_HAS_OP
    LDI R4, '*'
    CMP R13, R4
    JZ EE_HAS_OP
    LDI R4, '/'
    CMP R13, R4
    JZ EE_HAS_OP

    JMP EE_OK

EE_HAS_OP:
    LDI R4, 1
    ADD R2, R4

    CALL EVAL_ATOM
    LDI R4, 0
    CMP R9, R4
    JNZ EE_EXIT

    LDI R4, '+'
    CMP R13, R4
    JZ EE_DO_ADD
    LDI R4, '-'
    CMP R13, R4
    JZ EE_DO_SUB
    LDI R4, '*'
    CMP R13, R4
    JZ EE_DO_MUL

    LDI R4, 0
    CMP R8, R4
    JZ EE_DIV_ZERO
    IDIV R12, R8
    JO EE_OVERFLOW
    JMP EE_LOOP

EE_DO_ADD:
    ADD R12, R8
    JO EE_OVERFLOW
    JMP EE_LOOP

EE_DO_SUB:
    SUB R12, R8
    JO EE_OVERFLOW
    JMP EE_LOOP

EE_DO_MUL:
    MUL R12, R8
    JMP EE_LOOP

EE_DIV_ZERO:
    LDI R9, 2
    JMP EE_EXIT

EE_OVERFLOW:
    LDI R9, 3
    JMP EE_EXIT

EE_OK:
    MOV R8, R12
    LDI R9, 0

EE_EXIT:
    POP R14
    POP R13
    POP R12
    RET

; -----------------------------------------------------------------------------
; Atom Evaluator: EVAL_ATOM
; Parses: [-]( INKEY | RND | RND(expr) | X(expr) | X | integer )
; -----------------------------------------------------------------------------
EVAL_ATOM:
    PUSH R10
    PUSH R11
    PUSH R12
    PUSH R13
    PUSH R14

    CALL SKIP_SPACES
    LDI R8, 0
    LDI R9, 1
    LDI R10, 0

    CMP R2, R6
    JZ EA_EXIT

    LDR R0, R2
    LDI R1, '-'
    CMP R0, R1
    JNZ EA_CHECK_INKEY
    LDI R10, 1
    LDI R1, 1
    ADD R2, R1

EA_CHECK_INKEY:
    CMP R2, R6
    JZ EA_EXIT

    ; Check for "INKEY" (5 chars)
    MOV R11, R2
    LDI R1, 5
    ADD R11, R1
    CMP R11, R6
    JG EA_CHECK_RND

    LDI16 R12, KW_INKEY
    MOV R11, R2
    LDI R13, 1
    LDI R14, 0
EA_INKEY_CMP:
    LDR R0, R12
    CMP R0, R14
    JZ EA_INKEY_MATCHED
    LDR R1, R11
    CMP R0, R1
    JNZ EA_CHECK_RND
    ADD R12, R13
    ADD R11, R13
    JMP EA_INKEY_CMP

EA_INKEY_MATCHED:
    MOV R2, R11
    CALL 0x0050             ; BIOS POLL_KEY -> R0 (ASCII or 0)
    MOV R8, R0
    LDI R9, 0
    JMP EA_APPLY_SIGN

EA_CHECK_RND:
    MOV R11, R2
    LDI R1, 3
    ADD R11, R1
    CMP R11, R6
    JG EA_CHECK_VAR

    LDR R0, R2
    LDI R1, 'R'
    CMP R0, R1
    JNZ EA_CHECK_VAR
    MOV R11, R2
    LDI R1, 1
    ADD R11, R1
    LDR R0, R11
    LDI R1, 'N'
    CMP R0, R1
    JNZ EA_CHECK_VAR
    LDI R1, 1
    ADD R11, R1
    LDR R0, R11
    LDI R1, 'D'
    CMP R0, R1
    JNZ EA_CHECK_VAR

    LDI R1, 3
    ADD R2, R1
    CALL SKIP_SPACES

    CMP R2, R6
    JZ EA_RND_FULL
    LDR R0, R2
    LDI R1, '('
    CMP R0, R1
    JNZ EA_RND_FULL

    LDI R1, 1
    ADD R2, R1
    CALL SKIP_SPACES
    CMP R2, R6
    JZ EA_SYNTAX_ERR

    LDR R0, R2
    LDI R1, ')'
    CMP R0, R1
    JZ EA_RND_EMPTY_PARENS

    CALL EVAL_EXPR
    LDI R1, 0
    CMP R9, R1
    JNZ EA_EXIT

    CMP R8, R1
    JLE EA_SYNTAX_ERR
    MOV R11, R8

    CALL SKIP_SPACES
    CMP R2, R6
    JZ EA_SYNTAX_ERR
    LDR R0, R2
    LDI R1, ')'
    CMP R0, R1
    JNZ EA_SYNTAX_ERR
    LDI R1, 1
    ADD R2, R1

    CALL LFSR_RANDOM
    MOD R8, R11
    LDI R9, 0
    JMP EA_APPLY_SIGN

EA_RND_EMPTY_PARENS:
    LDI R1, 1
    ADD R2, R1
EA_RND_FULL:
    CALL LFSR_RANDOM
    LDI16 R1, 0x7FFF
    AND R8, R1
    LDI R9, 0
    JMP EA_APPLY_SIGN

EA_CHECK_VAR:
    LDR R0, R2
    LDI R1, 'A'
    CMP R0, R1
    JL EA_PARSE_DIGITS
    LDI R1, 'Z'
    CMP R0, R1
    JG EA_PARSE_DIGITS

    CALL PARSE_LETTER

    MOV R11, R2
    CALL SKIP_SPACES
    CMP R2, R6
    JZ EA_SCALAR_VAR
    LDR R0, R2
    LDI R1, '('
    CMP R0, R1
    JZ EA_ARRAY_ACCESS

EA_SCALAR_VAR:
    MOV R2, R11
    LDI R1, 2
    MUL R5, R1
    LDI16 R4, 0x2B00
    ADD R4, R5
    LDW R8, R4
    LDI R9, 0
    JMP EA_APPLY_SIGN

EA_ARRAY_ACCESS:
    LDI R1, 1
    ADD R2, R1
    PUSH R5
    CALL EVAL_EXPR
    POP R5
    LDI R1, 0
    CMP R9, R1
    JNZ EA_EXIT

    CALL SKIP_SPACES
    CMP R2, R6
    JZ EA_SYNTAX_ERR
    LDR R0, R2
    LDI R1, ')'
    CMP R0, R1
    JNZ EA_SYNTAX_ERR
    LDI R1, 1
    ADD R2, R1

    CALL RESOLVE_ARRAY_ELEM
    LDI R1, 0
    CMP R9, R1
    JNZ EA_EXIT

    LDW R8, R4
    LDI R9, 0
    JMP EA_APPLY_SIGN

EA_PARSE_DIGITS:
    LDI R8, 0
    LDI R9, 1
    LDI R11, 10
    LDI R12, 1
EA_DIGIT_LOOP:
    CMP R2, R6
    JZ EA_APPLY_SIGN
    LDR R0, R2
    LDI R1, '0'
    CMP R0, R1
    JL EA_APPLY_SIGN
    LDI R1, '9'
    CMP R0, R1
    JG EA_APPLY_SIGN

    LDI R9, 0
    MUL R8, R11
    LDI R1, '0'
    SUB R0, R1
    ADD R8, R0
    ADD R2, R12
    JMP EA_DIGIT_LOOP

EA_SYNTAX_ERR:
    LDI R9, 1
    JMP EA_EXIT

EA_APPLY_SIGN:
    LDI R1, 0
    CMP R9, R1
    JNZ EA_EXIT
    LDI R1, 1
    CMP R10, R1
    JNZ EA_EXIT
    LDI R1, 0
    SUB R1, R8
    MOV R8, R1

EA_EXIT:
    POP R14
    POP R13
    POP R12
    POP R11
    POP R10
    RET

; -----------------------------------------------------------------------------
; LFSR Random Number Generator (16-bit maximal-period Fibonacci LFSR)
; -----------------------------------------------------------------------------
LFSR_RANDOM:
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4

    LD R1, 0x2812
    LDI R2, 0
    CMP R1, R2
    JNZ LFSR_STEP
    LDI16 R1, 0xDEAD

LFSR_STEP:
    MOV R2, R1
    LDI R3, 15
    SHR R2, R3

    MOV R4, R1
    LDI R3, 13
    SHR R4, R3
    XOR R2, R4

    MOV R4, R1
    LDI R3, 12
    SHR R4, R3
    XOR R2, R4

    MOV R4, R1
    LDI R3, 10
    SHR R4, R3
    XOR R2, R4

    LDI R3, 1
    AND R2, R3
    SHL R1, R3
    OR R1, R2

    ST 0x2812, R1
    MOV R8, R1

    POP R4
    POP R3
    POP R2
    POP R1
    RET

; -----------------------------------------------------------------------------
; Tape Commands: CSAVE and CLOAD
; -----------------------------------------------------------------------------
TAPE_WAIT:
    PUSH R0
    PUSH R1
    LDI R1, 0
TW_LOOP:
    LD R0, 0x1016
    CMP R0, R1
    JNZ TW_LOOP
    POP R1
    POP R0
    RET

CMD_DO_CSAVE:
    LD R2, 0x280A           ; Head pointer (0 = empty)
    LDI R4, 0
    CMP R2, R4
    JZ TAPE_EMPTY_MSG

    LDI16 R3, 0x3000        ; Always save contiguous region 0x3000..FreePtr
    LD R5, 0x2808
    MOV R6, R5
    SUB R6, R3              ; R6 = byte length

    LDI R0, 0x01
    ST 0x1014, R0
    CALL TAPE_WAIT
    LDI R0, 0x40
    ST 0x1014, R0
    CALL TAPE_WAIT

    ; Write 2-byte length header
    MOV R0, R6
    LDI R1, 8
    SHR R0, R1
    ST 0x1012, R0
    LDI R0, 0x20
    ST 0x1014, R0
    CALL TAPE_WAIT

    MOV R0, R6
    LDI R1, 0xFF
    AND R0, R1
    ST 0x1012, R0
    LDI R0, 0x20
    ST 0x1014, R0
    CALL TAPE_WAIT

    ; Write 2-byte HeadPtr (preserves sorted linked-list head across edits)
    MOV R0, R2
    LDI R1, 8
    SHR R0, R1
    ST 0x1012, R0
    LDI R0, 0x20
    ST 0x1014, R0
    CALL TAPE_WAIT

    MOV R0, R2
    LDI R1, 0xFF
    AND R0, R1
    ST 0x1012, R0
    LDI R0, 0x20
    ST 0x1014, R0
    CALL TAPE_WAIT

    MOV R7, R3
    LDI R1, 1
CSAVE_BYTE_LOOP:
    CMP R7, R5
    JZ CSAVE_DONE
    LDR R0, R7
    ST 0x1012, R0
    LDI R0, 0x20
    ST 0x1014, R0
    CALL TAPE_WAIT
    ADD R7, R1
    JMP CSAVE_BYTE_LOOP

CSAVE_DONE:
    LDI R0, 0x02
    ST 0x1014, R0
    LDI16 R1, MSG_OK
    CALL 0x004C
    CALL 0x0048
    RET

CMD_DO_CLOAD:
    LDI R0, 0x01
    ST 0x1014, R0
    CALL TAPE_WAIT
    LDI R0, 0x40
    ST 0x1014, R0
    CALL TAPE_WAIT

    ; Read 2-byte length
    LDI R0, 0x10
    ST 0x1014, R0
    CALL TAPE_WAIT
    LD R0, 0x1010
    LDI R1, 4
    AND R0, R1
    JNZ CLOAD_EMPTY

    LD R3, 0x1012
    LDI R1, 8
    SHL R3, R1

    LDI R0, 0x10
    ST 0x1014, R0
    CALL TAPE_WAIT
    LD R0, 0x1010
    LDI R1, 4
    AND R0, R1
    JNZ CLOAD_EMPTY

    LD R0, 0x1012
    OR R3, R0
    LDI R1, 0
    CMP R3, R1
    JZ CLOAD_EMPTY

    ; Read 2-byte HeadPtr
    LDI R0, 0x10
    ST 0x1014, R0
    CALL TAPE_WAIT
    LD R2, 0x1012
    LDI R1, 8
    SHL R2, R1

    LDI R0, 0x10
    ST 0x1014, R0
    CALL TAPE_WAIT
    LD R0, 0x1012
    OR R2, R0

    LDI16 R5, 0x3000
    MOV R7, R5
    ADD R7, R3
    ST 0x280A, R2           ; Restore exact sorted HeadPtr
    ST 0x2808, R7

    LDI R1, 1
CLOAD_BYTE_LOOP:
    CMP R5, R7
    JZ CLOAD_DONE
    LDI R0, 0x10
    ST 0x1014, R0
    CALL TAPE_WAIT
    LD R0, 0x1012
    STR R5, R0
    ADD R5, R1
    JMP CLOAD_BYTE_LOOP

CLOAD_DONE:
    LDI R0, 0x02
    ST 0x1014, R0
    LDI16 R1, MSG_OK
    CALL 0x004C
    CALL 0x0048
    RET

CLOAD_EMPTY:
    LDI R0, 0x02
    ST 0x1014, R0
TAPE_EMPTY_MSG:
    LDI16 R1, MSG_EMPTY
    CALL 0x004C
    CALL 0x0048
    RET

; -----------------------------------------------------------------------------
; Helper: ITOA (Signed 16-bit Integer in R8 -> ASCII on CRT)
; -----------------------------------------------------------------------------
ITOA:
    PUSH R0
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4
    PUSH R5
    PUSH R8

    LDI R0, 0
    CMP R8, R0
    JZ ITOA_ZERO
    JG ITOA_POS

    LDI R0, '-'
    CALL 0x0044
    LDI R0, 0
    SUB R0, R8
    MOV R8, R0

ITOA_POS:
    LDI16 R1, 0x2A00
    LDI R2, 0
    LDI R3, 10
    LDI R4, 1
ITOA_EXTRACT:
    LDI R0, 0
    CMP R8, R0
    JZ ITOA_PRINT
    MOV R5, R8
    MOD R5, R3
    LDI R0, '0'
    ADD R5, R0
    MOV R0, R1
    ADD R0, R2
    STR R0, R5
    ADD R2, R4
    DIV R8, R3
    JMP ITOA_EXTRACT

ITOA_PRINT:
    LDI R0, 0
    CMP R2, R0
    JZ ITOA_DONE
    SUB R2, R4
    MOV R5, R1
    ADD R5, R2
    LDR R0, R5
    CALL 0x0044
    JMP ITOA_PRINT

ITOA_ZERO:
    LDI R0, '0'
    CALL 0x0044

ITOA_DONE:
    POP R8
    POP R5
    POP R4
    POP R3
    POP R2
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; Error Reporter (R9 = 1..6)
; -----------------------------------------------------------------------------
REPORT_ERROR:
    PUSH R0
    PUSH R1

    LDI R0, 1
    ST 0x100C, R0

    LDI R0, 2
    CMP R9, R0
    JZ RE_DIV0
    LDI R0, 3
    CMP R9, R0
    JZ RE_OVERFLOW
    LDI R0, 4
    CMP R9, R0
    JZ RE_ARRAY
    LDI R0, 5
    CMP R9, R0
    JZ RE_LINE
    LDI R0, 6
    CMP R9, R0
    JZ RE_STACK

    LDI16 R1, MSG_ERR_SYNTAX
    JMP RE_PRINT
RE_DIV0:
    LDI16 R1, MSG_ERR_DIV0
    JMP RE_PRINT
RE_OVERFLOW:
    LDI16 R1, MSG_ERR_OVERFLOW
    JMP RE_PRINT
RE_ARRAY:
    LDI16 R1, MSG_ERR_ARRAY
    JMP RE_PRINT
RE_LINE:
    LDI16 R1, MSG_ERR_LINE
    JMP RE_PRINT
RE_STACK:
    LDI16 R1, MSG_ERR_STACK

RE_PRINT:
    CALL 0x004C
    CALL 0x0048

    LDI R0, 0
    ST 0x280C, R0

    POP R1
    POP R0
    RET

; =============================================================================
; Read-Only String & Keyword Tables
; =============================================================================
MSG_BANNER:       .ASCIZ "IBN-5100-A AMADEUS A-BASIC V1.0"
MSG_PROMPT:       .ASCIZ "> "
MSG_INPUT_PROMPT: .ASCIZ "? "
MSG_OK:           .ASCIZ "OK"
MSG_EMPTY:        .ASCIZ "EMPTY"

MSG_ERR_SYNTAX:   .ASCIZ "SYNTAX ERROR"
MSG_ERR_DIV0:     .ASCIZ "DIV BY ZERO"
MSG_ERR_OVERFLOW: .ASCIZ "OVERFLOW ERROR"
MSG_ERR_ARRAY:    .ASCIZ "ARRAY INDEX ERROR"
MSG_ERR_LINE:     .ASCIZ "LINE ERROR"
MSG_ERR_STACK:    .ASCIZ "STACK ERROR"

KW_REM:           .ASCIZ "REM"
KW_PRINT:         .ASCIZ "PRINT"
KW_LET:           .ASCIZ "LET"
KW_IF:            .ASCIZ "IF"
KW_THEN:          .ASCIZ "THEN"
KW_FOR:           .ASCIZ "FOR"
KW_TO:            .ASCIZ "TO"
KW_STEP:          .ASCIZ "STEP"
KW_NEXT:          .ASCIZ "NEXT"
KW_GOSUB:         .ASCIZ "GOSUB"
KW_RETURN:        .ASCIZ "RETURN"
KW_GOTO:          .ASCIZ "GOTO"
KW_END:           .ASCIZ "END"
KW_LOCATE:        .ASCIZ "LOCATE"
KW_WAIT:          .ASCIZ "WAIT"
KW_BEEP:          .ASCIZ "BEEP"
KW_INKEY:         .ASCIZ "INKEY"
KW_INPUT:         .ASCIZ "INPUT"
KW_DIM:           .ASCIZ "DIM"
KW_LIST:          .ASCIZ "LIST"
KW_RUN:           .ASCIZ "RUN"
KW_CLS:           .ASCIZ "CLS"
KW_NEW:           .ASCIZ "NEW"
KW_CSAVE:         .ASCIZ "CSAVE"
KW_CLOAD:         .ASCIZ "CLOAD"
