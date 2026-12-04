# A-BASIC (Amadeus BASIC) V1.0

**A-BASIC** is the primary interactive operating system shell for the **IBN-5100-A (Amadeus)** Fantasy PC. It is written entirely in IBN-5100-A Rev 2.0 assembly ([amadeus_os.asm](amadeus_os.asm)) and runs bare-metal out of the **32 KB Bank 0 Language ROS (`0x8000`–`0xFFFF`)**, booted by the 4 KB Executive BIOS ([bios.asm](bios.asm)).

Inspired by classic 1970s microcomputers (including the 1975 IBM 5100), powering on the IBN-5100-A drops you straight into the `> ` BASIC prompt on a scrolling 64×16 green CRT.

---

## Quick Start

```bash
cd hardware

# Interactive headless terminal (pure Rust, with persistent .tape file)
cargo run --bin headless --no-default-features -- --tape mygame.tape

# Glowing green 64x16 CRT window (requires minifb / gui feature)
cargo run --bin hardware -- bios.bin --bank0 abasic.bin --tape mygame.tape
```

---

## Language Features

### 1. Variables (`A`–`Z`)
- **26 single-letter scalar variables** (`A` through `Z`), uppercase.
- All values are **16-bit signed integers** (`-32768` to `32767`).
- Zero-initialized on boot and on `NEW`.
- Stored sequentially in Fixed RAM at `0x2B00`–`0x2B33` (2 bytes Big-Endian each).

### 2. Arrays (`DIM` & `X(expr)`)
- **26 arrays** (`A` through `Z`), independent from scalar variables.
- Declare with `DIM X(size)` where `size` is any expression evaluating to `1..=256` (indices `0` to `size - 1`).
- Index expressions can be arbitrary math expressions (`A(I + 1)`).
- Arrays are dynamically allocated from the dedicated **4 KB Array Data Pool (`0x5000`–`0x5FFF`)**, completely separate from Program Memory (`0x3000`–`0x4FFF`).
- Out-of-bounds indices (`< 0` or `>= size`) or undeclared arrays trigger `ARRAY INDEX ERROR`.

```basic
> DIM A(10)
> LET I = 2
> LET A(I) = 100
> PRINT A(1 + 1)
100
```

### 3. Assignment (`LET`)
Assigns any expression to a scalar variable or array element.
```basic
> LET A = 5
> LET X = 1000
> LET B = A + X
> LET A(0) = B * 2
```
*Note: The `LET` keyword is required for assignment. Typing `A = 5` produces a `SYNTAX ERROR`.*

### 4. Printing & Immediate Evaluation (`PRINT`)
`PRINT` supports **mixed strings and expressions** separated by `;` (no space) or `,` (single space):
- A trailing `;` or `,` suppresses the automatic newline (ideal with `LOCATE` for game drawing).
- Bare `PRINT` outputs a blank line.
- Typing a raw expression at the prompt without `PRINT` also evaluates and prints it immediately.

```basic
> PRINT "EL PSY KONGROO"
EL PSY KONGROO
> LET S = 42
> PRINT "SCORE: "; S
SCORE: 42
> PRINT "X=", 10; " Y=", 20;
```

### 5. Mathematical Expressions
Full signed 16-bit integer arithmetic (`-32768` to `32767`):
- `+` Addition (hardware `JO` overflow check → `OVERFLOW ERROR`)
- `-` Subtraction (hardware `JO` overflow check → `OVERFLOW ERROR`) and unary negation (`-5`, `-A`)
- `*` Multiplication (low 16-bit two's complement)
- `/` Signed integer division via `IDIV` (`-10 / 2 = -5`; division by `0` → `DIV BY ZERO`)

#### Left-to-Right Evaluation & Space Agnosticism
Expressions are evaluated strictly **left-to-right** (no PEMDAS/BODMAS operator precedence), and spaces around tokens are ignored:
```basic
> 5 + 5 * 2
20
> LET A=5+3
> PRINT -10 / 2
-5
```

### 6. Random Numbers (`RND` & `RND(N)`)
Powered by a maximal-period 16-bit Fibonacci LFSR (`x^16 + x^14 + x^13 + x^11 + 1`, taps at bits 15, 13, 12, 10) seeded to `0xDEAD` at `0x2812` on boot and `NEW`:
- `RND` or `RND()` returns a non-negative 16-bit random integer (`0`–`32767`).
- `RND(N)` returns a random integer in `0` to `N - 1`, where `N` can be any positive expression.

```basic
> PRINT RND
17463
> PRINT RND(6) + 1
4
> LET X = RND(100)
```

### 7. Sorted Program Editing, `LIST`, `RUN`, `GOTO`, `NEW`, `REM`, `END`
Prefixing a command with a line number stores it in a **sorted linked list** in Fixed RAM (`0x3000`–`0x4FFF`):
- **Insert in order:** Typing `15 ...` inserts between lines `10` and `20`.
- **Replace:** Typing an existing line number overwrites that line.
- **Delete:** Typing a bare line number (e.g. `20`) removes that line.
- `LIST` — Prints all stored lines in ascending numeric order.
- `RUN` — Resets `FOR`/`GOSUB` stacks and executes from the first line.
- `GOTO <expr>` — Jumps execution to the target line (`LINE ERROR` if missing).
- `REM ...` — Comment line (ignored during execution).
- `END` — Cleanly halts program execution and returns to the `> ` prompt.
- `NEW` — Clears program memory, scalar variables, arrays, stacks, and resets the RNG seed.

### 8. Loops (`FOR` / `NEXT`) & Subroutines (`GOSUB` / `RETURN`)
- **`FOR <var> = <start> TO <limit> [STEP <step>]` / `NEXT [<var>]`** — Supports up to **8 nested loops** (`0x2C00`–`0x2C3F`) and positive or negative `STEP` values (default `1`).
- **`GOSUB <line_expr>` / `RETURN`** — Supports up to **32 nested subroutine calls** (`0x2C40`–`0x2C7F`).

```basic
> 10 FOR I = 1 TO 3
> 20 GOSUB 100
> 30 NEXT I
> 40 END
> 100 PRINT "COUNT: "; I
> 110 RETURN
> RUN
COUNT: 1
COUNT: 2
COUNT: 3
```

### 9. User Input (`INPUT`)
`INPUT X` pauses execution, displays `? `, reads an expression from the user, stores the result in variable `X`, and resumes program execution:
```basic
> 10 INPUT X
> 20 PRINT X * 2
> RUN
? 42
84
```

### 10. Conditionals (`IF ... THEN`)
Evaluates signed comparisons (`=`, `<`, `>`, `<=`, `>=`, `<>`) between arbitrary expressions on both sides, and executes the command after `THEN` if true:
```basic
> IF -5 < 0 THEN PRINT "NEGATIVE"
NEGATIVE
> IF K <> 0 THEN GOTO 100
```

### 11. Game & Hardware Commands (`CLS`, `LOCATE`, `INKEY`, `WAIT`, `BEEP`)
- **`CLS`** — Clears the 64×16 CRT via BIOS `0x0040` and resets the cursor to `(0, 0)`. (Output past row 15 scrolls automatically via BIOS.)
- **`LOCATE <col>, <row>`** — Moves the CRT cursor to column `0..63`, row `0..15` (`0x2000 + row * 64 + col`). Pair with `PRINT "@";` to draw without scrolling.
- **`INKEY`** — Non-blocking expression function that pops the next ASCII key from the 64-byte hardware keyboard FIFO, or returns `0` if no key is queued.
- **`WAIT <ticks>`** — Pauses for `<ticks>` ticks of the BIOS 60 Hz hardware timer (`0x2820`; e.g., `WAIT 60` ≈ 1 second at 1 MHz).
- **`BEEP [<tone>]`** — Writes `<tone>` (default `1`) to `IO_BUZZER_CTRL` (`0x100C`).

### 12. Magnetic Tape Storage (`CSAVE` / `CLOAD`)
Saves and restores the stored BASIC program (including its sorted linked-list head pointer) using the IBN-5100-A's 16-bit aligned tape controller (`0x1010`–`0x1017`). Pass `--tape <file.tape>` to `hardware` or `headless` to persist programs to disk across reboots (`CSAVE` auto-flushes as soon as the tape motor turns off):
- `CSAVE` — Turns on motor, rewinds, writes a 2-byte length header, 2-byte head pointer, and program RAM from `0x3000`, turns off motor (flushing `.tape` to disk), and prints `OK` (or `EMPTY`).
- `CLOAD` — Rewinds, restores the program bytes and head pointer back into `0x3000`, and prints `OK` (or `EMPTY`).

---

## Error Messages & Hardware Feedback

On any runtime or syntax error, A-BASIC writes `1` to `IO_BUZZER_CTRL` (`0x100C`), prints the error message, and halts `RUN` mode:

| Message | Cause |
| :--- | :--- |
| `SYNTAX ERROR` | Unknown command, malformed expression, missing `=` / `THEN` / `)`, or invalid `DIM` size (`<= 0` or `> 256`) |
| `DIV BY ZERO` | Division by `0` |
| `OVERFLOW ERROR` | Signed 16-bit overflow on `+`, `-`, or `-32768 / -1` (detected directly via CPU `JO` flag) |
| `ARRAY INDEX ERROR` | Array index `< 0`, `>= declared size`, undeclared array access, or array pool (`0x5000`–`0x5FFF`) exhausted |
| `LINE ERROR` | `GOTO` or `GOSUB` target line number does not exist |
| `STACK ERROR` | `FOR`/`NEXT` or `GOSUB`/`RETURN` stack overflow or underflow |
| `EMPTY` | `CSAVE` with no program in memory, or `CLOAD` from an empty tape |

---

## Fixed RAM Memory Map (`0x2800`–`0x7FFF`)

| Address Range | Size | Purpose |
| :--- | :--- | :--- |
| `0x2800`–`0x2801` | 2 B | CRT cursor VRAM pointer (BIOS-managed) |
| `0x2802`–`0x281F` | 30 B | A-BASIC interpreter state (input cursor, `LET`/`INPUT` targets, `FOR`/`GOSUB` stack pointers, program & array pointers, run mode, RNG seed at `0x2812`, `IF`/`FOR` temps) |
| `0x2820`–`0x2821` | 2 B | 60 Hz hardware timer tick counter (BIOS ISR) |
| `0x2900`–`0x293F` | 64 B | Interactive input line buffer |
| `0x2A00`–`0x2A1F` | 32 B | `ITOA` digit formatting scratch buffer |
| `0x2B00`–`0x2B33` | 52 B | Scalar variables `A`–`Z` (26 × 2 B) |
| `0x2B34`–`0x2B9B` | 104 B | Array metadata `A`–`Z` (26 × 4 B: `[Size, DataPtr]`) |
| `0x2C00`–`0x2C3F` | 64 B | `FOR` loop stack (8 nested loops × 8 B) |
| `0x2C40`–`0x2C7F` | 64 B | `GOSUB` return stack (32 nested calls × 2 B) |
| `0x3000`–`0x4FFF` | 8 KB | Sorted program line linked-list storage |
| `0x5000`–`0x5FFF` | 4 KB | Dynamic array data pool (up to 2,048 signed 16-bit elements) |
| `0x6000`–`0x7FFE` | 8 KB | Hardware stack (`SP` resets to `0x7FFE`) |

---

## Changelog

### V1.0 (Current) — Game-Ready A-BASIC
- **Sorted line editing:** Out-of-order insertion, line replacement, and bare line-number deletion (with `CSAVE`/`CLOAD` preserving the sorted head pointer).
- **Structured control flow:** Nested `FOR ... TO ... [STEP ...] / NEXT`, nested `GOSUB / RETURN`, `REM`, `END`, `STACK ERROR`, and extended `IF` operators (`<=`, `>=`, `<>`).
- **Mixed `PRINT`:** Multiple strings and expressions separated by `;` or `,`, trailing separator newline suppression, and bare `PRINT`.
- **Game commands & 60 Hz timer:** `LOCATE X, Y`, non-blocking `INKEY`, `WAIT <ticks>` (backed by the BIOS 60 Hz hardware timer enabled on boot), and `BEEP [<tone>]`.

### V0.9 — Rev 2.0 Architecture & Bank 0 Port
- **Ported to 32 KB Bank 0 Language ROS (`.ORG 0x8000`)**, booted by the new 4 KB Executive BIOS (`bios.asm`, 458 bytes); A-BASIC binary is 3,214 bytes with ~29.5 KB free for future expansion.
- **Rewritten cleanly on ISA Rev 2.0** (`LDI16`, `MOV`, `PUSH`/`POP`, `AND`, `IDIV`, `MOD`, `LDW`/`STW`, hardware `JO`/`JL`/`JG`/`JNZ` branches, and `.ASCIZ` string tables).
- **Unified recursive expression evaluator** (`EVAL_EXPR` / `EVAL_ATOM`) supporting signed division (`-10 / 2 = -5`), unary minus, nested array index expressions (`A(I + 1)`), and `RND(N)`.
- **Fixed V0.6–V0.8.1 bugs:**
  - Fixed `DIM`, `LET A(I) = ...`, `CLOAD`, and `RND` / `RND(N)` parsing and execution.
  - Separated Array Data Pool (`0x5000`–`0x5FFF`) from Program Memory (`0x3000`–`0x4FFF`).
  - Aligned `IF` scratch slots (`0x2816` / `0x2818`) and tape I/O (`0x1010`–`0x1017`) to 16-bit boundaries with real `IO_TAPE_DELAY` waiting.
- **Added `NEW` command** and **real 16-row CRT scrolling** via BIOS.
- **Verified with headless integration tests** (`hardware/src/os_tests.rs`).

### V0.8.1
- Initial `RND` LFSR design and documentation.

### V0.8
- Added `CSAVE` / `CLOAD` commands and memory-mapped tape controller.

### V0.7
- Added `DIM` array declarations, `X(index)` syntax, and `ARRAY INDEX ERROR`.

### V0.6
- Added `IF...THEN` conditionals (`=`, `<`, `>`), overflow checking, and buzzer feedback.

### V0.5
- Added `INPUT` command.

### V0.4
- Added numbered program lines, `LIST`, `RUN`, and `GOTO`.

### V0.3
- Added `CLS` command and quoted string support in `PRINT`.

### V0.2
- Added `PRINT` and `LET` commands.

### V0.1
- Initial release with 26 variables (`A`–`Z`), left-to-right math, and `ATOI`/`ITOA`.
