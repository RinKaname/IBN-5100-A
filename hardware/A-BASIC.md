# A-BASIC (Amadeus BASIC) V0.6

A-BASIC is the primary, interactive operating system shell for the **IBN-5100-A** (Amadeus) Fantasy PC. It is written entirely in the custom 16-bit RISC assembly language of the host hardware and runs directly on the bare metal.

Instead of dropping the user into a traditional DOS-style command prompt (`C:\>`), the IBN-5100-A bootloader immediately initializes the A-BASIC interpreter environment, historically inspired by early microcomputers (like Dartmouth BASIC and early MS BASIC).

## Features

### 1. Variables
A-BASIC provides **26 single-letter variables** (`A` through `Z`).
- All variables are 16-bit signed integers.
- Variables are zero-initialized on boot.
- They are stored sequentially in Fixed RAM starting at `0x2B00`.

### 2. Assignment (`LET`)
You can assign values to variables using the `LET` keyword.
```basic
> LET A = 5
> LET X = 1000
> LET B = A + X
```
*Note: The `LET` keyword is strictly required for assignment. Typing `A = 5` will result in a SYNTAX ERROR.*

### 3. Immediate Evaluation & Printing
If you type a raw mathematical expression or a variable name, A-BASIC will immediately evaluate it and print the result.
```basic
> A
5
> A + 5
10
> 12 * 12
144
```

### 4. `PRINT` Command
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
*(Note: In V0.5, you cannot mix strings and variables on the same `PRINT` line yet).*

### 5. `CLS` Command
Clears the screen (fills Video RAM with spaces) and resets the cursor to the top-left corner.
```basic
> CLS
```

### 6. Program Memory (Line Numbers)
In V0.4, A-BASIC introduces programmable memory! If you prefix any command with a numerical digit, A-BASIC will not execute it immediately. Instead, it will store the command in the Fixed RAM Program Buffer (starting at `0x3000`).

```basic
> 10 LET A = 5
> 20 LET B = A * 2
> 30 PRINT B
```
*(Note for V0.4: Lines are appended to memory exactly as they are typed. Out-of-order line insertion or replacing existing lines is not yet supported. Please type programs sequentially!).*

### 7. `LIST` Command
The `LIST` command prints the current program stored in memory to the screen.
```basic
> LIST
10 LET A = 5
20 LET B = A * 2
30 PRINT B
```

### 8. `RUN` Command
The `RUN` command sequentially executes the stored program from the beginning.
```basic
> RUN
```

### 9. `GOTO` Command
The `GOTO` command instantly jumps the program execution to the specified line number. If the line does not exist, the program halts and throws a `LINE ERROR`.
```basic
> 10 LET A = 5
> 20 GOTO 40
> 30 LET A = 100
> 40 PRINT A
> RUN
5
```

### 10. `INPUT` Command
The `INPUT` command halts execution and prompts the user (with `? `) to type a numerical value. Once the user types a number and presses ENTER, the value is stored in the specified variable and the program resumes.
```basic
> 10 INPUT X
> 20 PRINT X * 2
> RUN
? 50
100
```

### 11. Conditional Execution (`IF ... THEN`)
A-BASIC supports `IF` statements to control program flow based on conditions. The syntax strictly requires the `THEN` keyword.
```basic
> 10 LET A = 5
> 20 IF A = 5 THEN PRINT "FIVE"
> 30 IF A < 10 THEN LET A = A + 1
> 40 IF A > 5 THEN GOTO 20
```

Supported comparison operators for V0.6:
- `=` (Equal)
- `<` (Less than)
- `>` (Greater than)

Both the left and right sides of the comparison can be complex mathematical expressions!
```basic
> IF A * 2 > B + 5 THEN PRINT "YES"
```

### 12. Mathematical Operations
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
*   **Backspace Boundary**: Triggered if the user attempts to backspace past the `> ` prompt.

## Technical Notes
A-BASIC's parser relies entirely on custom assembly routines (`ATOI` and `ITOA`) to convert ASCII strings to 16-bit integers and vice-versa. Because the custom IBN-5100-A CPU lacks a `Jump If Overflow` (JO) flag instruction or 16-bit memory indirect addressing, the OS works around these hardware limitations using complex bitwise logic (XOR/OR) and high-byte/low-byte shifting logic during evaluation.
