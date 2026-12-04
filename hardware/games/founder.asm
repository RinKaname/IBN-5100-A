; =============================================================================
; IBN-5100-A Bank 1 Cartridge: AMADEUS FOUNDER (Startup Tycoon)
; Ported from founder.lua to bare-metal Rev 2.0 16-bit assembly (.ORG 0x8000)
;
; Controls:
;   W / S          - Move menu cursor Up / Down
;   Z / Enter      - Confirm / Execute action / Accept VC offer
;   X              - Reject VC Term Sheet offer
;   E              - End Month early
;   Q              - Return to Executive BIOS Boot Menu (or press F8)
;
; Fixed-Point Units:
;   Cash, MRR, Burn : $1K units (50 = $50K, 1000 = $1.0M)
;   Valuation       : $100K units (1 = $100K, 10 = $1.0M, 10000 = $1.0B Unicorn)
;   Users           : Exact count (0..30000)
;   Equity          : Tenths of % (1000 = 100.0%)
;   Quality/Hype/Cmp: Hundredths (90 = 0.90x)
;   PMF             : Percent (50 = 50%)
; =============================================================================

.ORG 0x8000

FOUNDER_ENTRY:
    ; Seed RNG from live 60 Hz timer tick XOR 0x5100
    LD R0, 0x2820
    LDI16 R1, 0x5100
    XOR R0, R1
    LDI R1, 0
    CMP R0, R1
    JNZ RNG_SEEDED
    LDI16 R0, 0x5100
RNG_SEEDED:
    ST 0x3034, R0

    LDI R0, 0
    ST 0x3000, R0           ; state = START (0)
    ST 0x3032, R0           ; msg_ptr = NULL
    CALL REDRAW_SCREEN

; -----------------------------------------------------------------------------
; Main Event Loop (event-driven: redraws immediately on keypress)
; -----------------------------------------------------------------------------
MAIN_LOOP:
    CALL 0x0050             ; BIOS POLL_KEY -> R0
    LDI R1, 0
    CMP R0, R1
    JZ MAIN_LOOP

    ; Normalize lowercase a-z -> uppercase A-Z
    LDI R1, 'a'
    CMP R0, R1
    JL KEY_READY
    LDI R1, 'z'
    CMP R0, R1
    JG KEY_READY
    LDI R1, 32
    SUB R0, R1

KEY_READY:
    ; Global 'Q' -> return to Executive BIOS Boot Menu
    LDI R1, 'Q'
    CMP R0, R1
    JZ RETURN_BIOS

    LD R2, 0x3000           ; Current game_state
    LDI R1, 0
    CMP R2, R1
    JZ HANDLE_TITLE_KEY
    LDI R1, 5
    CMP R2, R1
    JZ HANDLE_TITLE_KEY     ; GAMEOVER
    LDI R1, 6
    CMP R2, R1
    JZ HANDLE_TITLE_KEY     ; WIN
    LDI R1, 1
    CMP R2, R1
    JZ HANDLE_SETUP_SEC_KEY
    LDI R1, 2
    CMP R2, R1
    JZ HANDLE_SETUP_NICHE_KEY
    LDI R1, 3
    CMP R2, R1
    JZ HANDLE_PLAY_KEY
    LDI R1, 4
    CMP R2, R1
    JZ HANDLE_PITCH_KEY
    JMP MAIN_LOOP

RETURN_BIOS:
    JMP 0x0000

; -----------------------------------------------------------------------------
; Input: START / GAMEOVER / WIN
; -----------------------------------------------------------------------------
HANDLE_TITLE_KEY:
    LDI R1, 'Z'
    CMP R0, R1
    JZ DO_START_NEW
    LDI R1, 10
    CMP R0, R1
    JZ DO_START_NEW
    LDI R1, 13
    CMP R0, R1
    JZ DO_START_NEW
    JMP MAIN_LOOP

DO_START_NEW:
    CALL INIT_NEW_GAME
    LDI16 R0, 660
    ST 0x100C, R0           ; Start chirp
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; -----------------------------------------------------------------------------
; Input: SETUP_SEC (5 sectors: 0..4)
; -----------------------------------------------------------------------------
HANDLE_SETUP_SEC_KEY:
    LDI R1, 'W'
    CMP R0, R1
    JZ SEC_UP
    LDI R1, 'S'
    CMP R0, R1
    JZ SEC_DOWN
    LDI R1, 'Z'
    CMP R0, R1
    JZ SEC_CONFIRM
    LDI R1, 10
    CMP R0, R1
    JZ SEC_CONFIRM
    LDI R1, 13
    CMP R0, R1
    JZ SEC_CONFIRM
    JMP MAIN_LOOP

SEC_UP:
    LD R3, 0x3002
    LDI R1, 0
    CMP R3, R1
    JZ SEC_WRAP_BOT
    LDI R1, 1
    SUB R3, R1
    JMP SEC_SAVE_IDX
SEC_WRAP_BOT:
    LDI R3, 4
SEC_SAVE_IDX:
    ST 0x3002, R3
    LDI16 R0, 520
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

SEC_DOWN:
    LD R3, 0x3002
    LDI R1, 1
    ADD R3, R1
    LDI R1, 5
    CMP R3, R1
    JL SEC_SAVE_IDX
    LDI R3, 0
    JMP SEC_SAVE_IDX

SEC_CONFIRM:
    LD R3, 0x3002
    ST 0x3004, R3           ; sector_idx = menu_idx

    ; Load sector multipliers from tables (word indexed: R3 * 2)
    MOV R4, R3
    LDI R1, 1
    SHL R4, R1
    LDI16 R5, TBL_SEC_UMULT
    ADD R5, R4
    LDW R6, R5
    ST 0x3028, R6

    LDI16 R5, TBL_SEC_RMULT
    ADD R5, R4
    LDW R6, R5
    ST 0x302A, R6

    LDI16 R5, TBL_SEC_BMULT
    ADD R5, R4
    LDW R6, R5
    ST 0x302C, R6

    ; Scale starting burn: (2 * b_mult + 5) / 10
    LDI R7, 2
    MUL R7, R6
    LDI R1, 5
    ADD R7, R1
    LDI R1, 10
    DIV R7, R1
    ST 0x300E, R7

    LDI R0, 0
    ST 0x3002, R0           ; menu_idx = 0
    LDI R0, 2
    ST 0x3000, R0           ; state = SETUP_NICHE
    LDI16 R0, 780
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; -----------------------------------------------------------------------------
; Input: SETUP_NICHE (6 niches: 0..5)
; -----------------------------------------------------------------------------
HANDLE_SETUP_NICHE_KEY:
    LDI R1, 'W'
    CMP R0, R1
    JZ NICHE_UP
    LDI R1, 'S'
    CMP R0, R1
    JZ NICHE_DOWN
    LDI R1, 'Z'
    CMP R0, R1
    JZ NICHE_CONFIRM
    LDI R1, 10
    CMP R0, R1
    JZ NICHE_CONFIRM
    LDI R1, 13
    CMP R0, R1
    JZ NICHE_CONFIRM
    JMP MAIN_LOOP

NICHE_UP:
    LD R3, 0x3002
    LDI R1, 0
    CMP R3, R1
    JZ NICHE_WRAP_BOT
    LDI R1, 1
    SUB R3, R1
    JMP NICHE_SAVE_IDX
NICHE_WRAP_BOT:
    LDI R3, 5
NICHE_SAVE_IDX:
    ST 0x3002, R3
    LDI16 R0, 520
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

NICHE_DOWN:
    LD R3, 0x3002
    LDI R1, 1
    ADD R3, R1
    LDI R1, 6
    CMP R3, R1
    JL NICHE_SAVE_IDX
    LDI R3, 0
    JMP NICHE_SAVE_IDX

NICHE_CONFIRM:
    LD R3, 0x3002
    ST 0x3006, R3           ; niche_idx = menu_idx
    LDI R0, 0
    ST 0x3002, R0           ; menu_idx = 0
    LDI R0, 3
    ST 0x3000, R0           ; state = PLAY
    LDI16 R0, MSG_WELCOME
    ST 0x3032, R0
    LDI16 R0, 880
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; -----------------------------------------------------------------------------
; Input: PLAY (7 actions: 0..6, plus E = End Month)
; -----------------------------------------------------------------------------
HANDLE_PLAY_KEY:
    LDI R1, 'W'
    CMP R0, R1
    JZ PLAY_UP
    LDI R1, 'S'
    CMP R0, R1
    JZ PLAY_DOWN
    LDI R1, 'E'
    CMP R0, R1
    JZ PLAY_END_MONTH
    LDI R1, 'Z'
    CMP R0, R1
    JZ PLAY_EXECUTE
    LDI R1, 10
    CMP R0, R1
    JZ PLAY_EXECUTE
    LDI R1, 13
    CMP R0, R1
    JZ PLAY_EXECUTE
    JMP MAIN_LOOP

PLAY_UP:
    LD R3, 0x3002
    LDI R1, 0
    CMP R3, R1
    JZ PLAY_WRAP_BOT
    LDI R1, 1
    SUB R3, R1
    JMP PLAY_SAVE_IDX
PLAY_WRAP_BOT:
    LDI R3, 6
PLAY_SAVE_IDX:
    ST 0x3002, R3
    LDI16 R0, 520
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

PLAY_DOWN:
    LD R3, 0x3002
    LDI R1, 1
    ADD R3, R1
    LDI R1, 7
    CMP R3, R1
    JL PLAY_SAVE_IDX
    LDI R3, 0
    JMP PLAY_SAVE_IDX

PLAY_END_MONTH:
    LDI R0, 0
    ST 0x3018, R0
    CALL ADVANCE_MONTH
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

PLAY_EXECUTE:
    LD R3, 0x3002           ; action idx 0..6
    ; Lookup AP cost from TBL_ACT_AP[R3 * 2]
    MOV R4, R3
    LDI R1, 1
    SHL R4, R1
    LDI16 R5, TBL_ACT_AP
    ADD R5, R4
    LDW R6, R5              ; R6 = AP cost

    LD R7, 0x3018           ; Current AP
    CMP R7, R6
    JL ACT_NO_AP

    ; Spend AP
    SUB R7, R6
    ST 0x3018, R7

    LDI R1, 0
    CMP R3, R1
    JZ ACT_BUILD
    LDI R1, 1
    CMP R3, R1
    JZ ACT_MARKETING
    LDI R1, 2
    CMP R3, R1
    JZ ACT_SALES
    LDI R1, 3
    CMP R3, R1
    JZ ACT_HIRE
    LDI R1, 4
    CMP R3, R1
    JZ ACT_CUSTDEV
    LDI R1, 5
    CMP R3, R1
    JZ ACT_PITCH
    JMP ACT_PIVOT

ACT_NO_AP:
    LDI16 R0, MSG_NO_AP
    ST 0x3032, R0
    LDI16 R0, 220
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; --- Action 0: BUILD MVP (+25 qual, +6 pmf, +8 hype, -2 debt, 10 first users) ---
ACT_BUILD:
    LD R0, 0x3012           ; quality
    LDI R1, 25
    ADD R0, R1
    LDI16 R1, 300
    CMP R0, R1
    JLE AB_QUAL_OK
    MOV R0, R1
AB_QUAL_OK:
    ST 0x3012, R0

    LD R0, 0x3022           ; pmf (cap 100)
    LDI R1, 6
    ADD R0, R1
    LDI R1, 100
    CMP R0, R1
    JLE AB_PMF_OK
    MOV R0, R1
AB_PMF_OK:
    ST 0x3022, R0

    LD R0, 0x3014           ; hype (cap 300)
    LDI R1, 8
    ADD R0, R1
    LDI16 R1, 300
    CMP R0, R1
    JLE AB_HYPE_OK
    MOV R0, R1
AB_HYPE_OK:
    ST 0x3014, R0

    ; First users = 10 if currently 0
    LD R0, 0x300C
    LDI R1, 0
    CMP R0, R1
    JNZ AB_DEBT
    LDI R0, 10
    ST 0x300C, R0

AB_DEBT:
    LD R0, 0x3026           ; feature_debt -= 2 (floor 0)
    LDI R1, 2
    SUB R0, R1
    LDI R1, 0
    CMP R0, R1
    JGE AB_DEBT_OK
    LDI R0, 0
AB_DEBT_OK:
    ST 0x3026, R0

    LDI16 R0, MSG_SHIPPED
    ST 0x3032, R0
    LDI16 R0, 880
    ST 0x100C, R0
    JMP AFTER_ACTION

; --- Action 1: MARKETING (cost = 4 + users/500 in $K; adds users) ---
ACT_MARKETING:
    LD R4, 0x300C           ; users
    LDI16 R1, 500
    DIV R4, R1
    LDI R1, 4
    ADD R4, R1              ; R4 = ad_cost ($K)

    LD R5, 0x3008           ; cash ($K)
    CMP R5, R4
    JL AM_NO_CASH

    SUB R5, R4
    ST 0x3008, R5

    ; gained = (200 + users/30 + rand(0..199)) * u_mult / 10 * hype / 100
    LD R6, 0x300C
    LDI R1, 30
    DIV R6, R1
    LDI16 R1, 200
    ADD R6, R1
    CALL FOUNDER_RNG
    LDI16 R1, 200
    MOD R8, R1
    ADD R6, R8

    LD R1, 0x3028           ; u_mult (tenths)
    MUL R6, R1
    LDI R1, 10
    DIV R6, R1

    LD R1, 0x3014           ; hype (hundredths)
    ; Keep intermediate within u16: (R6 / 10) * (hype / 10)
    LDI R2, 10
    DIV R6, R2
    DIV R1, R2
    MUL R6, R1
    LDI R1, 20
    CMP R6, R1
    JGE AM_GAIN_OK
    LDI R6, 20
AM_GAIN_OK:
    LD R0, 0x300C
    ADD R0, R6
    JO AM_CAP_MAX
    LDI16 R1, 30000
    CMP R0, R1
    JLE AM_CAP_OK
AM_CAP_MAX:
    LDI16 R0, 30000
AM_CAP_OK:
    ST 0x300C, R0

    LDI16 R0, MSG_ADS_OK
    ST 0x3032, R0
    LDI16 R0, 880
    ST 0x100C, R0
    JMP AFTER_ACTION

AM_NO_CASH:
    ; Refund AP (cost = 1)
    LD R0, 0x3018
    LDI R1, 1
    ADD R0, R1
    ST 0x3018, R0
    LDI16 R0, MSG_NO_CASH
    ST 0x3032, R0
    LDI16 R0, 220
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; --- Action 2: SALES PUSH (requires users > 100; converts users -> MRR $K) ---
ACT_SALES:
    LD R4, 0x300C
    LDI R1, 100
    CMP R4, R1
    JLE AS_NO_USERS

    ; new_mrr ($K) = max(1, ((users / 50) * (4 + pmf/20) / 10) * r_mult / 10)
    LDI R1, 50
    DIV R4, R1              ; users / 50 (0..600)
    LD R5, 0x3022           ; pmf
    LDI R1, 20
    DIV R5, R1
    LDI R1, 4
    ADD R5, R1              ; 4..9
    MUL R4, R5              ; 0..5400
    LDI R1, 10
    DIV R4, R1              ; 0..540 (prevents u16 overflow with r_mult <= 18)
    LD R5, 0x302A           ; r_mult (tenths)
    MUL R4, R5              ; 0..9720
    LDI R1, 10
    DIV R4, R1
    ; Add small random bonus 1..4
    CALL FOUNDER_RNG
    LDI R1, 4
    MOD R8, R1
    LDI R1, 1
    ADD R8, R1
    ADD R4, R8

    LD R0, 0x300A           ; mrr ($K)
    ADD R0, R4
    JO AS_MRR_MAX
    LDI16 R1, 30000
    CMP R0, R1
    JLE AS_MRR_OK
AS_MRR_MAX:
    LDI16 R0, 30000
AS_MRR_OK:
    ST 0x300A, R0

    LDI16 R0, MSG_SALES_OK
    ST 0x3032, R0
    LDI16 R0, 920
    ST 0x100C, R0
    JMP AFTER_ACTION

AS_NO_USERS:
    LD R0, 0x3018
    LDI R1, 1
    ADD R0, R1
    ST 0x3018, R0
    LDI16 R0, MSG_NO_USERS
    ST 0x3032, R0
    LDI16 R0, 220
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; --- Action 3: HIRE DEV (+$5K burn, +1 dev) ---
ACT_HIRE:
    LD R0, 0x300E
    LDI R1, 5
    ADD R0, R1
    ST 0x300E, R0

    LD R0, 0x301E
    LDI R1, 1
    ADD R0, R1
    ST 0x301E, R0

    LDI16 R0, MSG_HIRED
    ST 0x3032, R0
    LDI16 R0, 820
    ST 0x100C, R0
    JMP AFTER_ACTION

; --- Action 4: CUSTOMER DEV (+7..14% PMF, +3 hype) ---
ACT_CUSTDEV:
    CALL FOUNDER_RNG
    LDI R1, 8
    MOD R8, R1
    LDI R1, 7
    ADD R8, R1              ; 7..14

    LD R0, 0x3022
    ADD R0, R8
    LDI R1, 100
    CMP R0, R1
    JLE AC_PMF_OK
    MOV R0, R1
AC_PMF_OK:
    ST 0x3022, R0

    LD R0, 0x3014
    LDI R1, 3
    ADD R0, R1
    ST 0x3014, R0

    LDI16 R0, MSG_CUSTDEV
    ST 0x3032, R0
    LDI16 R0, 880
    ST 0x100C, R0
    JMP AFTER_ACTION

; --- Action 5: PITCH VC (enter PITCH state with term sheet offer) ---
ACT_PITCH:
    CALL CALC_VALUATION
    ; Offer cash ($K) = valuation ($100K) * (15 + rand(0..15))
    ; Note: valuation * 100 is valuation in $K; 15%..30% of that is valuation * (15..30)!
    CALL FOUNDER_RNG
    LDI R1, 16
    MOD R8, R1
    LDI R1, 15
    ADD R8, R1              ; R8 = 15..30 (pct of valuation!)

    LD R4, 0x301C           ; valuation ($100K)
    LDI16 R1, 1000
    CMP R4, R1
    JLE AP_VAL_SAFE
    MOV R4, R1              ; Cap single round at ~$30M ($30,000K)
AP_VAL_SAFE:
    MUL R4, R8              ; R4 = ask_cash in $K (min 15)
    LDI R1, 15
    CMP R4, R1
    JGE AP_CASH_OK
    LDI R4, 15
AP_CASH_OK:
    ST 0x302E, R4           ; pitch_cash ($K)

    ; Post-money equity (tenths of %) = (pct * 1000) / (100 + pct)
    MOV R5, R8
    LDI16 R1, 1000
    MUL R5, R1
    LDI R1, 100
    ADD R8, R1
    DIV R5, R8              ; R5 = ~130..230 (13.0%..23.0%)
    ST 0x3030, R5           ; pitch_eq

    LDI R0, 4
    ST 0x3000, R0           ; state = PITCH
    LDI16 R0, 740
    ST 0x100C, R0
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; --- Action 6: PIVOT (new niche, +1 pivot_count, +3 debt, -30 hype, -10 pmf) ---
ACT_PIVOT:
    LD R0, 0x3024
    LDI R1, 1
    ADD R0, R1
    ST 0x3024, R0

    LD R0, 0x3026
    LDI R1, 3
    ADD R0, R1
    ST 0x3026, R0

    LD R0, 0x3014
    LDI R1, 30
    SUB R0, R1
    LDI R1, 20
    CMP R0, R1
    JGE APV_HYPE_OK
    LDI R0, 20
APV_HYPE_OK:
    ST 0x3014, R0

    LD R0, 0x3022
    LDI R1, 10
    SUB R0, R1
    LDI R1, 20
    CMP R0, R1
    JGE APV_PMF_OK
    LDI R0, 20
APV_PMF_OK:
    ST 0x3022, R0

    CALL FOUNDER_RNG
    LDI R1, 6
    MOD R8, R1
    ST 0x3006, R8           ; New random niche!

    LDI16 R0, MSG_PIVOTED
    ST 0x3032, R0
    LDI16 R0, 300
    ST 0x100C, R0

AFTER_ACTION:
    CALL CALC_VALUATION
    LD R0, 0x3018           ; If AP == 0, advance month
    LDI R1, 0
    CMP R0, R1
    JG AA_DRAW
    CALL ADVANCE_MONTH
AA_DRAW:
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; -----------------------------------------------------------------------------
; Input: PITCH (Z/Enter = Accept VC Deal, X = Reject)
; -----------------------------------------------------------------------------
HANDLE_PITCH_KEY:
    LDI R1, 'Z'
    CMP R0, R1
    JZ PITCH_ACCEPT
    LDI R1, 10
    CMP R0, R1
    JZ PITCH_ACCEPT
    LDI R1, 13
    CMP R0, R1
    JZ PITCH_ACCEPT
    LDI R1, 'X'
    CMP R0, R1
    JZ PITCH_REJECT
    JMP MAIN_LOOP

PITCH_ACCEPT:
    ; cash += pitch_cash (saturating at 30000 = $30M so signed i16 never wraps negative!)
    LD R0, 0x3008
    LD R1, 0x302E
    ADD R0, R1
    JO PA_CASH_MAX
    LDI16 R2, 30000
    CMP R0, R2
    JLE PA_CASH_OK
PA_CASH_MAX:
    LDI16 R0, 30000
PA_CASH_OK:
    ST 0x3008, R0

    ; equity = equity * (1000 - pitch_eq) / 1000 -> use (eq/10)*(1000-pe)/100
    LD R0, 0x3010
    LDI R1, 10
    DIV R0, R1              ; eq / 10 (0..100)
    LDI16 R2, 1000
    LD R3, 0x3030
    SUB R2, R3              ; 1000 - pitch_eq
    LDI R1, 10
    DIV R2, R1              ; (1000 - pitch_eq)/10 (0..100)
    MUL R0, R2
    LDI R1, 10
    DIV R0, R1              ; Back to 0..1000 tenths of %
    ST 0x3010, R0

    LDI16 R0, MSG_RAISED
    ST 0x3032, R0
    LDI16 R0, 960
    ST 0x100C, R0
    JMP PITCH_FINISH

PITCH_REJECT:
    LDI16 R0, MSG_REJECTED
    ST 0x3032, R0
    LDI16 R0, 260
    ST 0x100C, R0

PITCH_FINISH:
    LDI R0, 3
    ST 0x3000, R0           ; Back to PLAY unless ADVANCE_MONTH ends game
    LDI R0, 0
    ST 0x3018, R0
    CALL ADVANCE_MONTH
    CALL REDRAW_SCREEN
    JMP MAIN_LOOP

; -----------------------------------------------------------------------------
; INIT_NEW_GAME — Resets all Founder metrics to founder.lua starting values
; -----------------------------------------------------------------------------
INIT_NEW_GAME:
    LDI R0, 1
    ST 0x3000, R0           ; state = SETUP_SEC
    ST 0x3016, R0           ; month = 1
    ST 0x301C, R0           ; valuation = 1 ($100K)

    LDI R0, 0
    ST 0x3002, R0           ; menu_idx = 0
    ST 0x3004, R0
    ST 0x3006, R0
    ST 0x300A, R0           ; mrr = 0
    ST 0x300C, R0           ; users = 0
    ST 0x301E, R0           ; devs = 0
    ST 0x3024, R0           ; pivot_count = 0
    ST 0x3026, R0           ; feature_debt = 0
    ST 0x3032, R0           ; msg_ptr = NULL

    LDI R0, 50
    ST 0x3008, R0           ; cash = $50K
    LDI R0, 2
    ST 0x300E, R0           ; burn = $2K
    LDI16 R0, 1000
    ST 0x3010, R0           ; equity = 100.0%
    LDI R0, 90
    ST 0x3012, R0           ; quality = 0.90
    ST 0x3014, R0           ; hype = 0.90
    LDI R0, 3
    ST 0x3018, R0           ; ap = 3
    ST 0x301A, R0           ; max_ap = 3
    LDI R0, 80
    ST 0x3020, R0           ; competitor_strength = 0.80
    LDI R0, 50
    ST 0x3022, R0           ; pmf = 50%
    LDI R0, 10
    ST 0x3028, R0
    ST 0x302A, R0
    ST 0x302C, R0
    RET

; -----------------------------------------------------------------------------
; CALC_VALUATION — Computes valuation in $100K units (0x301C)
; -----------------------------------------------------------------------------
CALC_VALUATION:
    PUSH R0
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4

    ; rev_val ($100K) = (mrr / 10) * 7 + (mrr % 10) * 7 / 10
    LD R0, 0x300A           ; mrr ($K)
    MOV R1, R0
    LDI R2, 10
    DIV R1, R2
    LDI R3, 7
    MUL R1, R3              ; R1 = rev_val ($100K)

    ; user_val ($100K): small if mrr == 0, else users / 1000
    LD R2, 0x300C           ; users
    LDI R3, 0
    CMP R0, R3
    JZ CV_NO_REV
    LDI16 R3, 1000
    DIV R2, R3
    ADD R1, R2
CV_NO_REV:
    ; Floor at 1 ($100K)
    LDI R3, 1
    CMP R1, R3
    JGE CV_FLOOR_OK
    LDI R1, 1
CV_FLOOR_OK:
    ; Multiplier (in tenths): min(cap, quality * (40 + hype*4/10) / 1000)
    LD R2, 0x3014           ; hype
    LDI R3, 4
    MUL R2, R3
    LDI R3, 10
    DIV R2, R3
    LDI R3, 40
    ADD R2, R3              ; 40 + 0.4*hype
    LD R3, 0x3012           ; quality
    LDI R4, 10
    DIV R2, R4
    DIV R3, R4
    MUL R2, R3
    LDI R4, 10
    DIV R2, R4              ; R2 = mult in tenths (e.g. 5..18)

    ; Hype cap: 18 (1.8x) if pmf > 70 else 13 (1.3x)
    LD R3, 0x3022
    LDI R4, 70
    CMP R3, R4
    JG CV_HIGH_CAP
    LDI R4, 13
    JMP CV_APPLY_CAP
CV_HIGH_CAP:
    LDI R4, 18
CV_APPLY_CAP:
    CMP R2, R4
    JLE CV_CAP_OK
    MOV R2, R4
CV_CAP_OK:
    LDI R4, 4
    CMP R2, R4
    JGE CV_MULT_FLOOR
    LDI R2, 4
CV_MULT_FLOOR:
    ; val = (base * mult) / 10 (avoid u16 overflow: if base > 1800, div first)
    LDI16 R4, 1800
    CMP R1, R4
    JG CV_LARGE_VAL
    MUL R1, R2
    LDI R4, 10
    DIV R1, R4
    JMP CV_PIVOT_PEN
CV_LARGE_VAL:
    LDI R4, 10
    DIV R1, R4
    MUL R1, R2
    LDI16 R4, 30000
    CMP R1, R4
    JULT CV_PIVOT_PEN
    MOV R1, R4

CV_PIVOT_PEN:
    ; Apply 20% penalty per pivot: val = val * 4 / 5
    LD R3, 0x3024
    LDI R4, 0
CV_PIV_LOOP:
    CMP R3, R4
    JZ CV_DONE
    LDI R2, 5
    DIV R1, R2
    LDI R2, 4
    MUL R1, R2
    LDI R2, 1
    SUB R3, R2
    JMP CV_PIV_LOOP

CV_DONE:
    LDI R4, 1
    CMP R1, R4
    JGE CV_SAVE
    LDI R1, 1
CV_SAVE:
    ST 0x301C, R1

    POP R4
    POP R3
    POP R2
    POP R1
    POP R0
    RET

; -----------------------------------------------------------------------------
; ADVANCE_MONTH — Monthly burn, competition, churn, hype decay, win/loss check
; -----------------------------------------------------------------------------
ADVANCE_MONTH:
    ; month++
    LD R0, 0x3016
    LDI R1, 1
    ADD R0, R1
    ST 0x3016, R0

    ; max_ap = min(8, 3 + devs / 2), ap = max_ap
    LD R0, 0x301E
    LDI R1, 1
    SHR R0, R1
    LDI R1, 3
    ADD R0, R1
    LDI R1, 8
    CMP R0, R1
    JLE AM_AP_OK
    LDI R0, 8
AM_AP_OK:
    ST 0x301A, R0
    ST 0x3018, R0

    ; Competitor growth: +12 for AI(1) / CRYPTO(3), +5 for others
    LD R0, 0x3004
    LDI R1, 1
    CMP R0, R1
    JZ AM_COMP_FAST
    LDI R1, 3
    CMP R0, R1
    JZ AM_COMP_FAST
    LDI R2, 5
    JMP AM_COMP_ADD
AM_COMP_FAST:
    LDI R2, 12
AM_COMP_ADD:
    LD R0, 0x3020
    ADD R0, R2
    LDI16 R1, 400
    CMP R0, R1
    JLE AM_COMP_SAVE
    MOV R0, R1
AM_COMP_SAVE:
    ST 0x3020, R0

    ; Feature debt degrades quality
    LD R0, 0x3026
    LDI R1, 0
    CMP R0, R1
    JLE AM_BURN
    MOV R2, R0
    LDI R1, 2
    MUL R2, R1
    LD R3, 0x3012
    SUB R3, R2
    LDI R1, 15
    CMP R3, R1
    JGE AM_QUAL_SAVE
    LDI R3, 15
AM_QUAL_SAVE:
    ST 0x3012, R3
    LDI R1, 1
    SUB R0, R1
    ST 0x3026, R0

AM_BURN:
    ; Server cost ($K) = users / 10000 (approx $1K per 10K users)
    LD R2, 0x300C
    LDI16 R1, 10000
    DIV R2, R1
    LD R3, 0x300E           ; base burn ($K)
    ADD R3, R2              ; total_burn ($K)

    ; Burn penalty: if total_burn > mrr * 2, +30% extra burn
    LD R4, 0x300A           ; mrr
    MOV R5, R4
    ADD R5, R4              ; mrr * 2
    JO AM_APPLY_CASH        ; mrr * 2 overflowed => definitely > total_burn!
    CMP R3, R5
    JLE AM_APPLY_CASH
    MOV R2, R3
    LDI R1, 3
    MUL R2, R1
    LDI R1, 10
    DIV R2, R1
    ADD R3, R2              ; +30% inefficiency
    LDI16 R0, MSG_HIGH_BURN
    ST 0x3032, R0

AM_APPLY_CASH:
    ; cash = min(30000, cash + mrr) - total_burn (saturating so rich startups never wrap negative!)
    LD R0, 0x3008
    ADD R0, R4              ; + mrr
    JO AM_CASH_SAT
    LDI16 R2, 30000
    CMP R0, R2
    JLE AM_SUB_BURN
AM_CASH_SAT:
    LDI16 R0, 30000
AM_SUB_BURN:
    SUB R0, R3              ; - total_burn
    ST 0x3008, R0

    ; Churn & viral growth on users
    LD R5, 0x300C           ; users
    LDI R1, 0
    CMP R5, R1
    JLE AM_HYPE_DECAY

    ; churn_pct = clamp(5..60, (20 + comp/10 - pmf/15) * 80 / quality)
    LD R2, 0x3020
    LDI R1, 10
    DIV R2, R1
    LDI R1, 20
    ADD R2, R1
    LD R3, 0x3022
    LDI R1, 15
    DIV R3, R1
    SUB R2, R3
    LDI R1, 5
    CMP R2, R1
    JGE AM_CHURN_POS
    LDI R2, 5
AM_CHURN_POS:
    LDI R1, 80
    MUL R2, R1
    LD R3, 0x3012           ; quality
    DIV R2, R3
    LDI R1, 60
    CMP R2, R1
    JLE AM_CHURN_CAP
    LDI R2, 60
AM_CHURN_CAP:
    ; churned = (users / 100) * churn_pct
    MOV R3, R5
    LDI R1, 100
    DIV R3, R1
    MUL R3, R2
    SUB R5, R3

    ; viral = (users / 100) * (hype / 30) * u_mult / 10
    LD R2, 0x300C
    LDI R1, 100
    DIV R2, R1
    LD R3, 0x3014
    LDI R1, 30
    DIV R3, R1
    MUL R2, R3
    LD R3, 0x3028
    MUL R2, R3
    LDI R1, 10
    DIV R2, R1
    ADD R5, R2
    JO AM_USER_MAX
    LDI R1, 0
    CMP R5, R1
    JGE AM_USER_CAP
    LDI R5, 0
AM_USER_CAP:
    LDI16 R1, 30000
    CMP R5, R1
    JLE AM_USER_SAVE
AM_USER_MAX:
    LDI16 R5, 30000
AM_USER_SAVE:
    ST 0x300C, R5

AM_HYPE_DECAY:
    LD R0, 0x3014
    LDI R1, 100
    CMP R0, R1
    JLE AM_EVAL_END
    LDI R1, 15
    SUB R0, R1
    ST 0x3014, R0

AM_EVAL_END:
    CALL CALC_VALUATION

    ; Check BANKRUPT (cash < 0)
    LD R0, 0x3008
    LDI R1, 0
    CMP R0, R1
    JL AM_GAMEOVER

    ; Check UNICORN WIN (valuation >= 10000 ($1.0B) AND mrr >= 1000 ($1.0M))
    LD R0, 0x301C
    LDI16 R1, 10000
    CMP R0, R1
    JL AM_CONTINUE
    LD R0, 0x300A
    LDI16 R1, 1000
    CMP R0, R1
    JL AM_CONTINUE

    LDI R0, 6
    ST 0x3000, R0           ; state = WIN
    LDI16 R0, 1046
    ST 0x100C, R0
    RET

AM_GAMEOVER:
    LDI R0, 5
    ST 0x3000, R0           ; state = GAMEOVER
    LDI16 R0, 180
    ST 0x100C, R0
    RET

AM_CONTINUE:
    LDI16 R0, 587
    ST 0x100C, R0           ; Month advance chime
    RET

; =============================================================================
; Screen Renderer (64x16 CRT)
; =============================================================================
REDRAW_SCREEN:
    CALL 0x0040             ; BIOS CLEAR_SCREEN

    LD R2, 0x3000
    LDI R1, 0
    CMP R2, R1
    JZ DRAW_START
    LDI R1, 1
    CMP R2, R1
    JZ DRAW_SETUP_SEC
    LDI R1, 2
    CMP R2, R1
    JZ DRAW_SETUP_NICHE
    LDI R1, 3
    CMP R2, R1
    JZ DRAW_PLAY
    LDI R1, 4
    CMP R2, R1
    JZ DRAW_PITCH
    LDI R1, 5
    CMP R2, R1
    JZ DRAW_GAMEOVER
    JMP DRAW_WIN

DRAW_START:
    LDI16 R0, 0x210C        ; Row 4, Col 12
    ST 0x2800, R0
    LDI16 R1, MSG_BOX_TOP
    CALL 0x004C
    LDI16 R0, 0x218E        ; Row 6, Col 14
    ST 0x2800, R0
    LDI16 R1, MSG_TITLE
    CALL 0x004C
    LDI16 R0, 0x220E        ; Row 8, Col 14
    ST 0x2800, R0
    LDI16 R1, MSG_SUBTITLE
    CALL 0x004C
    LDI16 R0, 0x22CE        ; Row 11, Col 14
    ST 0x2800, R0
    LDI16 R1, MSG_PRESS_Z
    CALL 0x004C
    LDI16 R0, 0x234C        ; Row 13, Col 12
    ST 0x2800, R0
    LDI16 R1, MSG_BOX_TOP
    CALL 0x004C
    JMP HIDE_CURSOR_RET

DRAW_GAMEOVER:
    LDI16 R0, 0x214C
    ST 0x2800, R0
    LDI16 R1, MSG_BOX_TOP
    CALL 0x004C
    LDI16 R0, 0x21D8
    ST 0x2800, R0
    LDI16 R1, MSG_BANKRUPT
    CALL 0x004C
    LDI16 R0, 0x2250
    ST 0x2800, R0
    LDI16 R1, MSG_BANKRUPT_2
    CALL 0x004C
    LDI16 R0, 0x22D2
    ST 0x2800, R0
    LDI16 R1, MSG_RETRY_Z
    CALL 0x004C
    LDI16 R0, 0x234C
    ST 0x2800, R0
    LDI16 R1, MSG_BOX_TOP
    CALL 0x004C
    JMP HIDE_CURSOR_RET

DRAW_WIN:
    LDI16 R0, 0x214C
    ST 0x2800, R0
    LDI16 R1, MSG_BOX_TOP
    CALL 0x004C
    LDI16 R0, 0x21D0
    ST 0x2800, R0
    LDI16 R1, MSG_WIN_1
    CALL 0x004C
    LDI16 R0, 0x2250
    ST 0x2800, R0
    LDI16 R1, MSG_WIN_2
    CALL 0x004C
    LDI16 R0, 0x22D2
    ST 0x2800, R0
    LDI16 R1, MSG_RETRY_Z
    CALL 0x004C
    LDI16 R0, 0x234C
    ST 0x2800, R0
    LDI16 R1, MSG_BOX_TOP
    CALL 0x004C
    JMP HIDE_CURSOR_RET

DRAW_SETUP_SEC:
    LDI16 R1, MSG_REG_HDR
    CALL 0x004C
    CALL 0x0048
    LDI16 R1, MSG_DIVIDER
    CALL 0x004C
    CALL 0x0048
    LDI16 R1, MSG_PICK_SEC
    CALL 0x004C
    CALL 0x0048
    CALL 0x0048

    LDI R10, 0              ; i = 0..4
    LDI R11, 5
    LD R12, 0x3002          ; menu_idx
    LDI16 R13, TBL_SEC_NAMES
    JMP DRAW_LIST_LOOP

DRAW_SETUP_NICHE:
    LDI16 R1, MSG_REG_HDR
    CALL 0x004C
    CALL 0x0048
    LDI16 R1, MSG_DIVIDER
    CALL 0x004C
    CALL 0x0048
    LDI16 R1, MSG_PICK_NICHE
    CALL 0x004C
    CALL 0x0048
    CALL 0x0048

    LDI R10, 0
    LDI R11, 6
    LD R12, 0x3002
    LDI16 R13, TBL_NICHE_NAMES

DRAW_LIST_LOOP:
    CMP R10, R11
    JZ DRAW_LIST_FOOT
    LDI R0, ' '
    CALL 0x0044
    CALL 0x0044
    CMP R10, R12
    JZ DLL_SEL
    LDI R0, ' '
    JMP DLL_MARK
DLL_SEL:
    LDI R0, '>'
DLL_MARK:
    CALL 0x0044
    LDI R0, ' '
    CALL 0x0044

    MOV R4, R10
    LDI R1, 1
    SHL R4, R1
    MOV R5, R13
    ADD R5, R4
    LDW R1, R5
    CALL 0x004C
    CALL 0x0048

    LDI R1, 1
    ADD R10, R1
    JMP DRAW_LIST_LOOP

DRAW_LIST_FOOT:
    LDI16 R0, 0x2380        ; Row 14
    ST 0x2800, R0
    LDI16 R1, MSG_SETUP_KEYS
    CALL 0x004C
    JMP HIDE_CURSOR_RET

; --- Draw KPI Header (shared by PLAY & PITCH) ---
DRAW_KPI_HEADER:
    ; Row 0: "<NICHE> <SECTOR>   MO:N  AP:A/M"
    LDI16 R0, 0x2000
    ST 0x2800, R0

    LD R4, 0x3006           ; niche_idx
    LDI R1, 1
    SHL R4, R1
    LDI16 R5, TBL_NICHE_NAMES
    ADD R5, R4
    LDW R1, R5
    CALL 0x004C
    LDI R0, ' '
    CALL 0x0044

    LD R4, 0x3004           ; sector_idx
    LDI R1, 1
    SHL R4, R1
    LDI16 R5, TBL_SEC_SHORT
    ADD R5, R4
    LDW R1, R5
    CALL 0x004C

    LDI16 R0, 0x2022        ; Row 0, Col 34
    ST 0x2800, R0
    LDI16 R1, LBL_MO
    CALL 0x004C
    LD R8, 0x3016
    CALL PRINT_DEC

    LDI16 R0, 0x202E        ; Row 0, Col 46
    ST 0x2800, R0
    LDI16 R1, LBL_AP
    CALL 0x004C
    LD R8, 0x3018
    CALL PRINT_DEC
    LDI R0, '/'
    CALL 0x0044
    LD R8, 0x301A
    CALL PRINT_DEC

    ; Row 1: "CASH:$50K   BURN:$2K   USERS:0   MRR:$0K"
    LDI16 R0, 0x2040
    ST 0x2800, R0
    LDI16 R1, LBL_CASH
    CALL 0x004C
    LD R8, 0x3008
    CALL PRINT_MONEY_K

    LDI16 R0, 0x2050        ; Col 16
    ST 0x2800, R0
    LDI16 R1, LBL_BURN
    CALL 0x004C
    LD R8, 0x300E
    CALL PRINT_MONEY_K

    LDI16 R0, 0x2060        ; Col 32
    ST 0x2800, R0
    LDI16 R1, LBL_USR
    CALL 0x004C
    LD R8, 0x300C
    CALL PRINT_DEC

    LDI16 R0, 0x2070        ; Col 48
    ST 0x2800, R0
    LDI16 R1, LBL_MRR
    CALL 0x004C
    LD R8, 0x300A
    CALL PRINT_MONEY_K

    ; Row 2: "VAL:$100K  EQ:100.0%  PMF:50%  QL:90  CMP:80"
    LDI16 R0, 0x2080
    ST 0x2800, R0
    LDI16 R1, LBL_VAL
    CALL 0x004C
    LD R8, 0x301C
    CALL PRINT_VAL_100K

    LDI16 R0, 0x2090        ; Col 16
    ST 0x2800, R0
    LDI16 R1, LBL_EQ
    CALL 0x004C
    LD R8, 0x3010
    CALL PRINT_TENTHS
    LDI R0, '%'
    CALL 0x0044

    LDI16 R0, 0x20A0        ; Col 32
    ST 0x2800, R0
    LDI16 R1, LBL_PMF
    CALL 0x004C
    LD R8, 0x3022
    CALL PRINT_DEC
    LDI R0, '%'
    CALL 0x0044

    LDI16 R0, 0x20AD        ; Col 45
    ST 0x2800, R0
    LDI16 R1, LBL_QUAL
    CALL 0x004C
    LD R8, 0x3012
    CALL PRINT_DEC

    LDI16 R0, 0x20B6        ; Col 54
    ST 0x2800, R0
    LDI16 R1, LBL_CMP
    CALL 0x004C
    LD R8, 0x3020
    CALL PRINT_DEC

    ; Row 3: Divider
    LDI16 R0, 0x20C0
    ST 0x2800, R0
    LDI16 R1, MSG_DIVIDER
    CALL 0x004C
    RET

DRAW_PLAY:
    CALL DRAW_KPI_HEADER

    ; Rows 4..10: 7 Actions
    LDI R10, 0              ; i = 0..6
    LDI R11, 7
    LD R12, 0x3002          ; menu_idx
    LDI16 R13, TBL_ACT_TEXT
    LDI16 R14, 0x2100       ; Row 4 start
DP_ACT_LOOP:
    CMP R10, R11
    JZ DP_FOOTER
    ST 0x2800, R14

    CMP R10, R12
    JZ DP_SEL
    LDI R0, ' '
    JMP DP_MARK
DP_SEL:
    LDI R0, '>'
DP_MARK:
    CALL 0x0044
    LDI R0, ' '
    CALL 0x0044

    MOV R4, R10
    LDI R1, 1
    SHL R4, R1
    MOV R5, R13
    ADD R5, R4
    LDW R1, R5
    CALL 0x004C

    LDI R1, 64
    ADD R14, R1
    LDI R1, 1
    ADD R10, R1
    JMP DP_ACT_LOOP

DP_FOOTER:
    ; Row 12: Divider
    LDI16 R0, 0x2300
    ST 0x2800, R0
    LDI16 R1, MSG_DIVIDER
    CALL 0x004C

    ; Row 13: Status message (if any)
    LDI16 R0, 0x2340
    ST 0x2800, R0
    LD R1, 0x3032
    LDI R2, 0
    CMP R1, R2
    JZ DP_KEYS
    LDI16 R1, LBL_MSG_PFX
    CALL 0x004C
    LD R1, 0x3032
    CALL 0x004C

DP_KEYS:
    ; Row 15: Controls
    LDI16 R0, 0x23C0
    ST 0x2800, R0
    LDI16 R1, MSG_PLAY_KEYS
    CALL 0x004C
    JMP HIDE_CURSOR_RET

DRAW_PITCH:
    CALL DRAW_KPI_HEADER

    LDI16 R0, 0x218C        ; Row 6, Col 12
    ST 0x2800, R0
    LDI16 R1, MSG_BOX_TOP
    CALL 0x004C

    LDI16 R0, 0x21D4        ; Row 7, Col 20
    ST 0x2800, R0
    LDI16 R1, MSG_PITCH_HDR
    CALL 0x004C

    LDI16 R0, 0x2250        ; Row 9, Col 16
    ST 0x2800, R0
    LDI16 R1, MSG_PITCH_CASH
    CALL 0x004C
    LD R8, 0x302E
    CALL PRINT_MONEY_K

    LDI16 R0, 0x2290        ; Row 10, Col 16
    ST 0x2800, R0
    LDI16 R1, MSG_PITCH_EQ
    CALL 0x004C
    LD R8, 0x3030
    CALL PRINT_TENTHS
    LDI R0, '%'
    CALL 0x0044

    LDI16 R0, 0x230E        ; Row 12, Col 14
    ST 0x2800, R0
    LDI16 R1, MSG_PITCH_KEYS
    CALL 0x004C

    LDI16 R0, 0x234C        ; Row 13, Col 12
    ST 0x2800, R0
    LDI16 R1, MSG_BOX_TOP
    CALL 0x004C

HIDE_CURSOR_RET:
    LDI R0, 0
    ST 0x2800, R0           ; Hide blinking block cursor for clean UI
    RET

; =============================================================================
; Number Formatting & RNG Helpers
; =============================================================================

; PRINT_DEC: signed 16-bit integer in R8
PRINT_DEC:
    PUSH R0
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4
    PUSH R5
    PUSH R8

    LDI R0, 0
    CMP R8, R0
    JZ PD_ZERO
    JG PD_POS
    LDI R0, '-'
    CALL 0x0044
    LDI R0, 0
    SUB R0, R8
    MOV R8, R0
PD_POS:
    LDI16 R1, 0x2A00
    LDI R2, 0
    LDI R3, 10
    LDI R4, 1
PD_EXT:
    LDI R0, 0
    CMP R8, R0
    JZ PD_PR
    MOV R5, R8
    MOD R5, R3
    LDI R0, '0'
    ADD R5, R0
    MOV R0, R1
    ADD R0, R2
    STR R0, R5
    ADD R2, R4
    DIV R8, R3
    JMP PD_EXT
PD_PR:
    LDI R0, 0
    CMP R2, R0
    JZ PD_DONE
    SUB R2, R4
    MOV R5, R1
    ADD R5, R2
    LDR R0, R5
    CALL 0x0044
    JMP PD_PR
PD_ZERO:
    LDI R0, '0'
    CALL 0x0044
PD_DONE:
    POP R8
    POP R5
    POP R4
    POP R3
    POP R2
    POP R1
    POP R0
    RET

; PRINT_TENTHS: e.g. 1000 -> "100.0"
PRINT_TENTHS:
    PUSH R0
    PUSH R1
    PUSH R8
    MOV R1, R8
    LDI R0, 10
    DIV R8, R0
    CALL PRINT_DEC
    LDI R0, '.'
    CALL 0x0044
    LDI R0, 10
    MOD R1, R0
    MOV R8, R1
    CALL PRINT_DEC
    POP R8
    POP R1
    POP R0
    RET

; PRINT_MONEY_K: R8 in $1K (e.g. 50 -> "$50K", 1250 -> "$1.2M")
PRINT_MONEY_K:
    PUSH R0
    PUSH R1
    PUSH R8
    LDI R0, 0
    CMP R8, R0
    JGE PMK_POS
    LDI R0, '-'
    CALL 0x0044
    LDI R0, 0
    SUB R0, R8
    MOV R8, R0
PMK_POS:
    LDI R0, '$'
    CALL 0x0044
    LDI16 R1, 1000
    CMP R8, R1
    JGE PMK_M
    CALL PRINT_DEC
    LDI R0, 'K'
    CALL 0x0044
    JMP PMK_DONE
PMK_M:
    LDI R0, 100
    DIV R8, R0              ; Tenths of $M
    CALL PRINT_TENTHS
    LDI R0, 'M'
    CALL 0x0044
PMK_DONE:
    POP R8
    POP R1
    POP R0
    RET

; PRINT_VAL_100K: R8 in $100K (e.g. 1 -> "$100K", 72 -> "$7.2M", 10500 -> "$1.0B")
PRINT_VAL_100K:
    PUSH R0
    PUSH R1
    PUSH R8
    LDI R0, '$'
    CALL 0x0044
    LDI16 R1, 10000
    CMP R8, R1
    JGE PV_B
    LDI R1, 10
    CMP R8, R1
    JGE PV_M
    LDI R0, 100
    MUL R8, R0
    CALL PRINT_DEC
    LDI R0, 'K'
    CALL 0x0044
    JMP PV_DONE
PV_M:
    CALL PRINT_TENTHS
    LDI R0, 'M'
    CALL 0x0044
    JMP PV_DONE
PV_B:
    LDI16 R0, 1000
    DIV R8, R0              ; Tenths of $B
    CALL PRINT_TENTHS
    LDI R0, 'B'
    CALL 0x0044
PV_DONE:
    POP R8
    POP R1
    POP R0
    RET

; 16-bit LFSR RNG (seed at 0x3034 -> R8)
FOUNDER_RNG:
    PUSH R1
    PUSH R2
    PUSH R3
    PUSH R4
    LD R1, 0x3034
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
    ST 0x3034, R1
    MOV R8, R1
    POP R4
    POP R3
    POP R2
    POP R1
    RET

; =============================================================================
; Read-Only Data Tables (.DW pointer/stat tables & .ASCIZ strings)
; =============================================================================
TBL_SEC_NAMES:
    .DW STR_SEC_0, STR_SEC_1, STR_SEC_2, STR_SEC_3, STR_SEC_4
TBL_SEC_SHORT:
    .DW STR_SS_0, STR_SS_1, STR_SS_2, STR_SS_3, STR_SS_4
TBL_SEC_UMULT:
    .DW 8, 10, 14, 11, 5
TBL_SEC_RMULT:
    .DW 15, 9, 4, 7, 18
TBL_SEC_BMULT:
    .DW 10, 13, 12, 15, 18

TBL_NICHE_NAMES:
    .DW STR_N_0, STR_N_1, STR_N_2, STR_N_3, STR_N_4, STR_N_5

TBL_ACT_AP:
    .DW 1, 1, 1, 2, 1, 3, 3
TBL_ACT_TEXT:
    .DW STR_A0, STR_A1, STR_A2, STR_A3, STR_A4, STR_A5, STR_A6

STR_SEC_0: .ASCIZ "SAAS      (BALANCED | 1.5X REV)"
STR_SEC_1: .ASCIZ "AI        (1.3X BURN | HIGH COMP)"
STR_SEC_2: .ASCIZ "SOCIAL    (1.4X USERS | LOW REV)"
STR_SEC_3: .ASCIZ "CRYPTO    (VOLATILE | 1.5X BURN)"
STR_SEC_4: .ASCIZ "HARDWARE  (1.8X REV | 1.8X BURN)"

STR_SS_0: .ASCIZ "SAAS"
STR_SS_1: .ASCIZ "AI"
STR_SS_2: .ASCIZ "SOCIAL"
STR_SS_3: .ASCIZ "CRYPTO"
STR_SS_4: .ASCIZ "HARDWARE"

STR_N_0: .ASCIZ "ED-TECH"
STR_N_1: .ASCIZ "FIN-TECH"
STR_N_2: .ASCIZ "MED-TECH"
STR_N_3: .ASCIZ "GAMING"
STR_N_4: .ASCIZ "ENTERPRISE"
STR_N_5: .ASCIZ "DATING"

STR_A0: .ASCIZ "BUILD MVP    [1AP] +QUALITY +PMF -DEBT"
STR_A1: .ASCIZ "MARKETING    [1AP] SPEND CASH -> +USERS"
STR_A2: .ASCIZ "SALES PUSH   [1AP] CONVERT USERS -> MRR"
STR_A3: .ASCIZ "HIRE DEV     [2AP] +$5K BURN | +AP CAP"
STR_A4: .ASCIZ "CUSTOMER DEV [1AP] ++PMF (INTERVIEWS)"
STR_A5: .ASCIZ "PITCH VC     [3AP] SEEK SEED/SERIES DEAL"
STR_A6: .ASCIZ "PIVOT        [3AP] NEW NICHE | -20% VAL"

MSG_BOX_TOP:    .ASCIZ "========================================"
MSG_TITLE:      .ASCIZ "   AMADEUS FOUNDER  (IBN-5100-A)   "
MSG_SUBTITLE:   .ASCIZ "     BUILD THE NEXT $1B UNICORN    "
MSG_PRESS_Z:    .ASCIZ "  [Z/ENTER] START     [Q] BIOS     "
MSG_RETRY_Z:    .ASCIZ "  [Z/ENTER] RETRY     [Q] BIOS     "
MSG_BANKRUPT:   .ASCIZ "BANKRUPT!"
MSG_BANKRUPT_2: .ASCIZ "YOUR STARTUP RAN OUT OF CASH."
MSG_WIN_1:      .ASCIZ "UNICORN STATUS ACHIEVED!"
MSG_WIN_2:      .ASCIZ "IPO / ACQUISITION COMPLETE!"

MSG_REG_HDR:    .ASCIZ "AMADEUS FOUNDER - STARTUP REGISTRATION"
MSG_DIVIDER:    .ASCIZ "----------------------------------------------------------------"
MSG_PICK_SEC:   .ASCIZ "SELECT CORE SECTOR:"
MSG_PICK_NICHE: .ASCIZ "SELECT TARGET NICHE:"
MSG_SETUP_KEYS: .ASCIZ "[W/S] MOVE   [Z/ENTER] SELECT   [Q] BIOS"
MSG_PLAY_KEYS:  .ASCIZ "[W/S] MOVE  [Z/ENTER] RUN  [E] END MONTH  [Q] BIOS"

MSG_PITCH_HDR:  .ASCIZ "VC TERM SHEET OFFER"
MSG_PITCH_CASH: .ASCIZ "VC FIRM OFFERS:  "
MSG_PITCH_EQ:   .ASCIZ "FOR EQUITY:      "
MSG_PITCH_KEYS: .ASCIZ "[Z/ENTER] ACCEPT     [X] REJECT"

LBL_MO:         .ASCIZ "MO:"
LBL_AP:         .ASCIZ "AP:"
LBL_CASH:       .ASCIZ "CASH:"
LBL_BURN:       .ASCIZ "BURN:"
LBL_USR:        .ASCIZ "USR:"
LBL_MRR:        .ASCIZ "MRR:"
LBL_VAL:        .ASCIZ "VAL:"
LBL_EQ:         .ASCIZ "EQ:"
LBL_PMF:        .ASCIZ "PMF:"
LBL_QUAL:       .ASCIZ "QL:"
LBL_CMP:        .ASCIZ "CMP:"
LBL_MSG_PFX:    .ASCIZ ">> "

MSG_WELCOME:    .ASCIZ "STARTUP REGISTERED! REACH $1B VAL & $1M MRR"
MSG_SHIPPED:    .ASCIZ "SHIPPED NEW FEATURE! +QUALITY +PMF"
MSG_ADS_OK:     .ASCIZ "AD CAMPAIGN LIVE! NEW USERS ACQUIRED"
MSG_NO_CASH:    .ASCIZ "NOT ENOUGH CASH FOR MARKETING!"
MSG_SALES_OK:   .ASCIZ "SALES PUSH CLOSED NEW MRR!"
MSG_NO_USERS:   .ASCIZ "NEED >100 USERS BEFORE SALES PUSH!"
MSG_HIRED:      .ASCIZ "HIRED DEVELOPER! BURN +$5K (+AP NEXT MO)"
MSG_CUSTDEV:    .ASCIZ "CUSTOMER INTERVIEWS BOOSTED PMF!"
MSG_PIVOTED:    .ASCIZ "PIVOTED TO NEW NICHE! -20% VAL +DEBT"
MSG_NO_AP:      .ASCIZ "NOT ENOUGH ACTION POINTS THIS MONTH!"
MSG_HIGH_BURN:  .ASCIZ "BURN > 2X MRR! -30% CASH EFFICIENCY!"
MSG_RAISED:     .ASCIZ "FUNDING ROUND CLOSED! CASH ADDED"
MSG_REJECTED:   .ASCIZ "REJECTED VC TERM SHEET OFFER."
