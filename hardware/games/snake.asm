; =============================================================================
; IBN-5100-A Native Assembly Game Cartridge: SNAKE (Bank 1 ROM, .ORG 0x8000)
; 60 FPS hardware-timed arcade Snake for the 64x16 green CRT + square-wave SFX
;
; Controls:
;   W / A / S / D  - Move Up / Left / Down / Right
;   R              - Restart after Game Over
;   Q              - Return to Executive BIOS Boot Menu (or press F8)
;
; Fixed RAM Layout:
;   0x3000  Head index in ring buffer (0..1023)
;   0x3002  Tail index in ring buffer (0..1023)
;   0x3004  Current direction (0=Right, 1=Down, 2=Left, 3=Up)
;   0x3006  Score (0..9999)
;   0x3008  LFSR Random Seed
;   0x300A  Pending next direction (prevents double-turn self-collision)
;   0x3100 - 0x38FF  Snake body ring buffer (1024 x 2-byte VRAM addresses)
; =============================================================================

.ORG 0x8000

SNAKE_START:
    CALL 0x0040             ; BIOS CLEAR_SCREEN

    ; Seed LFSR from live 60 Hz timer tick XOR 0xACE1
    LD R0, 0x2820
    LDI16 R1, 0xACE1
    XOR R0, R1
    LDI R1, 0
    CMP R0, R1
    JNZ SEED_OK
    LDI16 R0, 0xACE1
SEED_OK:
    ST 0x3008, R0

    ; Print HUD on Row 0 (0x2000)
    LDI16 R1, MSG_HUD
    CALL 0x004C             ; BIOS PRINT_STR

    ; Hide blinking text cursor during gameplay (set 0x2800 outside VRAM)
    LDI R0, 0
    ST 0x2800, R0

    ; Draw '#' border on Row 1 (0x2040..0x207F) and Row 15 (0x23C0..0x23FF)
    LDI R0, '#'
    LDI R3, 1
    LDI16 R1, 0x2040
    LDI16 R2, 0x2080
WALL_TOP_LOOP:
    CMP R1, R2
    JZ WALL_BOT_INIT
    STR R1, R0
    ADD R1, R3
    JMP WALL_TOP_LOOP

WALL_BOT_INIT:
    LDI16 R1, 0x23C0
    LDI16 R2, 0x2400
WALL_BOT_LOOP:
    CMP R1, R2
    JZ WALL_SIDES_INIT
    STR R1, R0
    ADD R1, R3
    JMP WALL_BOT_LOOP

WALL_SIDES_INIT:
    ; Left col (0x2080, +64) and Right col (0x20BF, +64) for rows 2..14
    LDI16 R1, 0x2080
    LDI16 R2, 0x23C0
    LDI R3, 63
    LDI R4, 64
WALL_SIDES_LOOP:
    CMP R1, R2
    JZ INIT_SNAKE
    STR R1, R0              ; Left wall
    MOV R5, R1
    ADD R5, R3
    STR R5, R0              ; Right wall
    ADD R1, R4
    JMP WALL_SIDES_LOOP

INIT_SNAKE:
    ; Start snake length 3 at Row 8 (0x2200), cols 30, 31, 32 facing Right
    LDI16 R1, 0x3100
    LDI16 R2, 0x221E        ; Tail (col 30)
    STW R1, R2
    LDI R0, 'O'
    STR R2, R0

    LDI R3, 2
    ADD R1, R3
    LDI16 R2, 0x221F        ; Body (col 31)
    STW R1, R2
    STR R2, R0

    ADD R1, R3
    LDI16 R2, 0x2220        ; Head (col 32)
    STW R1, R2
    LDI R0, '@'
    STR R2, R0

    LDI R0, 2
    ST 0x3000, R0           ; Head index = 2
    LDI R0, 0
    ST 0x3002, R0           ; Tail index = 0
    ST 0x3004, R0           ; Direction = 0 (Right)
    ST 0x3006, R0           ; Score = 0
    ST 0x300A, R0           ; Pending dir = 0

    CALL UPDATE_SCORE_HUD
    CALL SPAWN_FOOD

; -----------------------------------------------------------------------------
; Main Game Loop (~10 moves/sec using 60 Hz timer = 6 ticks per step)
; -----------------------------------------------------------------------------
GAME_LOOP:
    LD R0, 0x3004
    ST 0x300A, R0           ; Default pending_dir = current dir

    LD R10, 0x2820          ; Start timer tick
    LDI R1, 6
    ADD R10, R1             ; Target tick = start + 6

FRAME_WAIT_LOOP:
    ; Continuously poll keyboard during wait so inputs are never dropped
    CALL 0x0050             ; BIOS POLL_KEY -> R0
    LDI R1, 0
    CMP R0, R1
    JZ CHECK_TIMER

    ; Check Q / q -> return to BIOS menu
    LDI R1, 'q'
    CMP R0, R1
    JZ RETURN_TO_BIOS
    LDI R1, 'Q'
    CMP R0, R1
    JZ RETURN_TO_BIOS

    LD R2, 0x3004           ; Current direction (for opposite-turn guard)

    ; Up: 'w' / 'W' (dir = 3, block if current == 1)
    LDI R1, 'w'
    CMP R0, R1
    JZ TRY_UP
    LDI R1, 'W'
    CMP R0, R1
    JZ TRY_UP

    ; Down: 's' / 'S' (dir = 1, block if current == 3)
    LDI R1, 's'
    CMP R0, R1
    JZ TRY_DOWN
    LDI R1, 'S'
    CMP R0, R1
    JZ TRY_DOWN

    ; Left: 'a' / 'A' (dir = 2, block if current == 0)
    LDI R1, 'a'
    CMP R0, R1
    JZ TRY_LEFT
    LDI R1, 'A'
    CMP R0, R1
    JZ TRY_LEFT

    ; Right: 'd' / 'D' (dir = 0, block if current == 2)
    LDI R1, 'd'
    CMP R0, R1
    JZ TRY_RIGHT
    LDI R1, 'D'
    CMP R0, R1
    JZ TRY_RIGHT
    JMP CHECK_TIMER

TRY_UP:
    LDI R1, 1
    CMP R2, R1
    JZ CHECK_TIMER
    LDI R1, 3
    ST 0x300A, R1
    JMP CHECK_TIMER

TRY_DOWN:
    LDI R1, 3
    CMP R2, R1
    JZ CHECK_TIMER
    LDI R1, 1
    ST 0x300A, R1
    JMP CHECK_TIMER

TRY_LEFT:
    LDI R1, 0
    CMP R2, R1
    JZ CHECK_TIMER
    LDI R1, 2
    ST 0x300A, R1
    JMP CHECK_TIMER

TRY_RIGHT:
    LDI R1, 2
    CMP R2, R1
    JZ CHECK_TIMER
    LDI R1, 0
    ST 0x300A, R1

CHECK_TIMER:
    LD R11, 0x2820
    SUB R11, R10
    LDI R1, 0
    CMP R11, R1
    JL FRAME_WAIT_LOOP

    ; Commit pending direction
    LD R2, 0x300A
    ST 0x3004, R2

    ; Read current head VRAM address from ring[head_idx]
    LD R3, 0x3000           ; head_idx
    MOV R4, R3
    LDI R1, 1
    SHL R4, R1              ; head_idx * 2
    LDI16 R5, 0x3100
    ADD R5, R4
    LDW R6, R5              ; R6 = old_head_vram

    ; Compute new_head_vram in R7 based on direction R2
    MOV R7, R6
    LDI R1, 0
    CMP R2, R1
    JZ DIR_RIGHT
    LDI R1, 1
    CMP R2, R1
    JZ DIR_DOWN
    LDI R1, 2
    CMP R2, R1
    JZ DIR_LEFT
    ; Up (3)
    LDI R1, 64
    SUB R7, R1
    JMP CHECK_COLLISION
DIR_RIGHT:
    LDI R1, 1
    ADD R7, R1
    JMP CHECK_COLLISION
DIR_DOWN:
    LDI R1, 64
    ADD R7, R1
    JMP CHECK_COLLISION
DIR_LEFT:
    LDI R1, 1
    SUB R7, R1

CHECK_COLLISION:
    LDR R0, R7              ; Peek VRAM at new head position
    LDI R1, '*'
    CMP R0, R1
    JZ ATE_FOOD
    LDI R1, ' '
    CMP R0, R1
    JZ NORMAL_MOVE
    JMP GAME_OVER           ; Hit '#' wall or 'O' body!

ATE_FOOD:
    ; Score++ and play 880 Hz pickup chirp
    LD R0, 0x3006
    LDI R1, 1
    ADD R0, R1
    ST 0x3006, R0
    LDI16 R0, 880
    ST 0x100C, R0           ; IO_BUZZER_CTRL
    CALL UPDATE_SCORE_HUD

    ; Advance head without erasing tail (snake grows!)
    LDI R0, 'O'
    STR R6, R0
    LDI R0, '@'
    STR R7, R0
    CALL PUSH_HEAD_R7
    CALL SPAWN_FOOD
    JMP GAME_LOOP

NORMAL_MOVE:
    ; Erase tail from VRAM and advance tail_idx
    LD R8, 0x3002           ; tail_idx
    MOV R4, R8
    LDI R1, 1
    SHL R4, R1
    LDI16 R5, 0x3100
    ADD R5, R4
    LDW R9, R5              ; R9 = tail_vram
    LDI R0, ' '
    STR R9, R0

    LDI R1, 1
    ADD R8, R1
    LDI16 R1, 0x03FF
    AND R8, R1
    ST 0x3002, R8

    ; Draw old head as body 'O' and new head as '@'
    LDI R0, 'O'
    STR R6, R0
    LDI R0, '@'
    STR R7, R0
    CALL PUSH_HEAD_R7
    JMP GAME_LOOP

; -----------------------------------------------------------------------------
; Helper: PUSH_HEAD_R7 — advances head_idx and writes R7 to ring buffer
; -----------------------------------------------------------------------------
PUSH_HEAD_R7:
    PUSH R1
    PUSH R3
    PUSH R4
    PUSH R5
    LD R3, 0x3000
    LDI R1, 1
    ADD R3, R1
    LDI16 R1, 0x03FF
    AND R3, R1
    ST 0x3000, R3

    MOV R4, R3
    LDI R1, 1
    SHL R4, R1
    LDI16 R5, 0x3100
    ADD R5, R4
    STW R5, R7
    POP R5
    POP R4
    POP R3
    POP R1
    RET

; -----------------------------------------------------------------------------
; Helper: UPDATE_SCORE_HUD — writes 4-digit decimal score to 0x2019..0x201C
; -----------------------------------------------------------------------------
UPDATE_SCORE_HUD:
    PUSH R0
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4
    PUSH R5

    LD R0, 0x3006
    LDI R2, 10
    LDI16 R3, 0x201C        ; Ones digit position
    LDI R4, 4               ; 4 digits
USH_LOOP:
    MOV R1, R0
    MOD R1, R2
    LDI R5, '0'
    ADD R1, R5
    STR R3, R1
    DIV R0, R2
    LDI R5, 1
    SUB R3, R5
    SUB R4, R5
    LDI R5, 0
    CMP R4, R5
    JNZ USH_LOOP

    POP R5
    POP R4
    POP R3
    POP R2
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; Helper: SPAWN_FOOD — picks an empty interior cell and draws '*'
; -----------------------------------------------------------------------------
SPAWN_FOOD:
    PUSH R0
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4

SF_RETRY:
    CALL SNAKE_RNG          ; R8 = 16-bit random
    MOV R1, R8
    LDI R2, 62
    MOD R1, R2
    LDI R2, 1
    ADD R1, R2              ; X = 1..62

    MOV R2, R8
    LDI R3, 4
    SHR R2, R3
    LDI R3, 13
    MOD R2, R3
    LDI R3, 2
    ADD R2, R3              ; Y = 2..14

    LDI R3, 6
    SHL R2, R3              ; Y * 64
    ADD R2, R1
    LDI16 R3, 0x2000
    ADD R2, R3              ; VRAM addr

    LDR R0, R2
    LDI R3, ' '
    CMP R0, R3
    JNZ SF_RETRY

    LDI R0, '*'
    STR R2, R0

    POP R4
    POP R3
    POP R2
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; 16-bit Maximal-Period Fibonacci LFSR RNG (seed at 0x3008 -> R8)
; -----------------------------------------------------------------------------
SNAKE_RNG:
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4

    LD R1, 0x3008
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
    ST 0x3008, R1
    MOV R8, R1

    POP R4
    POP R3
    POP R2
    POP R1
    RET

; -----------------------------------------------------------------------------
; Game Over Screen
; -----------------------------------------------------------------------------
GAME_OVER:
    LDI16 R0, 180
    ST 0x100C, R0           ; Low crash buzz

    LDI16 R0, 0x2210        ; Row 8, Col 16
    ST 0x2800, R0
    LDI16 R1, MSG_GAMEOVER
    CALL 0x004C
    LDI R0, 0
    ST 0x2800, R0           ; Keep cursor hidden

GO_WAIT:
    CALL 0x0050
    LDI R1, 'r'
    CMP R0, R1
    JZ SNAKE_START
    LDI R1, 'R'
    CMP R0, R1
    JZ SNAKE_START
    LDI R1, 'q'
    CMP R0, R1
    JZ RETURN_TO_BIOS
    LDI R1, 'Q'
    CMP R0, R1
    JZ RETURN_TO_BIOS
    JMP GO_WAIT

RETURN_TO_BIOS:
    JMP 0x0000

; =============================================================================
; Read-Only Strings
; =============================================================================
MSG_HUD:      .ASCIZ "IBN-5100-A SNAKE   SCORE:0000   [WASD] MOVE  [Q] BIOS"
MSG_GAMEOVER: .ASCIZ " GAME OVER! [R] RETRY  [Q] BIOS "
