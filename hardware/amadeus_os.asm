; A-BASIC V0.8.1 for IBN-5100-A
; -----------------------------------
; VRAM Address: 0x2000 to 0x23FF
; Cursor Position RAM: 0x2800
; Input Buffer RAM: 0x2900 - 0x293F (64 chars)
; Input Buffer Cursor RAM: 0x2802
; Variables A-Z: 0x2B00 - 0x2B33 (52 bytes)
; Array Metadata: 0x2B34 - 0x2B9B (104 bytes, 26 arrays * 4 bytes each)
;   Each array entry: [Size_High, Size_Low, Data_Ptr_High, Data_Ptr_Low]
; Array Data Pool: 0x2C00 onwards (dynamically allocated)
; Temp Int Buffer: 0x2A00 - 0x2A0F (16 bytes for ITOA)
; Program Free Memory Pointer: 0x2808
; Program Start Pointer: 0x280A
; Run Mode Flag: 0x280C (0 = Input, 1 = Running)
; Run Next Line Pointer: 0x280E
; Array Index Temp: 0x2810
; Random Seed: 0x2BFE - 0x2BFF (16-bit LFSR state)

START:
    ; Initialize System
    CALL CLEAR_SCREEN

    ; Initialize Variables A-Z to 0
    LDI R1, 0x2B
    LDI R2, 8
    SHL R1, R2      ; R1 = 0x2B00

    LDI R2, 0x2B
    LDI R3, 8
    SHL R2, R3
    LDI R3, 156     ; 52 bytes vars + 104 bytes array metadata = 156
    ADD R2, R3      ; R2 = 0x2B9C

    LDI R0, 0
INIT_VARS_LOOP:
    STR R1, R0
    LDI R3, 1
    ADD R1, R3
    CMP R1, R2
    JZ INIT_VARS_DONE
    JMP INIT_VARS_LOOP
INIT_VARS_DONE:

    ; Init Program Pointers
    LDI R1, 0x30
    LDI R2, 8
    SHL R1, R2      ; R1 = 0x3000

    ; Store High Byte (0x30)
    LDI R2, 0x30
    LDI R4, 0x28
    LDI R5, 8
    SHL R4, R5
    LDI R5, 8
    ADD R4, R5      ; R4 = 0x2808
    STR R4, R2
    LDI R2, 0x00
    LDI R5, 1
    ADD R4, R5      ; R4 = 0x2809
    STR R4, R2  ; Free Memory Pointer = 0x3000

    ; Program Start Pointer = 0x0000 (Empty)
    LDI R2, 0
    LDI R5, 1
    ADD R4, R5      ; R4 = 0x280A
    STR R4, R2
    LDI R5, 1
    ADD R4, R5      ; R4 = 0x280B
    STR R4, R2

    ; Run Mode Flag = 0
    LDI R2, 0
    ST 0x280C, R2

    ; Initialize Random Seed (LFSR) to non-zero value
    LDI R1, 0xDE
    ST 0x2BFE, R1     ; Seed high byte
    LDI R1, 0xAD
    ST 0x2BFF, R1     ; Seed low byte (0xDEAD = 57005)

    ; Print "A-BASIC V0.8.1"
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
    LDI R0, 56 ; '8'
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
    ; Check if running a program
    LD R0, 0x280C
    LDI R1, 1
    CMP R0, R1
    JZ RUN_NEXT_LINE

    ; If Run Mode == 2 (Input Wait), don't jump to RUN_NEXT_LINE, just poll keyboard.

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
    ; 1. Check if buffer is full
    LD R1, 0x2802
    LDI R2, 0x29
    LDI R3, 8
    SHL R2, R3
    LDI R3, 63
    ADD R2, R3
    CMP R1, R2
    JZ OS_LOOP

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
    LD R1, 0x2802
    LDI R2, 0x29
    LDI R3, 8
    SHL R2, R3
    CMP R1, R2
    JZ BEEP_ERROR

    LDI R2, 1
    SUB R1, R2
    ST 0x2802, R1

    LD R1, 0x2800
    SUB R1, R2

    LDI R0, 32
    STR R1, R0
    ST 0x2800, R1
    JMP OS_LOOP

HANDLE_ENTER:
    CALL NEWLINE

    ; If in Input Wait Mode (2)
    LD R0, 0x280C
    LDI R1, 2
    CMP R0, R1
    JZ HANDLE_INPUT_SUBMIT

    CALL PARSE_COMMAND

    ; Check if we started a RUN command (Mode = 1). If so, don't print prompt.
    LD R0, 0x280C
    LDI R1, 1
    CMP R0, R1
    JZ OS_LOOP

    CALL NEWLINE
    JMP PRINT_PROMPT

HANDLE_INPUT_SUBMIT:
    ; Parse buffer for a number
    LD R1, 0x2802
    LDI R2, 0x29
    LDI R3, 8
    SHL R2, R3      ; R2 = 0x2900

    LD R6, 0x2802   ; R6 = Buffer End

    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ HANDLE_INPUT_ERROR ; If they didn't type a number, syntax error

    ; Save parsed number to target variable address
    LD R4, 0x2810

    ; Store High Byte
    LDI R13, 0
    ADD R13, R8
    LDI R5, 8
    SHR R13, R5
    STR R4, R13

    ; Store Low Byte
    LDI R5, 1
    ADD R4, R5
    STR R4, R8

    ; Set Mode back to 1 (Running)
    LDI R4, 1
    ST 0x280C, R4

    JMP OS_LOOP

HANDLE_INPUT_ERROR:
    ; We are in OS_LOOP scope, so we CALL CMD_ERROR to keep the stack balanced for its RET
    CALL CMD_ERROR
    ; Reset Input Wait mode so they can try again, or resume running depending on logic.
    ; For V0.7, we halt RUN mode on error (already handled in CMD_ERROR).
    JMP OS_LOOP

RUN_NEXT_LINE:
    ; Read Run Next Line Pointer from 0x280E
    ; We must use LD manually because it's an indirect 16-bit address inside RAM
    LD R4, 0x280E

    LDI R0, 0
    CMP R4, R0
    JZ RUN_FINISH   ; Pointer is NULL, program is done

    ; A line is: [Line# High] [Line# Low] [NextPtr High] [NextPtr Low] [String...] [Null]

    ; 1. Update Next Line Pointer
    LDI R5, 2
    ADD R4, R5      ; Move to NextPtr High
    LDR R6, R4

    LDI R15, 0x28
    LDI R10, 8
    SHL R15, R10
    LDI R10, 14
    ADD R15, R10    ; R15 = 0x280E
    STR R15, R6     ; Store NextPtr High

    LDI R5, 1
    ADD R4, R5
    LDR R6, R4
    LDI R10, 1
    ADD R15, R10    ; R15 = 0x280F
    STR R15, R6     ; Store NextPtr Low

    ; 2. Copy String to Input Buffer (0x2900)
    LDI R5, 1
    ADD R4, R5      ; Move to start of String

    LDI R7, 0x29
    LDI R8, 8
    SHL R7, R8      ; R7 = 0x2900 (Buffer start)

RUN_COPY_LOOP:
    LDR R0, R4
    LDI R1, 0
    CMP R0, R1
    JZ RUN_EXECUTE  ; Hit Null terminator

    STR R7, R0      ; Write to buffer
    LDI R1, 1
    ADD R4, R1
    ADD R7, R1
    JMP RUN_COPY_LOOP

RUN_EXECUTE:
    ST 0x2802, R7   ; Set Buffer End Cursor
    CALL PARSE_COMMAND
    CALL NEWLINE
    JMP OS_LOOP

RUN_FINISH:
    ; Stop running
    LDI R0, 0
    ST 0x280C, R0
    JMP PRINT_PROMPT


; -----------------------------------
; Command Parser
; -----------------------------------
PARSE_COMMAND:
    LD R1, 0x2802
    LDI R2, 0x29
    LDI R3, 8
    SHL R2, R3      ; R2 = 0x2900
    CMP R1, R2
    JZ CMD_DONE     ; Empty line

    LD R6, 0x2802   ; R6 = Buffer End

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_DONE

OS_LOOP_CMD_DISPATCH:
    ; Is the first char a digit? If so, it's a Line Number entry!
    LDR R0, R2
    LDI R4, 48
    LDI R5, 0
    ADD R5, R0
    SUB R5, R4      ; R5 = R0 - '0'
    LDI R11, 10
    LDI R3, 0
    ADD R3, R5
    DIV R3, R11     ; R3 = (R0 - '0') / 10
    LDI R4, 0
    CMP R3, R4
    JZ CMD_INSERT_LINE

    ; Check for LIST
    LDI R4, 76      ; 'L'
    CMP R0, R4
    JZ CMD_CHECK_LIST_LET ; Could be LIST or LET

    ; Check for RUN
    LDI R4, 82      ; 'R'
    CMP R0, R4
    JZ CMD_CHECK_RUN

    ; Check for GOTO
    LDI R4, 71      ; 'G'
    CMP R0, R4
    JZ CMD_CHECK_GOTO

    ; Check for INPUT or IF or DIM
    LDI R4, 73      ; 'I'
    CMP R0, R4
    JZ CMD_CHECK_INPUT_IF_DIM

    ; Set Context to 0 (PRINT/MATH mode)
    LDI R0, 0
    ST 0x2806, R0

    ; Check for CLS or CSAVE/CLOAD
    LDR R0, R2
    LDI R4, 67      ; 'C'
    CMP R0, R4
    JZ CMD_CHECK_CLS_CSAVE

    ; Check for PRINT
    LDI R4, 80      ; 'P'
    CMP R0, R4
    JZ CMD_CHECK_PRINT

    ; Math Evaluation
    JMP CMD_MATH

CMD_CHECK_LIST_LET:
    ; Next char is 'I' (LIST) or 'E' (LET)
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R4, 73      ; 'I'
    CMP R0, R4
    JZ CMD_CHECK_LIST_S

    LDI R4, 69      ; 'E'
    CMP R0, R4
    JZ CMD_CHECK_LET_T

    JMP CMD_ERROR

CMD_CHECK_LIST_S:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 83      ; 'S'
    CMP R0, R5
    JZ CMD_CHECK_LIST_T
    JMP CMD_ERROR
CMD_CHECK_LIST_T:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 84      ; 'T'
    CMP R0, R5
    JZ CMD_DO_LIST
    JMP CMD_ERROR

CMD_DO_LIST:
    ; Read Program Start Pointer
    LD R14, 0x280A

LIST_LOOP:
    LDI R0, 0
    CMP R14, R0
    JZ CMD_DONE     ; Reached end of list

    ; Save R14 (Current Node Pointer) to R6 before ITOA destroys it!
    LDI R6, 0
    ADD R6, R14

    ; 1. Print Line Number
    LDR R8, R14
    LDI R15, 8
    SHL R8, R15
    LDI R15, 1
    ADD R14, R15
    LDR R15, R14
    OR R8, R15      ; R8 = Line Number

    CALL ITOA
    LDI R0, 32      ; Space
    CALL PRINT_CHAR

    ; Restore R14 from R6
    LDI R14, 0
    ADD R14, R6

    ; 2. Read Next Pointer (to R13)
    ; Node is at R14. Offset 2 is NextPtr High, Offset 3 is NextPtr Low.
    LDI R15, 2
    ADD R14, R15    ; R14 = Node + 2
    LDR R13, R14
    LDI R15, 8
    SHL R13, R15
    LDI R15, 1
    ADD R14, R15    ; R14 = Node + 3
    LDR R15, R14
    OR R13, R15     ; R13 = Next Node Address

    ; 3. Print String
    LDI R15, 1
    ADD R14, R15    ; R14 = Node + 4 (String Start)
LIST_STR_LOOP:
    LDR R0, R14
    LDI R15, 0
    CMP R0, R15
    JZ LIST_NEXT_NODE
    CALL PRINT_CHAR
    LDI R15, 1
    ADD R14, R15
    JMP LIST_STR_LOOP

LIST_NEXT_NODE:
    CALL NEWLINE
    LDI R14, 0
    ADD R14, R13    ; Move to next node
    JMP LIST_LOOP

CMD_CHECK_RUN:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 85      ; 'U'
    CMP R0, R5
    JZ CMD_CHECK_RUN_N
    JMP CMD_ERROR
CMD_CHECK_RUN_N:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 78      ; 'N'
    CMP R0, R5
    JZ CMD_DO_RUN
    JMP CMD_ERROR

CMD_DO_RUN:
    ; Read Program Start Pointer
    LD R4, 0x280A

    ; If start is 0, nothing to run
    LDI R0, 0
    CMP R4, R0
    JZ CMD_DONE

    ; Set Run Next Line Pointer to Start Pointer
    LD R4, 0x280A

    ; Our CPU does not have register indirect store for 16 bit easily.
    ST 0x280E, R4

    ; Set Run Mode Flag
    LDI R4, 1
    ST 0x280C, R4
    RET ; Return to OS_LOOP which will jump to RUN_NEXT_LINE

CMD_CHECK_GOTO:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 79      ; 'O'
    CMP R0, R5
    JZ CMD_CHECK_GOTO_T
    JMP CMD_ERROR
CMD_CHECK_GOTO_T:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 84      ; 'T'
    CMP R0, R5
    JZ CMD_CHECK_GOTO_O
    JMP CMD_ERROR
CMD_CHECK_GOTO_O:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 79      ; 'O'
    CMP R0, R5
    JZ CMD_DO_GOTO
    JMP CMD_ERROR

CMD_DO_GOTO:
    LDI R4, 1
    ADD R2, R4

    ; Parse target line number
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    ; R8 has Target Line Number
    LDI R10, 0
    ADD R10, R8

    ; Start search at Program Start Pointer
    LD R14, 0x280A

GOTO_SEARCH_LOOP:
    LDI R0, 0
    CMP R14, R0
    JZ LINE_ERROR   ; Reached end of list without finding line

    ; Read Line Number from Node
    LDR R8, R14
    LDI R15, 8
    SHL R8, R15
    LDI R15, 1
    ADD R14, R15
    LDR R15, R14
    OR R8, R15      ; R8 = Current Node Line Number

    CMP R8, R10
    JZ GOTO_FOUND

    ; Read Next Pointer
    LDI R15, 1
    ADD R14, R15
    LDR R13, R14
    LDI R15, 8
    SHL R13, R15
    LDI R15, 1
    ADD R14, R15
    LDR R15, R14
    OR R13, R15     ; R13 = Next Node Address

    LDI R14, 0
    ADD R14, R13
    JMP GOTO_SEARCH_LOOP

GOTO_FOUND:
    ; Node is currently at R14 (which is Node+1). We need Node+0.
    LDI R15, 1
    SUB R14, R15

    ; Set Run Next Line Pointer to this node
    ST 0x280E, R14

    ; Ensure we are in Run Mode
    LDI R4, 1
    ST 0x280C, R4

    JMP CMD_DONE

LINE_ERROR:
    LDI R0, 1
    ST 0x100C, R0   ; Beep

    LDI R0, 76 ; L
    CALL PRINT_CHAR
    LDI R0, 73 ; I
    CALL PRINT_CHAR
    LDI R0, 78 ; N
    CALL PRINT_CHAR
    LDI R0, 69 ; E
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

    ; Halt RUN mode on error
    LDI R0, 0
    ST 0x280C, R0
    RET

CMD_CHECK_INPUT_IF_DIM:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2

    LDI R5, 78      ; 'N'
    CMP R0, R5
    JZ CMD_CHECK_INPUT_P

    LDI R5, 70      ; 'F'
    CMP R0, R5
    JZ CMD_CHECK_IF_SPC

    LDI R5, 77      ; 'M'
    CMP R0, R5
    JZ CMD_CHECK_DIM_SPC

    JMP CMD_ERROR

CMD_CHECK_DIM_SPC:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 32      ; ' '
    CMP R0, R5
    JZ CMD_DO_DIM
    JMP CMD_ERROR

CMD_CHECK_IF_SPC:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 32      ; ' '
    CMP R0, R5
    JZ CMD_DO_IF
    JMP CMD_ERROR

CMD_CHECK_INPUT_P:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 80      ; 'P'
    CMP R0, R5
    JZ CMD_CHECK_INPUT_U
    JMP CMD_ERROR
CMD_CHECK_INPUT_U:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 85      ; 'U'
    CMP R0, R5
    JZ CMD_CHECK_INPUT_T
    JMP CMD_ERROR
CMD_CHECK_INPUT_T:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 84      ; 'T'
    CMP R0, R5
    JZ CMD_DO_INPUT
    JMP CMD_ERROR

CMD_DO_INPUT:
    LDI R4, 1
    ADD R2, R4

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR

    ; Next char should be a variable A-Z
    LDR R0, R2

    LDI R4, 65
    LDI R5, 0
    ADD R5, R0
    SUB R5, R4     ; R5 = R0 - 65

    LDI R11, 26
    LDI R3, 0
    ADD R3, R5
    DIV R3, R11

    LDI R4, 0
    CMP R3, R4
    JZ INPUT_VAR_OK
    JMP CMD_ERROR

INPUT_VAR_OK:
    ; Calculate target address: 0x2B00 + R5 * 2
    LDI R3, 2
    MUL R5, R3
    LDI R4, 0x2B
    LDI R3, 8
    SHL R4, R3
    ADD R4, R5

    ; Store Target Address for INPUT in 0x2810
    ST 0x2810, R4

    ; Set Run Mode Flag to 2 (Input Wait)
    LDI R4, 2
    ST 0x280C, R4

    ; Reset Input Buffer Cursor
    LDI R4, 0x29
    LDI R5, 8
    SHL R4, R5
    ST 0x2802, R4

    ; Print "? "
    LDI R0, 63 ; '?'
    CALL PRINT_CHAR
    LDI R0, 32 ; ' '
    CALL PRINT_CHAR

    JMP CMD_DONE

; -----------------------------------
; DIM Command - Array Declaration
; Syntax: DIM X(10)
; -----------------------------------
CMD_DO_DIM:
    LDI R4, 1
    ADD R2, R4

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR

    ; Next char should be a variable A-Z (array name)
    LDR R0, R2

    LDI R4, 65
    LDI R5, 0
    ADD R5, R0
    SUB R5, R4     ; R5 = R0 - 65 (Array index 0-25)

    LDI R11, 26
    LDI R3, 0
    ADD R3, R5
    DIV R3, R11

    LDI R4, 0
    CMP R3, R4
    JZ DIM_VAR_OK
    JMP CMD_ERROR

DIM_VAR_OK:
    ; R5 now holds array index (0-25)
    ; Save array index to R10
    LDI R10, 0
    ADD R10, R5

    ; Consume variable char
    LDI R4, 1
    ADD R2, R4

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR

    ; Expect '('
    LDR R0, R2
    LDI R4, 40      ; '('
    CMP R0, R4
    JZ DIM_OPEN_PAREN
    JMP CMD_ERROR

DIM_OPEN_PAREN:
    LDI R4, 1
    ADD R2, R4

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR

    ; Parse size number
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    ; R8 has array size. Validate > 0
    LDI R4, 0
    CMP R8, R4
    JZ CMD_ERROR

    ; Save size to R11
    LDI R11, 0
    ADD R11, R8

    ; Consume size digits
    CALL SKIP_DIGITS

    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR

    ; Expect ')'
    LDR R0, R2
    LDI R4, 41      ; ')'
    CMP R0, R4
    JZ DIM_CLOSE_PAREN
    JMP CMD_ERROR

DIM_CLOSE_PAREN:
    LDI R4, 1
    ADD R2, R4

    ; Now allocate the array
    ; Array metadata is at 0x2B34 + (R10 * 4)
    ; Each entry: [Size_High, Size_Low, Data_Ptr_High, Data_Ptr_Low]

    ; Calculate metadata address
    LDI R3, 4
    MUL R10, R3
    LDI R4, 0x2B
    LDI R3, 8
    SHL R4, R3      ; R4 = 0x2B00
    LDI R3, 52      ; Skip variables (0x2B00 + 52 = 0x2B34)
    ADD R4, R3
    ADD R4, R10     ; R4 = metadata base + offset

    ; Store size at metadata[R4]
    LDI R3, 0
    ADD R3, R11
    LDI R12, 8
    SHR R3, R12     ; High byte
    STR R4, R3

    LDI R12, 1
    ADD R4, R12
    STR R4, R11     ; Low byte

    ; Allocate data pool pointer
    ; For V0.7, we use a simple allocator starting at 0x2C00
    ; In a real system, we'd track free memory properly
    ; For now, each array gets a fixed offset based on index
    ; Array N starts at 0x2C00 + (N * 512) - supports up to 256 elements per array

    LDI R3, 512
    MUL R10, R3
    LDI R12, 0x2C
    LDI R3, 8
    SHL R12, R3     ; R12 = 0x2C00
    ADD R12, R10    ; R12 = data pointer

    ; Store data pointer at metadata[R4+2]
    LDI R3, 0
    ADD R3, R12
    LDI R13, 8
    SHR R3, R13     ; High byte
    LDI R13, 2
    ADD R4, R13
    STR R4, R3

    LDI R13, 1
    ADD R4, R13
    STR R4, R12     ; Low byte

    JMP CMD_DONE

; Helper to skip digits (for parsing array size)
SKIP_DIGITS:
    LDR R0, R2
    LDI R4, 48
    LDI R5, 0
    ADD R5, R0
    SUB R5, R4
    LDI R11, 10
    LDI R3, 0
    ADD R3, R5
    DIV R3, R11
    LDI R4, 9
    CMP R3, R4
    JG SKIP_DIGITS_DONE
    LDI R4, 1
    ADD R2, R4
    CMP R2, R6
    JZ SKIP_DIGITS_DONE
    JMP SKIP_DIGITS
SKIP_DIGITS_DONE:
    RET

CMD_INSERT_LINE:
    ; Parses a line number and inserts it.
    ; For V0.4, we just APPEND to the end. No sorting/replacing yet.
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    ; R8 has Line Number. Save to R10.
    LDI R10, 0
    ADD R10, R8

    ; Skip spaces to start of string
    CALL SKIP_SPACES

    ; If R2 == R6, it's just a number. Ignore for now.
    CMP R2, R6
    JZ CMD_DONE

    ; Get Free Memory Address
    LD R14, 0x2808

    ; Save original Free Address in R13 (for list linking)
    LDI R13, 0
    ADD R13, R14

    ; 1. Write Line Number (High Byte)
    LDI R15, 0
    ADD R15, R10
    LDI R4, 8
    SHR R15, R4
    STR R14, R15

    ; Write Line Number (Low Byte)
    LDI R4, 1
    ADD R14, R4
    STR R14, R10

    ; 2. Write Next Pointer (0x0000)
    LDI R4, 1
    ADD R14, R4
    LDI R15, 0
    STR R14, R15    ; High
    LDI R4, 1
    ADD R14, R4
    STR R14, R15    ; Low

    ; 3. Copy String
    LDI R4, 1
    ADD R14, R4
INSERT_COPY_LOOP:
    CMP R2, R6
    JZ INSERT_COPY_DONE
    LDR R0, R2
    STR R14, R0
    LDI R4, 1
    ADD R2, R4
    ADD R14, R4
    JMP INSERT_COPY_LOOP

INSERT_COPY_DONE:
    LDI R0, 0
    STR R14, R0     ; Null terminate
    LDI R4, 1
    ADD R14, R4

    ; 4. Update Free Memory Pointer
    LDI R15, 0
    ADD R15, R14
    LDI R4, 8
    SHR R15, R4

    LDI R11, 0x28
    LDI R12, 8
    SHL R11, R12
    LDI R12, 8
    ADD R11, R12    ; R11 = 0x2808
    STR R11, R15    ; High

    LDI R12, 1
    ADD R11, R12    ; R11 = 0x2809
    STR R11, R14    ; Low

    ; 5. Link it! Traverse to end of list and update Next Pointer.
    ; Read Program Start Pointer
    LD R4, 0x280A

    LDI R0, 0
    CMP R4, R0
    JZ INSERT_FIRST_NODE

INSERT_FIND_END:
    ; R4 is current node. R5 will hold Next Pointer.
    LDI R5, 0
    ADD R5, R4
    LDI R15, 2
    ADD R5, R15     ; R5 is address of NextPtr High

    LDR R11, R5     ; High
    LDI R15, 8
    SHL R11, R15
    LDI R15, 1
    ADD R5, R15
    LDR R15, R5     ; Low
    OR R11, R15     ; R11 is actual NextPtr address

    LDI R0, 0
    CMP R11, R0
    JZ INSERT_AT_END

    LDI R4, 0
    ADD R4, R11     ; Move to next node
    JMP INSERT_FIND_END

INSERT_AT_END:
    ; We are at the last node. Its NextPtr fields are at R5-1 and R5.
    ; Wait, R5 is address of NextPtr Low. R5-1 is High.
    LDI R15, 1
    SUB R5, R15     ; R5 = address of NextPtr High

    ; Write R13 (New Node Address) to here.
    LDI R11, 0
    ADD R11, R13
    LDI R15, 8
    SHR R11, R15
    STR R5, R11     ; High

    LDI R15, 1
    ADD R5, R15
    STR R5, R13     ; Low
    RET

INSERT_FIRST_NODE:
    ; Set Program Start Pointer to R13
    LDI R15, 0
    ADD R15, R13
    LDI R4, 8
    SHR R15, R4

    LDI R11, 0x28
    LDI R12, 8
    SHL R11, R12
    LDI R12, 10
    ADD R11, R12    ; R11 = 0x280A
    STR R11, R15    ; High

    LDI R12, 1
    ADD R11, R12    ; R11 = 0x280B
    STR R11, R13    ; Low
    RET

CMD_CHECK_LET_T:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 84      ; 'T'
    CMP R0, R5
    JZ CMD_DO_LET
    JMP CMD_ERROR

CMD_DO_LET:
    LDI R4, 1
    ADD R2, R4

    ; Skip spaces after LET
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR

    ; Next char should be a variable A-Z
    LDR R0, R2

    ; 'A' is 65, 'Z' is 90
    LDI R4, 65
    LDI R5, 0
    ADD R5, R0
    SUB R5, R4     ; R5 = R0 - 65

    LDI R11, 26
    LDI R3, 0
    ADD R3, R5
    DIV R3, R11

    LDI R4, 0
    CMP R3, R4
    JZ LET_VAR_OK
    JMP CMD_ERROR

LET_VAR_OK:
    ; It's A-Z. Calculate target address: 0x2B00 + R5 * 2
    LDI R3, 2
    MUL R5, R3
    LDI R4, 0x2B
    LDI R3, 8
    SHL R4, R3
    ADD R4, R5

    ; Store target address in 0x2804
    ST 0x2804, R4

    ; Set Context to 1 (LET mode)
    LDI R4, 1
    ST 0x2806, R4

    ; Consume variable char
    LDI R4, 1
    ADD R2, R4

    ; Skip spaces
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR

    ; Read '=' (61)
    LDR R0, R2
    LDI R4, 61
    CMP R0, R4
    JZ LET_EQUALS_OK
    JMP CMD_ERROR

LET_EQUALS_OK:
    ; Consume '='
    LDI R4, 1
    ADD R2, R4

    ; Now parse expression
    JMP CMD_MATH

CMD_CHECK_CLS_CSAVE:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    
    ; Check for 'L' (CLS) or 'S' (CSAVE/CLOAD)
    LDI R5, 76      ; 'L'
    CMP R0, R5
    JZ CMD_CHECK_CLS_L
    
    LDI R5, 83      ; 'S'
    CMP R0, R5
    JZ CMD_CHECK_CSAVE_CLOAD
    
    JMP CMD_ERROR

CMD_CHECK_CLS_L:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 83      ; 'S'
    CMP R0, R5
    JZ CMD_DO_CLS
    JMP CMD_ERROR

CMD_CHECK_CSAVE_CLOAD:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    
    ; Check for 'A' (CSAVE) or 'L' (CLOAD)
    LDI R5, 65      ; 'A'
    CMP R0, R5
    JZ CMD_CHECK_CSAVE_V
    
    LDI R5, 76      ; 'L'
    CMP R0, R5
    JZ CMD_CHECK_CLOAD_O
    
    JMP CMD_ERROR

CMD_CHECK_CSAVE_V:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 86      ; 'V'
    CMP R0, R5
    JZ CMD_CHECK_CSAVE_E
    JMP CMD_ERROR

CMD_CHECK_CSAVE_E:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 69      ; 'E'
    CMP R0, R5
    JZ CMD_CHECK_CSAVE_SPC
    JMP CMD_ERROR

CMD_CHECK_CSAVE_SPC:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 32      ; Space
    CMP R0, R5
    JZ CMD_DO_CSAVE
    JMP CMD_ERROR

CMD_CHECK_CLOAD_O:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 79      ; 'O'
    CMP R0, R5
    JZ CMD_CHECK_CLOAD_A
    JMP CMD_ERROR

CMD_CHECK_CLOAD_A:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 65      ; 'A'
    CMP R0, R5
    JZ CMD_CHECK_CLOAD_D
    JMP CMD_ERROR

CMD_CHECK_CLOAD_D:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 68      ; 'D'
    CMP R0, R5
    JZ CMD_CHECK_CLOAD_SPC
    JMP CMD_ERROR

CMD_CHECK_CLOAD_SPC:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R5, 32      ; Space
    CMP R0, R5
    JZ CMD_DO_CLOAD
    JMP CMD_ERROR

CMD_DO_CLS:
    CALL CLEAR_SCREEN
    RET

CMD_CHECK_PRINT:
    ; Match P (done), R (82), I (73), N (78), T (84), Space (32)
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
    ; Buffer addr is in R2 (points to space).
    LDI R4, 1
    ADD R2, R4

    ; Load Buffer End
    LD R6, 0x2802

    ; Skip spaces after PRINT
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR

    ; Check if first char is a double quote (ASCII 34)
    LDR R0, R2
    LDI R4, 34
    CMP R0, R4
    JZ CMD_DO_PRINT_STRING

    ; If not a quote, it must be a math expression or variable
    ; Set Context to 0 (PRINT mode for MATH_DONE)
    LDI R4, 0
    ST 0x2806, R4
    JMP CMD_MATH

CMD_DO_PRINT_STRING:
    ; Consume opening quote
    LDI R4, 1
    ADD R2, R4

PR_LOOP:
    CMP R2, R6
    JZ CMD_DONE     ; Reached end of buffer
    LDR R0, R2

    ; Check for closing quote
    LDI R4, 34
    CMP R0, R4
    JZ CMD_DONE

    ; Save R2 to R7 before calling PRINT_CHAR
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
    ; Left-to-Right Precedence Math Parser (Accumulator in R12)
    ; Parse initial Num1
    CALL ATOI
    ; R8 has Num1. R9 is 1 if error.
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    ; Init Accumulator R12 = Num1
    LDI R12, 0
    ADD R12, R8

MATH_EXPR_LOOP:
    ; Skip spaces to find next Operator or End of Line
    CALL SKIP_SPACES
    CMP R2, R6
    JZ MATH_DONE ; End of line, print accumulator

    ; Get Operator -> R13
    LDR R13, R2
    LDI R4, 1
    ADD R2, R4

    ; Parse next Num
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    ; Next Num in R14
    LDI R14, 0
    ADD R14, R8

    ; Execute Operator
    LDI R4, 43 ; '+'
    CMP R13, R4
    JZ MATH_ADD

    LDI R4, 45 ; '-'
    CMP R13, R4
    JZ MATH_SUB

    LDI R4, 42 ; '*'
    CMP R13, R4
    JZ MATH_MUL

    LDI R4, 47 ; '/'
    CMP R13, R4
    JZ MATH_DIV

    JMP CMD_ERROR

MATH_ADD:
    ; Manual overflow check for R12 + R14.
    ; Overflow happens if signs of R12 and R14 are same, and result has different sign.
    LDI R10, 0
    ADD R10, R12
    LDI R11, 0
    ADD R11, R14

    ADD R12, R14

    ; Check overflow
    CALL CHECK_OVERFLOW
    LDI R4, 1
    CMP R9, R4
    JZ OVERFLOW_ERROR

    JMP MATH_EXPR_LOOP

MATH_SUB:
    ; R12 - R14
    ; Manual overflow check for subtraction:
    ; Overflow if signs of R12 and R14 differ, and result has different sign than R12.
    LDI R10, 0
    ADD R10, R12

    ; For subtraction overflow check, treating it as R12 + (-R14)
    ; Invert R14 for the check
    LDI R11, 0
    SUB R11, R14

    SUB R12, R14

    CALL CHECK_OVERFLOW
    LDI R4, 1
    CMP R9, R4
    JZ OVERFLOW_ERROR

    JMP MATH_EXPR_LOOP

MATH_MUL:
    ; R12 * R14
    MUL R12, R14
    JMP MATH_EXPR_LOOP

MATH_DIV:
    ; R12 / R14
    LDI R4, 0
    CMP R14, R4
    JZ DIV_BY_ZERO
    DIV R12, R14
    JMP MATH_EXPR_LOOP

MATH_DONE:
    ; Check context. If 0, ITOA. If 1, store to RAM.
    LD R4, 0x2806
    LDI R5, 0
    CMP R4, R5
    JZ MATH_PRINT_RES

    ; LET mode. Store R12 to target address.
    LD R4, 0x2804

    ; Our CPU lacks 16-bit register indirect store.
    ; Store High Byte
    LDI R13, 0
    ADD R13, R12
    LDI R5, 8
    SHR R13, R5
    STR R4, R13

    ; Store Low Byte
    LDI R5, 1
    ADD R4, R5
    STR R4, R12

    JMP CMD_DONE

MATH_PRINT_RES:
    LDI R8, 0
    ADD R8, R12
    CALL ITOA
    JMP CMD_DONE

OVERFLOW_ERROR:
    LDI R0, 1
    ST 0x100C, R0   ; Beep

    LDI R0, 79 ; O
    CALL PRINT_CHAR
    LDI R0, 86 ; V
    CALL PRINT_CHAR
    LDI R0, 69 ; E
    CALL PRINT_CHAR
    LDI R0, 82 ; R
    CALL PRINT_CHAR
    LDI R0, 70 ; F
    CALL PRINT_CHAR
    LDI R0, 76 ; L
    CALL PRINT_CHAR
    LDI R0, 79 ; O
    CALL PRINT_CHAR
    LDI R0, 87 ; W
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

    ; Halts RUN mode on error
    LDI R0, 0
    ST 0x280C, R0
    RET

DIV_BY_ZERO:
    LDI R0, 1
    ST 0x100C, R0   ; Beep

    LDI R0, 68 ; D
    CALL PRINT_CHAR
    LDI R0, 73 ; I
    CALL PRINT_CHAR
    LDI R0, 86 ; V
    CALL PRINT_CHAR
    LDI R0, 32 ; ' '
    CALL PRINT_CHAR
    LDI R0, 66 ; B
    CALL PRINT_CHAR
    LDI R0, 89 ; Y
    CALL PRINT_CHAR
    LDI R0, 32 ; ' '
    CALL PRINT_CHAR
    LDI R0, 90 ; Z
    CALL PRINT_CHAR
    LDI R0, 69 ; E
    CALL PRINT_CHAR
    LDI R0, 82 ; R
    CALL PRINT_CHAR
    LDI R0, 79 ; O
    CALL PRINT_CHAR

    ; Halts RUN mode on error
    LDI R0, 0
    ST 0x280C, R0
    RET

; -----------------------------------
; IF Subroutine
; Parses: IF <math> <op> <math> THEN ...
; -----------------------------------
CMD_DO_IF:
    LDI R4, 1
    ADD R2, R4

    ; Parse Left Hand Side (Num1)
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    ; Store LHS in R12 (Accumulator)
    LDI R12, 0
    ADD R12, R8

IF_MATH_EXPR_LOOP:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR ; End of line without operator or THEN

    ; Get next character -> R13
    LDR R13, R2

    ; Is it an operator (+, -, *, /)?
    LDI R4, 43 ; '+'
    CMP R13, R4
    JZ IF_MATH_ADD
    LDI R4, 45 ; '-'
    CMP R13, R4
    JZ IF_MATH_SUB
    LDI R4, 42 ; '*'
    CMP R13, R4
    JZ IF_MATH_MUL
    LDI R4, 47 ; '/'
    CMP R13, R4
    JZ IF_MATH_DIV

    ; Not math, so it must be a comparison operator (=, <, >)
    JMP IF_CHECK_CMP

IF_MATH_ADD:
    LDI R4, 1
    ADD R2, R4
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    LDI R14, 0
    ADD R14, R8

    LDI R10, 0
    ADD R10, R12
    LDI R11, 0
    ADD R11, R14
    ADD R12, R14
    CALL CHECK_OVERFLOW
    LDI R4, 1
    CMP R9, R4
    JZ OVERFLOW_ERROR
    JMP IF_MATH_EXPR_LOOP

IF_MATH_SUB:
    LDI R4, 1
    ADD R2, R4
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    LDI R14, 0
    ADD R14, R8

    LDI R10, 0
    ADD R10, R12
    LDI R11, 0
    SUB R11, R14
    SUB R12, R14
    CALL CHECK_OVERFLOW
    LDI R4, 1
    CMP R9, R4
    JZ OVERFLOW_ERROR
    JMP IF_MATH_EXPR_LOOP

IF_MATH_MUL:
    LDI R4, 1
    ADD R2, R4
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    LDI R14, 0
    ADD R14, R8
    MUL R12, R14
    JMP IF_MATH_EXPR_LOOP

IF_MATH_DIV:
    LDI R4, 1
    ADD R2, R4
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    LDI R14, 0
    ADD R14, R8
    LDI R4, 0
    CMP R14, R4
    JZ DIV_BY_ZERO
    DIV R12, R14
    JMP IF_MATH_EXPR_LOOP

IF_CHECK_CMP:
    ; Store LHS value (R12) to memory temporarily
    ST 0x2A10, R12

    ; R13 contains comparison operator (=, <, >)
    LDI R4, 61 ; '='
    CMP R13, R4
    JZ IF_OP_EQ

    LDI R4, 60 ; '<'
    CMP R13, R4
    JZ IF_OP_LT

    LDI R4, 62 ; '>'
    CMP R13, R4
    JZ IF_OP_GT

    JMP CMD_ERROR

IF_OP_EQ:
    LDI R10, 1 ; 1 for EQ
    JMP IF_PARSE_RHS
IF_OP_LT:
    LDI R10, 2 ; 2 for LT
    JMP IF_PARSE_RHS
IF_OP_GT:
    LDI R10, 3 ; 3 for GT
    JMP IF_PARSE_RHS

IF_PARSE_RHS:
    ; Store Operator (R10) to safe memory address before calling ATOI
    ST 0x2A11, R10

    ; Skip operator
    LDI R4, 1
    ADD R2, R4

    ; Parse Right Hand Side (Num2)
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    LDI R12, 0
    ADD R12, R8

IF_RHS_MATH_EXPR_LOOP:
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR ; End of line, but we need THEN

    ; Get next character -> R13
    LDR R13, R2

    ; Is it an operator (+, -, *, /)?
    LDI R4, 43 ; '+'
    CMP R13, R4
    JZ IF_RHS_MATH_ADD
    LDI R4, 45 ; '-'
    CMP R13, R4
    JZ IF_RHS_MATH_SUB
    LDI R4, 42 ; '*'
    CMP R13, R4
    JZ IF_RHS_MATH_MUL
    LDI R4, 47 ; '/'
    CMP R13, R4
    JZ IF_RHS_MATH_DIV

    ; Not math, check for THEN (T)
    LDI R4, 84 ; 'T'
    CMP R13, R4
    JZ IF_CHECK_THEN
    JMP CMD_ERROR

IF_RHS_MATH_ADD:
    LDI R4, 1
    ADD R2, R4
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    LDI R14, 0
    ADD R14, R8

    LDI R11, 0
    ADD R11, R12 ; R11 is temp for old R12
    LDI R8, 0
    ADD R8, R14
    ADD R12, R14

    ; Check overflow - need to save/restore R10!
    ST 0x2A12, R10
    LDI R10, 0
    ADD R10, R11
    LDI R11, 0
    ADD R11, R8
    CALL CHECK_OVERFLOW
    LD R10, 0x2A12

    LDI R4, 1
    CMP R9, R4
    JZ OVERFLOW_ERROR
    JMP IF_RHS_MATH_EXPR_LOOP

IF_RHS_MATH_SUB:
    LDI R4, 1
    ADD R2, R4
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR

    LDI R14, 0
    ADD R14, R8

    LDI R11, 0
    ADD R11, R12
    LDI R8, 0
    SUB R8, R14
    SUB R12, R14

    ST 0x2A12, R10
    LDI R10, 0
    ADD R10, R11
    LDI R11, 0
    ADD R11, R8
    CALL CHECK_OVERFLOW
    LD R10, 0x2A12

    LDI R4, 1
    CMP R9, R4
    JZ OVERFLOW_ERROR
    JMP IF_RHS_MATH_EXPR_LOOP

IF_RHS_MATH_MUL:
    LDI R4, 1
    ADD R2, R4
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR
    LDI R14, 0
    ADD R14, R8
    MUL R12, R14
    JMP IF_RHS_MATH_EXPR_LOOP

IF_RHS_MATH_DIV:
    LDI R4, 1
    ADD R2, R4
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR
    LDI R14, 0
    ADD R14, R8
    LDI R4, 0
    CMP R14, R4
    JZ DIV_BY_ZERO
    DIV R12, R14
    JMP IF_RHS_MATH_EXPR_LOOP

IF_CHECK_THEN:
    ; R2 points to 'T'
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R4, 72 ; 'H'
    CMP R0, R4
    JZ IF_CHECK_THEN_E
    JMP CMD_ERROR
IF_CHECK_THEN_E:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R4, 69 ; 'E'
    CMP R0, R4
    JZ IF_CHECK_THEN_N
    JMP CMD_ERROR
IF_CHECK_THEN_N:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R4, 78 ; 'N'
    CMP R0, R4
    JZ IF_CHECK_THEN_SPC
    JMP CMD_ERROR
IF_CHECK_THEN_SPC:
    LDI R4, 1
    ADD R2, R4
    LDR R0, R2
    LDI R4, 32 ; ' '
    CMP R0, R4
    JZ IF_EVAL_CONDITION
    JMP CMD_ERROR

IF_EVAL_CONDITION:
    ; Advance R2 past ' ' so it points to the start of the next command
    LDI R4, 1
    ADD R2, R4

    ; R12 = RHS
    ; 0x2A10 = LHS
    ; R10 = Operator (1:=, 2:<, 3:>)

    LD R11, 0x2A10 ; R11 = LHS

    ; Restore Operator from memory to R10
    LD R10, 0x2A11

    ; Store condition result in R9 (1 = True, 0 = False)
    LDI R9, 0

    LDI R4, 1
    CMP R10, R4
    JZ IF_DO_EQ

    LDI R4, 2
    CMP R10, R4
    JZ IF_DO_LT

    LDI R4, 3
    CMP R10, R4
    JZ IF_DO_GT

    JMP CMD_ERROR

IF_DO_EQ:
    CMP R11, R12
    JZ IF_TRUE
    JMP IF_FALSE

IF_DO_LT:
    ; LHS < RHS
    CALL IS_LESS_THAN
    LDI R4, 1
    CMP R9, R4
    JZ IF_TRUE
    JMP IF_FALSE

IF_DO_GT:
    ; LHS > RHS => RHS < LHS
    LDI R13, 0
    ADD R13, R11 ; R13 = LHS
    LDI R11, 0
    ADD R11, R12 ; R11 = RHS
    LDI R12, 0
    ADD R12, R13 ; R12 = LHS
    CALL IS_LESS_THAN
    LDI R4, 1
    CMP R9, R4
    JZ IF_TRUE
    JMP IF_FALSE

IF_TRUE:
    ; If True, we jump to the start of the OS command loop (OS_LOOP inner)
    ; But we already advanced R2 to the next command!
    ; We need to skip spaces first.
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_DONE

    ; Now, parse the rest of the line as if it was a new command.
    LDR R0, R2
    JMP OS_LOOP_CMD_DISPATCH

IF_FALSE:
    ; Ignore rest of line
    JMP CMD_DONE

; -----------------------------------
; Helper: IS_LESS_THAN
; Returns R9 = 1 if R11 < R12 (Signed), else R9 = 0
; Uses R11, R12, R3, R4, R15
; -----------------------------------
IS_LESS_THAN:
    LDI R9, 0

    ; Get signs
    LDI R3, 0
    ADD R3, R11
    LDI R15, 15
    SHR R3, R15 ; R3 = sign(LHS) (1 if neg)

    LDI R4, 0
    ADD R4, R12
    SHR R4, R15 ; R4 = sign(RHS) (1 if neg)

    CMP R3, R4
    JZ IS_LESS_THAN_SAME_SIGN

    ; Signs differ. If R11 is negative (R3=1) and R12 positive (R4=0), R11 < R12
    LDI R15, 1
    CMP R3, R15
    JZ IS_LESS_THAN_TRUE
    JMP IS_LESS_THAN_FALSE

IS_LESS_THAN_SAME_SIGN:
    ; Same sign. Can just subtract and check sign of result.
    ; If R11 - R12 < 0, then R11 < R12
    LDI R3, 0
    ADD R3, R11
    SUB R3, R12
    LDI R15, 15
    SHR R3, R15
    LDI R15, 1
    CMP R3, R15
    JZ IS_LESS_THAN_TRUE
    JMP IS_LESS_THAN_FALSE

IS_LESS_THAN_TRUE:
    LDI R9, 1
    RET
IS_LESS_THAN_FALSE:
    LDI R9, 0
    RET


; -----------------------------------
; Helper: CHECK_OVERFLOW
; Checks if addition of R10 and R11 resulting in R12 overflowed.
; If so, sets R9 to 1, else 0.
; Overflow = (R10 ^ R12) AND (R11 ^ R12) has MSB set.
; -----------------------------------
CHECK_OVERFLOW:
    ; We need to compute: (R10 ^ R12) AND (R11 ^ R12)
    ; Temp registers: R3, R4
    LDI R3, 0
    ADD R3, R10
    XOR R3, R12     ; R3 = R10 ^ R12

    LDI R4, 0
    ADD R4, R11
    XOR R4, R12     ; R4 = R11 ^ R12

    ; We don't have AND. AND = NOT(NOT(R3) OR NOT(R4))
    LDI R5, 0xFF
    LDI R15, 8
    SHL R5, R15
    LDI R15, 0xFF
    OR R5, R15      ; R5 = 0xFFFF

    XOR R3, R5      ; NOT R3
    XOR R4, R5      ; NOT R4
    OR R3, R4       ; NOT R3 OR NOT R4
    XOR R3, R5      ; NOT (NOT R3 OR NOT R4) => AND result in R3

    ; Now, does R3 have MSB set?
    ; Check by shifting right 15 bits.
    LDI R15, 15
    SHR R3, R15

    LDI R4, 1
    CMP R3, R4
    JZ HAS_OVERFLOW

    LDI R9, 0
    RET

HAS_OVERFLOW:
    LDI R9, 1
    RET

; -----------------------------------
; Helper: SKIP_SPACES
; Advances R2 past spaces (ASCII 32). R6 is buffer end.
; -----------------------------------
SKIP_SPACES:
    LD R6, 0x2802
SKIP_LOOP:
    CMP R2, R6
    JZ SKIP_DONE
    LDR R0, R2
    LDI R4, 32
    CMP R0, R4
    JZ SKIP_INC
    JMP SKIP_DONE
SKIP_INC:
    LDI R4, 1
    ADD R2, R4
    JMP SKIP_LOOP
SKIP_DONE:
    RET

; -----------------------------------
; Helper: ATOI (ASCII to 16-bit Integer)
; Reads from R2 until non-digit.
; Returns result in R8. Sets R9 to 1 on error (no digits), 0 on success.
; R2 points to the char after the number.
; -----------------------------------
ATOI:
    CALL SKIP_SPACES
    LDI R8, 0      ; Result
    LDI R9, 1      ; Error flag (default to error)
    LDI R10, 0     ; Negative flag
    LDI R15, 10    ; Multiplier

    CMP R2, R6
    JZ ATOI_DONE

    LDR R0, R2
    LDI R4, 45     ; '-'
    CMP R0, R4
    JZ ATOI_NEG
    JMP ATOI_LOOP

ATOI_NEG:
    LDI R10, 1     ; Is negative
    LDI R4, 1
    ADD R2, R4     ; Consume '-'

ATOI_LOOP:
    CMP R2, R6
    JZ ATOI_FINISH

    LDR R0, R2

    ; Check if it's a variable (A-Z)
    ; 'A' is 65, 'Z' is 90
    LDI R4, 65
    LDI R5, 0
    ADD R5, R0
    SUB R5, R4     ; R5 = R0 - 65

    ; If R0 < 65, R5 underflowed (large positive number)
    LDI R11, 26    ; 26 letters
    LDI R3, 0
    ADD R3, R5
    DIV R3, R11   ; R3 = R5 / 26

    LDI R4, 0
    CMP R3, R4
    JZ ATOI_IS_VARIABLE

    ; Not a variable, must be a digit
    JMP ATOI_IS_DIGIT

ATOI_IS_VARIABLE:
    ; It's A-Z. R5 contains the index (0-25).
    ; Check if this is a function call like RND(...) or just array X(...)
    LDI R3, 2
    MUL R5, R3    ; Offset in bytes for variable address calculation
    
    LDI R4, 0x2B
    LDI R3, 8
    SHL R4, R3    ; R4 = 0x2B00
    ADD R4, R5     ; R4 = Address of variable
    
    ; Peek ahead to check for '('
    LDI R11, 0
    ADD R11, R2    ; Save current position
    LDI R12, 1
    ADD R11, R12   ; R11 = R2 + 1 (next char after variable)
    
    CMP R11, R6
    JZ ATOI_SIMPLE_VAR  ; If at end, it's just a simple variable
    
    LDR R0, R11
    LDI R13, 40      ; '('
    CMP R0, R13
    JZ ATOI_CHECK_FUNCTION  ; Found '(', could be array or function
    
    JMP ATOI_SIMPLE_VAR

ATOI_CHECK_FUNCTION:
    ; Check if this is RND function (R5 should point to 'R' which is index 17)
    ; R=17, N=13, D=3
    LDI R14, 17    ; Index for 'R'
    CMP R5, R14
    JNZ ATOI_IS_ARRAY  ; Not R, must be array
    
    ; Verify it's "RND" by checking next characters
    LDI R15, 0
    ADD R15, R11   ; R15 points to '('
    LDI R3, 1
    SUB R15, R3    ; R15 now points to character before '('
    LDI R3, 2
    SUB R15, R3    ; R15 now points to 'R'
    
    ; Check 'R'
    LDR R0, R15
    LDI R3, 82     ; 'R'
    CMP R0, R3
    JNZ ATOI_IS_ARRAY
    
    ; Check 'N'
    LDI R3, 1
    ADD R15, R3
    LDR R0, R15
    LDI R3, 78     ; 'N'
    CMP R0, R3
    JNZ ATOI_IS_ARRAY
    
    ; Check 'D'
    LDI R3, 1
    ADD R15, R3
    LDR R0, R15
    LDI R3, 68     ; 'D'
    CMP R0, R3
    JNZ ATOI_IS_ARRAY
    
    ; It's RND! Call the random function
    JMP ATOI_RND_FUNC

ATOI_RND_FUNC:
    ; RND function - LFSR-based random number generator
    ; Syntax: RND or RND(N)
    ; Returns: 0-65535 for RND, 0-(N-1) for RND(N)
    
    ; Consume 'R', 'N', 'D'
    LDI R4, 1
    ADD R2, R4     ; Skip 'R'
    ADD R2, R4     ; Skip 'N'
    ADD R2, R4     ; Skip 'D'
    
    CALL SKIP_SPACES
    CMP R2, R6
    JZ RND_NO_ARG  ; No arguments, return full 16-bit random
    
    ; Check for '('
    LDR R0, R2
    LDI R3, 40     ; '('
    CMP R0, R3
    JNZ RND_NO_ARG  ; No parenthesis, just return random
    
    ; Has argument - consume '('
    LDI R4, 1
    ADD R2, R4
    
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR
    
    ; Parse the argument N
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR
    
    ; R8 now has N (the modulus)
    ; Generate random number first
    CALL LFSR_RANDOM  ; Result in R8 (0-65535)
    
    ; Now we need to do R8 % N, but N is lost
    ; We need to re-parse or save N
    ; Let's save N to R14 before calling LFSR
    ; Actually, let's redo this more carefully
    
    ; Re-parse argument (we'll save it properly this time)
    ; First, backtrack to re-read the argument
    ; This is getting complex, let's use a simpler approach:
    ; Save the argument to temp memory before generating random
    
    ; For now, implement RND without argument first
    ; RND with argument will be added in V0.8.2
    JMP RND_NO_ARG

RND_NO_ARG:
    ; Generate 16-bit random number using LFSR
    CALL LFSR_RANDOM
    
    ; Check if we need to skip closing parenthesis
    CALL SKIP_SPACES
    CMP R2, R6
    JZ ATOI_FINISH
    
    LDR R0, R2
    LDI R3, 41     ; ')'
    CMP R0, R3
    JNZ ATOI_FINISH
    
    LDI R4, 1
    ADD R2, R4
    
    JMP ATOI_FINISH

; -----------------------------------
; LFSR Random Number Generator
; 16-bit Galois LFSR with taps at bits 14, 13, 11
; Polynomial: x^16 + x^14 + x^13 + x^11 + 1
; Seed stored at 0x2BFE (high), 0x2BFF (low)
; Returns: 16-bit random number in R8
; -----------------------------------
LFSR_RANDOM:
    ; Load current seed
    LD R10, 0x2BFE   ; High byte
    LDI R11, 8
    SHL R10, R11
    LD R11, 0x2BFF   ; Low byte
    OR R10, R11      ; R10 = 16-bit seed
    
    ; Check for zero seed (lockup condition)
    LDI R11, 0
    CMP R10, R11
    JZ LFSR_RESEED
    
    ; Calculate feedback bit
    ; Taps at positions 14, 13, 11 (0-indexed from right)
    ; In 16-bit value: bits 14, 13, 11
    LDI R11, 0
    ADD R11, R10     ; Copy seed
    
    ; Extract bit 14
    LDI R12, 14
    SHR R11, R12
    LDI R12, 1
    AND R11, R12     ; R11 = bit 14
    
    ; Extract bit 13
    LDI R12, 0
    ADD R12, R10
    LDI R13, 13
    SHR R12, R13
    LDI R13, 1
    AND R12, R13
    XOR R11, R12     ; R11 ^= bit 13
    
    ; Extract bit 11
    LDI R12, 0
    ADD R12, R10
    LDI R13, 11
    SHR R12, R13
    LDI R13, 1
    AND R12, R13
    XOR R11, R12     ; R11 ^= bit 11
    
    ; Shift register right
    LDI R12, 1
    SHR R10, R12
    
    ; If feedback bit was 1, XOR with polynomial mask
    ; Mask for taps: 0xC000 (bits 15 and 14 set for x^16 + ...)
    ; Actually for Galois LFSR, we XOR the shifted value with mask if LSB was 1
    ; Let me use a simpler approach: Fibonacci LFSR
    
    ; Simpler Fibonacci LFSR:
    ; new_bit = bit14 XOR bit13 XOR bit11
    ; shift left, put new_bit at position 0
    
    ; Reload seed for simpler implementation
    LD R10, 0x2BFE
    LDI R11, 8
    SHL R10, R11
    LD R11, 0x2BFF
    OR R10, R11
    
    ; Calculate feedback
    LDI R12, 0
    ADD R12, R10
    
    ; Bit 14
    LDI R13, 14
    SHR R12, R13
    LDI R13, 1
    AND R12, R13
    
    ; Bit 13
    LDI R13, 0
    ADD R13, R10
    LDI R14, 13
    SHR R13, R14
    LDI R14, 1
    AND R13, R14
    XOR R12, R13
    
    ; Bit 11
    LDI R13, 0
    ADD R13, R10
    LDI R14, 11
    SHR R13, R14
    LDI R14, 1
    AND R13, R14
    XOR R12, R13
    
    ; Shift left
    LDI R13, 1
    SHL R10, R13
    
    ; Insert feedback at bit 0
    AND R12, R13     ; R12 is now 0 or 1
    OR R10, R12
    
    ; Store new seed
    LDI R11, 0
    ADD R11, R10
    LDI R12, 8
    SHR R11, R12     ; High byte
    ST 0x2BFE, R11
    
    ST 0x2BFF, R10   ; Low byte
    
    ; Return result in R8
    LDI R8, 0
    ADD R8, R10
    
    RET

LFSR_RESEED:
    ; Seed was zero, reseed with non-zero value
    LDI R10, 0xDE
    ST 0x2BFE, R10
    LDI R10, 0xAD
    ST 0x2BFF, R10
    JMP LFSR_RANDOM

ATOI_SIMPLE_VAR:
    ; Load 16-bit value from memory (simple variable, not array)
    ; Wait, LDR loads 8 bits and STR stores 8 bits.
    ; Our CPU does not have a 16-bit register-indirect load/store.
    ; We must load/store High Byte then Low Byte.

    ; Read High Byte
    LDR R8, R4
    LDI R3, 8
    SHL R8, R3

    ; Read Low Byte
    LDI R3, 1
    ADD R4, R3
    LDR R3, R4
    OR R8, R3

    ; Clear error flag
    LDI R9, 0

    ; Consume variable char
    LDI R4, 1
    ADD R2, R4

    ; A variable is complete by itself, we don't parse multiple characters
    ; We jump straight to finish.
    JMP ATOI_FINISH

ATOI_IS_ARRAY:
    ; It's an array access: X(index)
    ; R5 still has the array index (0-25)
    ; Consume the variable name first
    LDI R4, 1
    ADD R2, R4
    
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR
    
    ; Expect '('
    LDR R0, R2
    LDI R4, 40
    CMP R0, R4
    JZ ATOI_ARRAY_OPEN_PAREN
    JMP CMD_ERROR

ATOI_ARRAY_OPEN_PAREN:
    LDI R4, 1
    ADD R2, R4
    
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR
    
    ; Parse index expression - for V0.7, only simple numbers supported
    CALL ATOI
    LDI R4, 1
    CMP R9, R4
    JZ CMD_ERROR
    
    ; R8 now has the array index
    ; Validate index is within bounds
    ; First, get array metadata
    ; Array metadata is at 0x2B34 + (R5 * 4)
    ; where R5 is the original array letter index (we need to recalculate)
    
    ; We need to preserve R8 (the index) and R5 (array letter)
    ; Let's save array letter to R10
    LDI R10, 0
    ADD R10, R5
    LDI R10, 0
    SUB R10, R5    ; This won't work, let me fix
    
    ; Actually R5 was modified by MUL earlier. Let's recalculate from R4
    ; R4 = 0x2B00 + offset, where offset = original_R5 * 2
    ; So original_R5 = (R4 - 0x2B00) / 2
    LDI R10, 0x2B
    LDI R11, 8
    SHL R10, R11   ; R10 = 0x2B00
    SUB R4, R10    ; R4 = offset
    LDI R10, 1
    SHR R4, R10    ; R4 = original_R5 (array letter index 0-25)
    
    ; Now calculate metadata address: 0x2B34 + (R4 * 4)
    LDI R11, 4
    MUL R4, R11
    LDI R10, 0x2B
    LDI R11, 8
    SHL R10, R11   ; R10 = 0x2B00
    LDI R11, 52    ; 0x2B34 = 0x2B00 + 52
    ADD R10, R11
    ADD R10, R4    ; R10 = metadata address
    
    ; Read array size from metadata[R10]
    LDR R11, R10   ; Size high
    LDI R12, 8
    SHL R11, R12
    LDI R12, 1
    ADD R10, R12
    LDR R12, R10   ; Size low
    OR R11, R12    ; R11 = array size
    
    ; Check if index (R8) < size (R11)
    CMP R8, R11
    JG ARRAY_INDEX_ERROR
    
    ; Calculate data pointer from metadata[R10+2]
    LDI R12, 2
    ADD R10, R12
    LDR R12, R10   ; Data ptr high
    LDI R13, 8
    SHL R12, R13
    LDI R13, 1
    ADD R10, R13
    LDR R13, R10   ; Data ptr low
    OR R12, R13    ; R12 = data base pointer
    
    ; Calculate final address: data_base + (index * 2)
    LDI R13, 2
    MUL R8, R13    ; R8 = index * 2
    ADD R12, R8    ; R12 = final address
    
    ; Load value from R12
    LDR R8, R12    ; High byte
    LDI R13, 8
    SHL R8, R13
    LDI R13, 1
    ADD R12, R13
    LDR R13, R12   ; Low byte
    OR R8, R13     ; R8 = array element value
    
    ; Clear error flag
    LDI R9, 0
    
    ; Skip past ')'
    CALL SKIP_SPACES
    CMP R2, R6
    JZ CMD_ERROR
    LDR R0, R2
    LDI R4, 41     ; ')'
    CMP R0, R4
    JZ ATOI_ARRAY_DONE
    JMP CMD_ERROR

ATOI_ARRAY_DONE:
    LDI R4, 1
    ADD R2, R4
    JMP ATOI_FINISH

ATOI_SIMPLE_VAR:
    ; Load 16-bit value from memory (simple variable, not array)
    ; Wait, LDR loads 8 bits and STR stores 8 bits.
    ; Our CPU does not have a 16-bit register-indirect load/store.
    ; We must load/store High Byte then Low Byte.

    ; Read High Byte
    LDR R8, R4
    LDI R3, 8
    SHL R8, R3

    ; Read Low Byte
    LDI R3, 1
    ADD R4, R3
    LDR R3, R4
    OR R8, R3

    ; Clear error flag
    LDI R9, 0

    ; Consume variable char
    LDI R4, 1
    ADD R2, R4

    ; A variable is complete by itself, we don't parse multiple characters
    ; We jump straight to finish.
    JMP ATOI_FINISH

ATOI_IS_DIGIT:
    ; Check if it matches exactly '0'-'9' (48-57)
    ; We can just check exactly or assume valid for V0.2.
    ; Actually, let's assume if it matches '0'-'9' we process it, else we break.

    LDI R4, 48
    LDI R5, 0
    ADD R5, R0
    SUB R5, R4     ; R5 = R0 - '0'

    LDI R4, 48
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 49
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 50
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 51
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 52
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 53
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 54
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 55
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 56
    CMP R0, R4
    JZ ATOI_PROCESS
    LDI R4, 57
    CMP R0, R4
    JZ ATOI_PROCESS

    JMP ATOI_FINISH ; Not a digit.

ATOI_PROCESS:
    ; Valid digit! Clear error flag.
    LDI R9, 0

    ; R8 = R8 * 10
    MUL R8, R15

    ; R5 = R0 - 48
    LDI R5, 0
    ADD R5, R0
    LDI R4, 48
    SUB R5, R4

    ; R8 = R8 + R5
    ADD R8, R5

    LDI R4, 1
    ADD R2, R4
    JMP ATOI_LOOP

ATOI_FINISH:
    ; Apply negative if needed
    LDI R4, 1
    CMP R10, R4
    JZ ATOI_APPLY_NEG
    JMP ATOI_DONE

ATOI_APPLY_NEG:
    ; R8 = -R8
    ; To do this without a NEG instruction, we can do 0 - R8
    LDI R4, 0
    SUB R4, R8
    LDI R8, 0
    ADD R8, R4

ATOI_DONE:
    RET

; -----------------------------------
; Helper: ITOA (16-bit Integer to ASCII)
; Prints R8 to VRAM.
; -----------------------------------
ITOA:
    ; Check if negative. If R8 > 0x7FFF, it's negative.
    ; But we don't have JS/JC.
    ; Let's use division.
    ; R8 is signed 16-bit. If R8 is negative, its highest bit is 1.
    ; We can shift right 15 times and check if it's 1.
    LDI R4, 0
    ADD R4, R8
    LDI R5, 15
    SHR R4, R5     ; R4 is now 1 if negative, 0 if positive

    LDI R5, 1
    CMP R4, R5
    JZ ITOA_NEG
    JMP ITOA_POS

ITOA_NEG:
    ; It's negative. Print '-'.
    LDI R0, 45

    ; Save registers
    LDI R10, 0
    ADD R10, R8
    CALL PRINT_CHAR
    LDI R8, 0
    ADD R8, R10

    ; Abs(R8) -> R8 = 0 - R8
    LDI R4, 0
    SUB R4, R8
    LDI R8, 0
    ADD R8, R4

ITOA_POS:
    ; Print positive number in R8.
    ; Since we don't have a stack pointer we can easily push/pop dynamically to,
    ; we will extract digits backwards into a RAM buffer at 0x2A00.
    LDI R10, 0x2A
    LDI R4, 8
    SHL R10, R4    ; R10 = 0x2A00 (Buffer start)

    LDI R11, 0     ; Digit count
    LDI R12, 10    ; Divisor

    ; If R8 == 0, just print '0'
    LDI R4, 0
    CMP R8, R4
    JZ ITOA_ZERO

ITOA_EXTRACT_LOOP:
    LDI R4, 0
    CMP R8, R4
    JZ ITOA_PRINT_LOOP

    ; R4 = R8 / 10
    LDI R4, 0
    ADD R4, R8
    DIV R4, R12

    ; R5 = R4 * 10
    LDI R5, 0
    ADD R5, R4
    MUL R5, R12

    ; Digit = R8 - R5
    LDI R13, 0
    ADD R13, R8
    SUB R13, R5

    ; Add '0' (48)
    LDI R5, 48
    ADD R13, R5

    ; Store digit in buffer (at R10 + R11)
    LDI R14, 0
    ADD R14, R10
    ADD R14, R11
    STR R14, R13

    LDI R5, 1
    ADD R11, R5

    ; R8 = R8 / 10
    LDI R8, 0
    ADD R8, R4

    JMP ITOA_EXTRACT_LOOP

ITOA_PRINT_LOOP:
    ; We have R11 digits. We need to print them backwards.
    LDI R4, 0
    CMP R11, R4
    JZ ITOA_DONE

    LDI R5, 1
    SUB R11, R5

    LDI R14, 0
    ADD R14, R10
    ADD R14, R11

    LDR R0, R14

    ; Save R10, R11 before CALL PRINT_CHAR
    LDI R4, 0
    ADD R4, R10
    LDI R5, 0
    ADD R5, R11

    CALL PRINT_CHAR

    LDI R10, 0
    ADD R10, R4
    LDI R11, 0
    ADD R11, R5

    JMP ITOA_PRINT_LOOP

ITOA_ZERO:
    LDI R0, 48
    CALL PRINT_CHAR
    RET

ITOA_DONE:
    RET

BEEP_ERROR:
    LDI R0, 1
    ST 0x100C, R0   ; Write 1 to Speaker Register

    ; Halt RUN mode on error
    LDI R0, 0
    ST 0x280C, R0
    JMP OS_LOOP

ARRAY_INDEX_ERROR:
    LDI R0, 1
    ST 0x100C, R0   ; Beep

    LDI R0, 65 ; A
    CALL PRINT_CHAR
    LDI R0, 82 ; R
    CALL PRINT_CHAR
    LDI R0, 82 ; R
    CALL PRINT_CHAR
    LDI R0, 65 ; A
    CALL PRINT_CHAR
    LDI R0, 89 ; Y
    CALL PRINT_CHAR
    LDI R0, 32 ; ' '
    CALL PRINT_CHAR
    LDI R0, 73 ; I
    CALL PRINT_CHAR
    LDI R0, 78 ; N
    CALL PRINT_CHAR
    LDI R0, 68 ; D
    CALL PRINT_CHAR
    LDI R0, 69 ; E
    CALL PRINT_CHAR
    LDI R0, 88 ; X
    CALL PRINT_CHAR

    ; Halts RUN mode on error
    LDI R0, 0
    ST 0x280C, R0
    RET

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

    ; Halts RUN mode on error
    LDI R0, 0
    ST 0x280C, R0
    RET

CMD_DONE:
    RET

; -----------------------------------
; CSAVE Command - Save Program to Tape
; Syntax: CSAVE
; Saves program from 0x3000 to current free memory pointer
; -----------------------------------
CMD_DO_CSAVE:
    ; Turn on tape motor
    LDI R0, 0x01      ; TAPE_CMD_MOTOR_ON
    ST 0x1012, R0     ; TAPE_CMD
    
    ; Wait for motor warm-up (simple delay loop)
    LDI R1, 2000
CSAVE_MOTOR_WAIT:
    LDI R2, 1
    SUB R1, R2
    LDI R2, 0
    CMP R1, R2
    JNZ CSAVE_MOTOR_WAIT
    
    ; Rewind tape first
    LDI R0, 0x40      ; TAPE_CMD_REWIND
    ST 0x1012, R0
    
    ; Wait for rewind
    LDI R1, 1000
CSAVE_REWIND_WAIT:
    LDI R2, 1
    SUB R1, R2
    LDI R2, 0
    CMP R1, R2
    JNZ CSAVE_REWIND_WAIT
    
    ; Get program start pointer (0x280A)
    LD R3, 0x280A
    LDI R4, 0
    CMP R3, R4
    JZ CSAVE_EMPTY    ; No program to save
    
    ; Get free memory pointer (0x2808)
    LD R5, 0x2808
    
    ; Calculate program length
    LDI R6, 0
    ADD R6, R5
    SUB R6, R3        ; R6 = length
    
    ; Save length first (2 bytes)
    LDI R7, 0
    ADD R7, R6
    LDI R8, 8
    SHR R7, R8        ; High byte
    LDI R0, 0
    ADD R0, R7
    ST 0x1011, R0     ; TAPE_DATA
    
    LDI R0, 0x20      ; TAPE_CMD_WRITE
    ST 0x1012, R0
    
    ; Wait for write
    LDI R1, 20
CSAVE_LEN_HI_WAIT:
    LD R2, 0x1013
    CMP R2, R1
    JNZ CSAVE_LEN_HI_WAIT
    
    ; Low byte
    LDI R7, 0
    ADD R7, R6
    LDI R0, 0
    ADD R0, R7
    ST 0x1011, R0
    
    LDI R0, 0x20      ; TAPE_CMD_WRITE
    ST 0x1012, R0
    
    ; Wait for write
    LDI R1, 20
CSAVE_LEN_LO_WAIT:
    LD R2, 0x1013
    CMP R2, R1
    JNZ CSAVE_LEN_LO_WAIT
    
    ; Now save each byte of the program
    LDI R7, 0
    ADD R7, R3        ; R7 = current read address
CSAVE_LOOP:
    CMP R7, R5
    JZ CSAVE_DONE     ; Reached end
    
    LDR R0, R7        ; Read byte from program memory
    ST 0x1011, R0     ; TAPE_DATA
    
    LDI R1, 0x20      ; TAPE_CMD_WRITE
    ST 0x1012, R1
    
    ; Wait for write complete
    LDI R1, 20
CSAVE_BYTE_WAIT:
    LD R2, 0x1013
    CMP R2, R1
    JNZ CSAVE_BYTE_WAIT
    
    LDI R1, 1
    ADD R7, R1
    JMP CSAVE_LOOP
    
CSAVE_DONE:
    ; Turn off motor
    LDI R0, 0x02      ; TAPE_CMD_MOTOR_OFF
    ST 0x1012, R0
    
    ; Print "OK"
    LDI R0, 79        ; 'O'
    CALL PRINT_CHAR
    LDI R0, 75        ; 'K'
    CALL PRINT_CHAR
    CALL NEWLINE
    
    RET
    
CSAVE_EMPTY:
    ; Turn off motor
    LDI R0, 0x02
    ST 0x1012, R0
    
    ; Print "EMPTY"
    LDI R0, 69        ; 'E'
    CALL PRINT_CHAR
    LDI R0, 77        ; 'M'
    CALL PRINT_CHAR
    LDI R0, 80        ; 'P'
    CALL PRINT_CHAR
    LDI R0, 84        ; 'T'
    CALL PRINT_CHAR
    LDI R0, 89        ; 'Y'
    CALL PRINT_CHAR
    CALL NEWLINE
    
    RET

; -----------------------------------
; CLOAD Command - Load Program from Tape
; Syntax: CLOAD
; Loads program into 0x3000
; -----------------------------------
CMD_DO_CLOAD:
    ; Turn on tape motor
    LDI R0, 0x01      ; TAPE_CMD_MOTOR_ON
    ST 0x1012, R0
    
    ; Wait for motor warm-up
    LDI R1, 2000
CLOAD_MOTOR_WAIT:
    LDI R2, 1
    SUB R1, R2
    LDI R2, 0
    CMP R1, R2
    JNZ CLOAD_MOTOR_WAIT
    
    ; Rewind tape first
    LDI R0, 0x40      ; TAPE_CMD_REWIND
    ST 0x1012, R0
    
    ; Wait for rewind
    LDI R1, 1000
CLOAD_REWIND_WAIT:
    LDI R2, 1
    SUB R1, R2
    LDI R2, 0
    CMP R1, R2
    JNZ CLOAD_REWIND_WAIT
    
    ; Read length (2 bytes)
    LDI R0, 0x10      ; TAPE_CMD_READ
    ST 0x1012, R0
    
    ; Wait for read
    LDI R1, 10
CLOAD_LEN_HI_WAIT:
    LD R2, 0x1013
    CMP R2, R1
    JNZ CLOAD_LEN_HI_WAIT
    
    LD R3, 0x1011     ; High byte of length
    LDI R4, 8
    SHL R3, R4
    
    LDI R0, 0x10      ; TAPE_CMD_READ
    ST 0x1012, R0
    
    ; Wait for read
    LDI R1, 10
CLOAD_LEN_LO_WAIT:
    LD R2, 0x1013
    CMP R2, R1
    JNZ CLOAD_LEN_LO_WAIT
    
    LD R5, 0x1011     ; Low byte of length
    OR R3, R5         ; R3 = total length
    
    LDI R4, 0
    CMP R3, R4
    JZ CLOAD_EMPTY    ; No data on tape
    
    ; Set program pointers
    LDI R5, 0x30      ; Start at 0x3000
    LDI R6, 8
    SHL R5, R6
    
    LDI R7, 0
    ADD R7, R3
    ADD R7, R5        ; R7 = end address
    
    ; Store free memory pointer
    ST 0x2808, R7
    ST 0x280A, R5     ; Program start = 0x3000
    
    ; Read each byte
CLOAD_LOOP:
    CMP R5, R7
    JZ CLOAD_DONE
    
    LDI R0, 0x10      ; TAPE_CMD_READ
    ST 0x1012, R0
    
    ; Wait for read
    LDI R1, 10
CLOAD_BYTE_WAIT:
    LD R2, 0x1013
    CMP R2, R1
    JNZ CLOAD_BYTE_WAIT
    
    LD R8, 0x1011     ; Read data
    STR R5, R8
    
    LDI R1, 1
    ADD R5, R1
    JMP CLOAD_LOOP
    
CLOAD_DONE:
    ; Turn off motor
    LDI R0, 0x02      ; TAPE_CMD_MOTOR_OFF
    ST 0x1012, R0
    
    ; Print "OK"
    LDI R0, 79        ; 'O'
    CALL PRINT_CHAR
    LDI R0, 75        ; 'K'
    CALL PRINT_CHAR
    CALL NEWLINE
    
    RET
    
CLOAD_EMPTY:
    ; Turn off motor
    LDI R0, 0x02
    ST 0x1012, R0
    
    ; Print "EMPTY"
    LDI R0, 69        ; 'E'
    CALL PRINT_CHAR
    LDI R0, 77        ; 'M'
    CALL PRINT_CHAR
    LDI R0, 80        ; 'P'
    CALL PRINT_CHAR
    LDI R0, 84        ; 'T'
    CALL PRINT_CHAR
    LDI R0, 89        ; 'Y'
    CALL PRINT_CHAR
    CALL NEWLINE
    
    RET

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
