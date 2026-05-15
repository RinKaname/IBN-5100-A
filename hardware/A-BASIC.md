# A-BASIC (Amadeus BASIC) V0.8.1

A-BASIC is the primary, interactive operating system shell for the **IBN-5100-A** (Amadeus) Fantasy PC. It is written entirely in the custom 16-bit RISC assembly language of the host hardware and runs directly on the bare metal.

Instead of dropping the user into a traditional DOS-style command prompt (`C:\>`), the IBN-5100-A bootloader immediately initializes the A-BASIC interpreter environment, historically inspired by early microcomputers (like Dartmouth BASIC and early MS BASIC).

## Features

### 14. Random Number Generation (`RND`)
A-BASIC includes a fast LFSR-based random number generator!
- `RND` returns a 16-bit random value (0-65535)
- Uses a 16-bit Fibonacci LFSR with taps at bits 14, 13, and 11
- Seed is stored at memory addresses `0x2BFE-0x2BFF` and initialized to `0xDEAD` on boot
- Period of 65,535 values before repeating
- Deterministic for debugging and reproducible game behavior

```basic
> PRINT RND
23847
> PRINT RND
51293
> LET X = RND
> PRINT X
12045
```

*Note: RND(N) with modulus argument will be added in V0.8.2. For now, use modulo arithmetic manually: `RND - ((RND / N) * N)` for 0 to N-1 range.*

### 1. Variables
A-BASIC provides **26 single-letter variables** (`A` through `Z`).
- All variables are 16-bit signed integers.
- Variables are zero-initialized on boot.
- They are stored sequentially in Fixed RAM starting at `0x2B00`.

### 2. Arrays
A-BASIC supports **26 arrays** (`A` through `Z`), separate from scalar variables!
- Arrays are declared using the `DIM` command: `DIM X(10)` creates array X with 10 elements (indices 0-9).
- Array elements are accessed using parentheses: `X(0)`, `X(5)`, etc.
- Each array can hold up to 256 16-bit signed integers.
- Arrays are stored in a dedicated data pool starting at `0x2C00`.
- Array metadata (size and pointer) is stored at `0x2B34` - `0x2B9B`.
- Accessing an index out of bounds triggers an `ARRAY INDEX ERROR`.

```basic
> DIM A(10)
> LET A(0) = 100
> PRINT A(0)
100
```

### 3. Assignment (`LET`)
You can assign values to variables using the `LET` keyword.
```basic
> LET A = 5
> LET X = 1000
> LET B = A + X
```
*Note: The `LET` keyword is strictly required for assignment. Typing `A = 5` will result in a SYNTAX ERROR.*

### 4. Immediate Evaluation & Printing
If you type a raw mathematical expression or a variable name, A-BASIC will immediately evaluate it and print the result.
```basic
> A
5
> A + 5
10
> 12 * 12
144
```

### 5. `PRINT` Command
The `PRINT` command handles two distinct behaviors:
1. **Raw String Echo:** If the first character is a double quote (`"`), it prints exactly what is inside the quotes.
2. **Evaluation:** If it is *not* a quote, it assumes you are typing a mathematical expression or a variable and evaluates it.
```basic
> PRINT "HELLO WORLD"
HELLO WORLD
> LET A = 10
> PRINT A * 5
50
```
*(Note: In V0.8, you cannot mix strings and variables on the same `PRINT` line yet).*

### 6. `CLS` Command
Clears the screen (fills Video RAM with spaces) and resets the cursor to the top-left corner.
```basic
> CLS
```

### 7. Program Memory (Line Numbers)
In V0.4, A-BASIC introduces programmable memory! If you prefix any command with a numerical digit, A-BASIC will not execute it immediately. Instead, it will store the command in the Fixed RAM Program Buffer (starting at `0x3000`).

```basic
> 10 LET A = 5
> 20 LET B = A * 2
> 30 PRINT B
```
*(Note for V0.4: Lines are appended to memory exactly as they are typed. Out-of-order line insertion or replacing existing lines is not yet supported. Please type programs sequentially!).*

### 8. `LIST` Command
The `LIST` command prints the current program stored in memory to the screen.
```basic
> LIST
10 LET A = 5
20 LET B = A * 2
30 PRINT B
```

### 9. `RUN` Command
The `RUN` command sequentially executes the stored program from the beginning.
```basic
> RUN
```

### 10. `GOTO` Command
The `GOTO` command instantly jumps the program execution to the specified line number. If the line does not exist, the program halts and throws a `LINE ERROR`.
```basic
> 10 LET A = 5
> 20 GOTO 40
> 30 LET A = 100
> 40 PRINT A
> RUN
5
```

### 11. `INPUT` Command
The `INPUT` command halts execution and prompts the user (with `? `) to type a numerical value. Once the user types a number and presses ENTER, the value is stored in the specified variable and the program resumes.
```basic
> 10 INPUT X
> 20 PRINT X * 2
> RUN
? 50
100
```

### 12. Conditional Execution (`IF ... THEN`)
A-BASIC supports `IF` statements to control program flow based on conditions. The syntax strictly requires the `THEN` keyword.
```basic
> 10 LET A = 5
> 20 IF A = 5 THEN PRINT "FIVE"
> 30 IF A < 10 THEN LET A = A + 1
> 40 IF A > 5 THEN GOTO 20
```

Supported comparison operators for V0.8:
- `=` (Equal)
- `<` (Less than)
- `>` (Greater than)

Both the left and right sides of the comparison can be complex mathematical expressions!
```basic
> IF A * 2 > B + 5 THEN PRINT "YES"
```

### 13. Mathematical Operations
A-BASIC supports full 16-bit signed integer math (`-32768` to `32767`).
Supported operators:
- `+` (Addition)
- `-` (Subtraction)
- `*` (Multiplication)
- `/` (Integer Division)

#### Left-to-Right Evaluation
Expressions can be chained infinitely. However, **A-BASIC does not support operator precedence (BODMAS/PEMDAS)**. Expressions are strictly evaluated left-to-right as they are parsed.
```basic
> 5 + 5 * 2
20
```
*(In modern math, this would be 15. In A-BASIC, 5+5 is calculated first (10), then multiplied by 2).*

#### Space Agnosticism
Spaces between numbers, variables, and operators are safely ignored.
```basic
> LET A=5
> LET A = 5
> LET A  =  5
```

## Error Handling & Hardware Integration

A-BASIC utilizes the IBN-5100-A's memory-mapped motherboard buzzer (`IO_SPEAKER` at `0x100C`). Whenever an error is encountered, the OS triggers a harsh 800Hz square-wave beep and prints one of the following errors:

*   **`SYNTAX ERROR`**: Triggered by unrecognized commands, malformed math strings, or invalid assignment targets (e.g., `LET 5 = A`).
*   **`DIV BY ZERO`**: Triggered when attempting to divide by `0` or a variable that evaluates to `0`.
*   **`OVERFLOW ERROR`**: Triggered when an addition or subtraction operation exceeds the bounds of a signed 16-bit integer (overflows past `32767` or underflows past `-32768`). The OS manually calculates the overflow flag using De Morgan's laws.
*   **`ARRAY INDEX ERROR`**: Triggered when accessing an array element with an index greater than or equal to the array's declared size.
*   **`EMPTY`**: Triggered when trying to `CSAVE` an empty program or `CLOAD` from a blank tape.
*   **Backspace Boundary**: Triggered if the user attempts to backspace past the `> ` prompt.

## Technical Notes
A-BASIC's parser relies entirely on custom assembly routines (`ATOI` and `ITOA`) to convert ASCII strings to 16-bit integers and vice-versa. Because the custom IBN-5100-A CPU lacks a `Jump If Overflow` (JO) flag instruction or 16-bit memory indirect addressing, the OS works around these hardware limitations using complex bitwise logic (XOR/OR) and high-byte/low-byte shifting logic during evaluation.

## Changelog

### V0.8.1 (Current)
- **Added `RND` function** for random number generation
- **LFSR-based RNG**: 16-bit Fibonacci LFSR with taps at bits 14, 13, 11
- **Random seed storage**: Memory addresses `0x2BFE-0x2BFF`, initialized to `0xDEAD`
- **Period of 65,535 values** before repeating
- **Deterministic behavior** for debugging and reproducible games
- **Function parser extension**: ATOI now detects and handles `RND()` syntax
- *Note: RND(N) with modulus argument scheduled for V0.8.2*

### V0.8
- **Added `CSAVE` command** for saving programs to magnetic tape
- **Added `CLOAD` command** for loading programs from magnetic tape
- **Tape controller hardware** mapped to I/O addresses `0x1010-0x1013`
- **Simulated tape operations**: motor control, rewind, read/write with realistic delays
- **Program length prefix** stored as 2-byte header for reliable loading
- **"EMPTY" error message** for blank program/tape conditions
- **Enhanced command parser** to distinguish CLS from CSAVE/CLOAD

### V0.7
- **Added `DIM` command** for declaring arrays with syntax `DIM X(size)`
- **Added array access syntax** `X(index)` in expressions
- **Added bounds checking** for array access with `ARRAY INDEX ERROR`
- **Expanded memory map**: Arrays use metadata at `0x2B34-0x2B9B` and data pool at `0x2C00+`
- **Added `SKIP_DIGITS` helper subroutine** for parsing
- **Enhanced `ATOI`** to detect and parse array access patterns
- **New error type**: `ARRAY INDEX ERROR` with hardware buzzer feedback

### V0.6
- Added `IF...THEN` conditional statements with `=`, `<`, `>` operators
- Manual overflow detection using XOR/OR logic
- Hardware buzzer integration for error feedback

### V0.5
- Added `INPUT` command for user interaction
- Enhanced program storage with line numbers

### V0.4
- Introduced `LIST` and `RUN` commands
- Added program memory storage starting at `0x3000`
- Implemented `GOTO` for program flow control

### V0.3
- Added `CLS` command for screen clearing
- Improved string handling in `PRINT`

### V0.2
- Basic `PRINT` command with string and expression support
- `LET` command for variable assignment

### V0.1
- Initial release with 26 variables (A-Z)
- Left-to-right math evaluation
- Basic `ATOI`/`ITOA` conversion routines
