#!/bin/bash
cargo run --bin hardware os.bin > emulator_out.txt 2>&1 &
PID=$!
sleep 2

xdotool type 'IF 1 = 1 THEN PRINT "EQ TRUE"'
xdotool key Return
sleep 0.2
xdotool type 'IF 1 = 2 THEN PRINT "EQ FALSE"'
xdotool key Return
sleep 0.2
xdotool type 'IF -5 < 0 THEN PRINT "LT TRUE"'
xdotool key Return
sleep 0.2
xdotool type 'IF 5 < 0 THEN PRINT "LT FALSE"'
xdotool key Return
sleep 0.2
xdotool type 'IF 10 > 5 THEN PRINT "GT TRUE"'
xdotool key Return
sleep 0.2
xdotool type 'IF 5 > 10 THEN PRINT "GT FALSE"'
xdotool key Return
sleep 0.2

xdotool type '10 LET A = 0'
xdotool key Return
sleep 0.2
xdotool type '20 LET A = A + 1'
xdotool key Return
sleep 0.2
xdotool type '30 PRINT A'
xdotool key Return
sleep 0.2
xdotool type '40 IF A < 3 THEN GOTO 20'
xdotool key Return
sleep 0.2
xdotool type '50 PRINT "DONE"'
xdotool key Return
sleep 0.2
xdotool type 'RUN'
xdotool key Return
sleep 5

kill $PID 2>/dev/null || true
