use crate::assembler::assemble;
use crate::bus::{BANK_SIZE, EXEC_ROM_SIZE, IO_BUZZER_CTRL};
use crate::motherboard::Motherboard;

const BIOS_SRC: &str = include_str!("../bios.asm");
const ABASIC_SRC: &str = include_str!("../amadeus_os.asm");

fn boot_amadeus() -> Motherboard {
    let bios_bin = assemble(BIOS_SRC).expect("bios.asm failed to assemble");
    let abasic_bin = assemble(ABASIC_SRC).expect("amadeus_os.asm failed to assemble");

    assert!(
        bios_bin.len() <= EXEC_ROM_SIZE,
        "BIOS too large: {} > {}",
        bios_bin.len(),
        EXEC_ROM_SIZE
    );
    assert!(
        abasic_bin.len() <= BANK_SIZE,
        "A-BASIC ROM too large: {} > {}",
        abasic_bin.len(),
        BANK_SIZE
    );

    let mut mb = Motherboard::new();
    mb.bus.load_executive_rom(&bios_bin).unwrap();
    mb.bus.load_rom_bank(0, &abasic_bin).unwrap();

    run_steps(&mut mb, 20_000);
    mb
}

fn run_steps(mb: &mut Motherboard, steps: usize) {
    for _ in 0..steps {
        if mb.cpu.is_halted {
            break;
        }
        mb.step();
    }
}

fn type_line(mb: &mut Motherboard, line: &str) {
    for &b in line.as_bytes() {
        mb.bus.poll_keyboard(b);
        run_steps(mb, 200);
    }
    mb.bus.poll_keyboard(b'\n');
    run_steps(mb, 60_000);
}

fn screen_rows(mb: &Motherboard) -> Vec<String> {
    (0..16)
        .map(|row| {
            let start = row * 64;
            let slice = &mb.bus.vram[start..start + 64];
            let s: String = slice
                .iter()
                .map(|&b| if (32..=126).contains(&b) { b as char } else { ' ' })
                .collect();
            s.trim_end().to_string()
        })
        .collect()
}

fn screen_text(mb: &Motherboard) -> String {
    screen_rows(mb).join("\n")
}

#[test]
fn test_os_boot_math_errors_and_variables() {
    let mut mb = boot_amadeus();
    let rows = screen_rows(&mb);
    assert_eq!(rows[0], "IBN-5100-A AMADEUS A-BASIC V1.0");
    assert_eq!(rows[1], ">");

    type_line(&mut mb, "LET A = 10");
    type_line(&mut mb, "PRINT A * 5");
    type_line(&mut mb, "PRINT -10 / 2");
    type_line(&mut mb, "PRINT 5 / 0");
    type_line(&mut mb, "PRINT 32767 + 1");
    type_line(&mut mb, "PRINT \"HELLO WORLD\"");

    let text = screen_text(&mb);
    assert!(text.contains("\n50\n"), "Expected 50 in:\n{}", text);
    assert!(text.contains("\n-5\n"), "Expected -5 in:\n{}", text);
    assert!(text.contains("DIV BY ZERO"), "Expected DIV BY ZERO in:\n{}", text);
    assert!(text.contains("OVERFLOW ERROR"), "Expected OVERFLOW ERROR in:\n{}", text);
    assert!(text.contains("HELLO WORLD"), "Expected HELLO WORLD in:\n{}", text);
}

#[test]
fn test_os_arrays_dim_let_and_bounds_check() {
    let mut mb = boot_amadeus();

    type_line(&mut mb, "DIM A(5)");
    type_line(&mut mb, "LET I = 2");
    type_line(&mut mb, "LET A(I) = 99");
    type_line(&mut mb, "PRINT A(1 + 1)");
    type_line(&mut mb, "PRINT A(5)");

    let text = screen_text(&mb);
    assert!(text.contains("\n99\n"), "Expected 99 in:\n{}", text);
    assert!(
        text.contains("ARRAY INDEX ERROR"),
        "Expected ARRAY INDEX ERROR in:\n{}",
        text
    );
}

#[test]
fn test_os_if_extended_ops_program_loop_and_goto() {
    let mut mb = boot_amadeus();

    type_line(&mut mb, "IF -5 < 0 THEN PRINT \"LT OK\"");
    type_line(&mut mb, "IF 5 < 0 THEN PRINT \"LT BAD\"");
    type_line(&mut mb, "IF 5 <= 5 THEN PRINT \"LE OK\"");
    type_line(&mut mb, "IF 5 >= 5 THEN PRINT \"GE OK\"");
    type_line(&mut mb, "IF 5 <> 3 THEN PRINT \"NE OK\"");

    let if_text = screen_text(&mb);
    assert!(if_text.contains("\nLT OK\n"), "Missing LT OK:\n{}", if_text);
    assert!(!if_text.contains("\nLT BAD\n"), "Unexpected LT BAD:\n{}", if_text);
    assert!(if_text.contains("\nLE OK\n"), "Missing LE OK:\n{}", if_text);
    assert!(if_text.contains("\nGE OK\n"), "Missing GE OK:\n{}", if_text);
    assert!(if_text.contains("\nNE OK\n"), "Missing NE OK:\n{}", if_text);

    type_line(&mut mb, "10 LET A = 0");
    type_line(&mut mb, "20 LET A = A + 1");
    type_line(&mut mb, "30 PRINT A");
    type_line(&mut mb, "40 IF A < 3 THEN GOTO 20");
    type_line(&mut mb, "50 PRINT \"LOOP DONE\"");
    type_line(&mut mb, "RUN");

    let text = screen_text(&mb);
    assert!(text.contains("\n1\n2\n3\nLOOP DONE\n"), "Loop output wrong:\n{}", text);
}

#[test]
fn test_os_sorted_line_edit_replace_delete_and_tape() {
    let mut mb = boot_amadeus();

    // Insert out of order, replace line 20, delete line 30
    type_line(&mut mb, "30 PRINT \"DEL\"");
    type_line(&mut mb, "10 PRINT \"FIRST\"");
    type_line(&mut mb, "20 PRINT \"OLD\"");
    type_line(&mut mb, "20 PRINT \"SECOND\"");
    type_line(&mut mb, "30");
    type_line(&mut mb, "15 PRINT \"MID\"");
    type_line(&mut mb, "CLS");
    type_line(&mut mb, "LIST");
    type_line(&mut mb, "CSAVE");
    type_line(&mut mb, "NEW");
    type_line(&mut mb, "CLOAD");
    type_line(&mut mb, "RUN");

    let text = screen_text(&mb);
    assert!(
        text.contains("10 PRINT \"FIRST\"\n15 PRINT \"MID\"\n20 PRINT \"SECOND\"\n"),
        "Sorted LIST failed:\n{}",
        text
    );
    assert!(!text.contains("\nDEL\n"), "Deleted line still ran:\n{}", text);
    assert!(
        text.contains("\nFIRST\nMID\nSECOND\n"),
        "Sorted RUN after CSAVE/CLOAD failed:\n{}",
        text
    );
}

#[test]
fn test_os_for_next_nested_and_step() {
    let mut mb = boot_amadeus();

    type_line(&mut mb, "10 REM NESTED AND STEP FOR LOOPS");
    type_line(&mut mb, "20 LET S = 0");
    type_line(&mut mb, "30 FOR I = 1 TO 3");
    type_line(&mut mb, "40 FOR J = 1 TO 2");
    type_line(&mut mb, "50 LET S = S + 1");
    type_line(&mut mb, "60 NEXT J");
    type_line(&mut mb, "70 NEXT I");
    type_line(&mut mb, "80 PRINT \"SUM=\"; S");
    type_line(&mut mb, "90 FOR K = 6 TO 2 STEP -2");
    type_line(&mut mb, "100 PRINT K; \" \";");
    type_line(&mut mb, "110 NEXT K");
    type_line(&mut mb, "120 PRINT");
    type_line(&mut mb, "RUN");

    let text = screen_text(&mb);
    assert!(text.contains("\nSUM=6\n"), "Expected SUM=6:\n{}", text);
    assert!(text.contains("\n6 4 2\n"), "Expected countdown 6 4 2:\n{}", text);
}

#[test]
fn test_os_gosub_return_rem_and_end() {
    let mut mb = boot_amadeus();

    type_line(&mut mb, "10 REM SUBROUTINE TEST");
    type_line(&mut mb, "20 LET X = 5");
    type_line(&mut mb, "30 GOSUB 100");
    type_line(&mut mb, "40 PRINT \"AFTER=\"; X");
    type_line(&mut mb, "50 END");
    type_line(&mut mb, "60 PRINT \"NEVER\"");
    type_line(&mut mb, "100 LET X = X * 2");
    type_line(&mut mb, "110 GOSUB 200");
    type_line(&mut mb, "120 RETURN");
    type_line(&mut mb, "200 LET X = X + 1");
    type_line(&mut mb, "210 RETURN");
    type_line(&mut mb, "RUN");

    let text = screen_text(&mb);
    assert!(text.contains("\nAFTER=11\n"), "Expected AFTER=11:\n{}", text);
    assert!(!text.contains("\nNEVER\n"), "END did not stop execution:\n{}", text);
}

#[test]
fn test_os_game_commands_locate_inkey_wait_beep_and_mixed_print() {
    let mut mb = boot_amadeus();

    // Test mixed PRINT, LOCATE, BEEP, WAIT, and non-blocking INKEY
    type_line(&mut mb, "10 CLS");
    type_line(&mut mb, "20 LET S = 42");
    type_line(&mut mb, "30 LOCATE 10, 5");
    type_line(&mut mb, "40 PRINT \"@\";");
    type_line(&mut mb, "50 LOCATE 0, 0");
    type_line(&mut mb, "60 PRINT \"SCORE: \"; S");
    type_line(&mut mb, "70 BEEP 440");
    type_line(&mut mb, "80 WAIT 2");
    type_line(&mut mb, "90 LET K = INKEY");
    type_line(&mut mb, "100 IF K = 0 THEN GOTO 90");
    type_line(&mut mb, "110 LOCATE 0, 1");
    type_line(&mut mb, "120 PRINT \"KEY=\"; K");
    type_line(&mut mb, "130 END");

    let tick_before = ((mb.bus.read_byte(0x2820) as u16) << 8) | (mb.bus.read_byte(0x2821) as u16);

    // Type RUN, let it hit WAIT + INKEY loop, then press 'w' (ASCII 119)
    for &b in b"RUN\n" {
        mb.bus.poll_keyboard(b);
        run_steps(&mut mb, 200);
    }
    run_steps(&mut mb, 40_000);
    mb.bus.poll_keyboard(b'w');
    run_steps(&mut mb, 40_000);

    let tick_after = ((mb.bus.read_byte(0x2820) as u16) << 8) | (mb.bus.read_byte(0x2821) as u16);
    assert!(
        tick_after.wrapping_sub(tick_before) >= 2,
        "Expected timer to advance >= 2 ticks (before={}, after={})",
        tick_before,
        tick_after
    );

    // Check BEEP 440 wrote 440 (0x01B8) to IO_BUZZER_CTRL (0x100C..0x100D)
    let buzzer = ((mb.bus.read_byte(IO_BUZZER_CTRL) as u16) << 8)
        | (mb.bus.read_byte(IO_BUZZER_CTRL + 1) as u16);
    assert_eq!(buzzer, 440);

    // Check LOCATE 10, 5 + PRINT "@"; wrote '@' to exact VRAM cell (row 5, col 10)
    assert_eq!(mb.bus.vram[5 * 64 + 10], b'@');

    let rows = screen_rows(&mb);
    assert_eq!(rows[0], "SCORE: 42");
    assert_eq!(rows[1], "KEY=119");
}

#[test]
fn test_os_input_rnd_and_tape_csave_cload() {
    let mut mb = boot_amadeus();

    type_line(&mut mb, "LET R = RND(10)");
    type_line(&mut mb, "IF R < 10 THEN PRINT \"RND OK\"");

    type_line(&mut mb, "10 INPUT X");
    type_line(&mut mb, "20 PRINT X * 2");
    type_line(&mut mb, "CSAVE");
    type_line(&mut mb, "NEW");
    type_line(&mut mb, "CLOAD");
    type_line(&mut mb, "RUN");

    assert!(
        screen_text(&mb).contains("?"),
        "Expected INPUT prompt '? ':\n{}",
        screen_text(&mb)
    );
    type_line(&mut mb, "42");

    let text = screen_text(&mb);
    assert!(text.contains("RND OK"), "Missing RND OK:\n{}", text);
    assert!(text.contains("\n84\n"), "Expected 42*2=84 after CLOAD+INPUT:\n{}", text);
}

#[test]
fn test_os_cls_and_crt_scrolling() {
    let mut mb = boot_amadeus();
    type_line(&mut mb, "CLS");
    let rows = screen_rows(&mb);
    assert_eq!(rows[0], ">");

    for i in 1..=18 {
        type_line(&mut mb, &format!("PRINT {}", i * 100));
    }

    let text = screen_text(&mb);
    assert!(text.contains("1800"), "Expected last printed line 1800:\n{}", text);
    assert!(!text.contains("\n100\n"), "Expected early line 100 to have scrolled off:\n{}", text);
}

#[test]
fn test_os_tape_file_persistence_across_reboots() {
    let tape_file = std::env::temp_dir().join("ibn5100a_test_persist.tape");
    let _ = std::fs::remove_file(&tape_file);

    // Session 1: boot with blank tape file, write program, CSAVE (auto-flushes to disk on motor off)
    {
        let mut mb1 = boot_amadeus();
        assert_eq!(mb1.bus.attach_tape_path(&tape_file).unwrap(), false);
        type_line(&mut mb1, "20 PRINT \"WORLDLINE 1.048596\"");
        type_line(&mut mb1, "10 PRINT \"SAVED ON DISK\"");
        type_line(&mut mb1, "CSAVE");
        assert!(tape_file.exists(), "CSAVE did not flush tape file to disk");
    }

    // Session 2: cold boot a brand-new Motherboard with the same tape file, CLOAD and RUN
    {
        let mut mb2 = boot_amadeus();
        assert_eq!(mb2.bus.attach_tape_path(&tape_file).unwrap(), true);
        type_line(&mut mb2, "CLOAD");
        type_line(&mut mb2, "RUN");

        let text = screen_text(&mb2);
        assert!(
            text.contains("\nSAVED ON DISK\nWORLDLINE 1.048596\n"),
            "Tape persistence failed across cold reboot:\n{}",
            text
        );
    }

    let _ = std::fs::remove_file(&tape_file);
}

#[test]
fn test_os_hamurabi_game_loads_and_plays() {
    const HAMURABI_SRC: &str = include_str!("../games/hamurabi.bas");
    let mut mb = boot_amadeus();

    for line in HAMURABI_SRC.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            assert!(
                trimmed.len() <= 62,
                "Hamurabi line exceeds 62-char buffer: '{}'",
                trimmed
            );
            type_line(&mut mb, trimmed);
        }
    }

    // Save to tape, wipe memory, reload from tape, and play Year 1 -> Year 2
    type_line(&mut mb, "CSAVE");
    run_steps(&mut mb, 200_000);
    assert!(screen_text(&mb).contains("OK"), "CSAVE failed:\n{}", screen_text(&mb));

    type_line(&mut mb, "NEW");
    type_line(&mut mb, "CLOAD");
    run_steps(&mut mb, 200_000);
    assert!(screen_text(&mb).contains("OK"), "CLOAD failed:\n{}", screen_text(&mb));

    type_line(&mut mb, "RUN");
    let year1 = screen_text(&mb);
    assert!(
        year1.contains("=== HAMURABI: YEAR 1 OF 10 ==="),
        "Year 1 screen wrong:\n{}",
        year1
    );
    assert!(!year1.contains("ERROR"), "Error on Year 1:\n{}", year1);

    // Year 1 decisions: buy 0, sell 0, feed 2000, plant 800
    type_line(&mut mb, "0");
    type_line(&mut mb, "0");
    type_line(&mut mb, "2000");
    type_line(&mut mb, "800");

    let year2 = screen_text(&mb);
    assert!(
        year2.contains("=== HAMURABI: YEAR 2 OF 10 ==="),
        "Did not reach Year 2:\n{}",
        year2
    );
    assert!(!year2.contains("ERROR"), "Error advancing to Year 2:\n{}", year2);
}

#[test]
fn test_bank1_bios_menu_and_snake_cartridge() {
    const SNAKE_SRC: &str = include_str!("../games/snake.asm");
    let bios_bin = assemble(BIOS_SRC).expect("bios.asm failed");
    let abasic_bin = assemble(ABASIC_SRC).expect("amadeus_os.asm failed");
    let snake_bin = assemble(SNAKE_SRC).expect("snake.asm failed");
    assert!(snake_bin.len() <= BANK_SIZE);

    let mut mb = Motherboard::new();
    mb.bus.load_executive_rom(&bios_bin).unwrap();
    mb.bus.load_rom_bank(0, &abasic_bin).unwrap();
    mb.bus.load_rom_bank(1, &snake_bin).unwrap();

    // Boot should display Dual-ROS menu when Bank 1 is present
    run_steps(&mut mb, 20_000);
    let menu = screen_text(&mb);
    assert!(menu.contains("[1] BANK 0 : A-BASIC V1.0"), "Missing BIOS menu:\n{}", menu);
    assert!(menu.contains("[2] BANK 1 : PLUG-IN ROM / CARTRIDGE"), "Missing Bank 1 option:\n{}", menu);

    // Press '2' to launch Bank 1 Snake cartridge
    mb.bus.poll_keyboard(b'2');
    run_steps(&mut mb, 6_000);

    let snake_screen = screen_text(&mb);
    assert!(snake_screen.contains("IBN-5100-A SNAKE   SCORE:0000"), "Snake HUD missing:\n{}", snake_screen);
    assert!(snake_screen.contains('@'), "Snake head '@' missing:\n{}", snake_screen);
    assert!(snake_screen.contains('*'), "Snake food '*' missing:\n{}", snake_screen);

    // Advance enough cycles for the snake to step right from col 32 -> col 33+
    assert_eq!(mb.bus.vram[8 * 64 + 32], b'@');
    run_steps(&mut mb, 35_000);
    assert_eq!(mb.bus.vram[8 * 64 + 32], b'O'); // Old head became body
    assert!(
        mb.bus.vram[8 * 64 + 33] == b'@' || mb.bus.vram[8 * 64 + 34] == b'@',
        "Snake did not advance right:\n{}",
        screen_text(&mb)
    );

    // Press 'q' to return to BIOS boot menu
    mb.bus.poll_keyboard(b'q');
    run_steps(&mut mb, 25_000);
    assert!(
        screen_text(&mb).contains("SELECT ROM BANK TO BOOT:"),
        "Pressing Q in Snake did not return to BIOS menu:\n{}",
        screen_text(&mb)
    );
}

#[test]
fn test_bank1_hex_monitor_dump_write_and_switch_to_basic() {
    const MONITOR_SRC: &str = include_str!("../monitor.asm");
    let bios_bin = assemble(BIOS_SRC).expect("bios.asm failed");
    let abasic_bin = assemble(ABASIC_SRC).expect("amadeus_os.asm failed");
    let monitor_bin = assemble(MONITOR_SRC).expect("monitor.asm failed");
    assert!(monitor_bin.len() <= BANK_SIZE);

    let mut mb = Motherboard::new();
    mb.bus.load_executive_rom(&bios_bin).unwrap();
    mb.bus.load_rom_bank(0, &abasic_bin).unwrap();
    mb.bus.load_rom_bank(1, &monitor_bin).unwrap();

    // Boot menu -> select Bank 1 Monitor
    run_steps(&mut mb, 20_000);
    mb.bus.poll_keyboard(b'2');
    run_steps(&mut mb, 20_000);
    assert!(
        screen_text(&mb).contains("IBN-5100-A MACHINE MONITOR V1.0"),
        "Monitor did not boot:\n{}",
        screen_text(&mb)
    );

    // Write 0xAB to 0x2850, dump 0x2850, verify hex output
    type_line(&mut mb, "W 2850 AB");
    type_line(&mut mb, "D 2850");
    let mon_out = screen_text(&mb);
    assert!(mon_out.contains("2850: AB"), "Monitor dump missing 2850: AB:\n{}", mon_out);
    assert_eq!(mb.bus.peek_byte(0x2850), 0xAB);

    // Type 'B' to switch to Bank 0 A-BASIC
    type_line(&mut mb, "B");
    assert!(
        screen_text(&mb).contains("IBN-5100-A AMADEUS A-BASIC V1.0"),
        "Monitor 'B' did not launch A-BASIC:\n{}",
        screen_text(&mb)
    );
}

#[test]
fn test_bank1_founder_cartridge_full_flow() {
    const FOUNDER_SRC: &str = include_str!("../games/founder.asm");
    let bios_bin = assemble(BIOS_SRC).expect("bios.asm failed");
    let abasic_bin = assemble(ABASIC_SRC).expect("amadeus_os.asm failed");
    let founder_bin = assemble(FOUNDER_SRC).expect("founder.asm failed");
    assert!(founder_bin.len() <= BANK_SIZE);

    let mut mb = Motherboard::new();
    mb.bus.load_executive_rom(&bios_bin).unwrap();
    mb.bus.load_rom_bank(0, &abasic_bin).unwrap();
    mb.bus.load_rom_bank(1, &founder_bin).unwrap();

    // Boot menu -> press '2' for Bank 1 Founder cartridge
    run_steps(&mut mb, 20_000);
    mb.bus.poll_keyboard(b'2');
    run_steps(&mut mb, 20_000);
    assert!(
        screen_text(&mb).contains("AMADEUS FOUNDER"),
        "Founder title screen missing:\n{}",
        screen_text(&mb)
    );

    // Press 'z' to start -> select Sector 1 (AI) -> select Niche 2 (MED-TECH)
    mb.bus.poll_keyboard(b'z');
    run_steps(&mut mb, 15_000);
    assert!(screen_text(&mb).contains("SELECT CORE SECTOR:"));

    mb.bus.poll_keyboard(b's'); // Move to AI
    run_steps(&mut mb, 15_000);
    mb.bus.poll_keyboard(b'z'); // Confirm AI
    run_steps(&mut mb, 15_000);
    assert!(screen_text(&mb).contains("SELECT TARGET NICHE:"));

    mb.bus.poll_keyboard(b's'); // FIN-TECH
    run_steps(&mut mb, 15_000);
    mb.bus.poll_keyboard(b's'); // MED-TECH
    run_steps(&mut mb, 15_000);
    mb.bus.poll_keyboard(b'z'); // Confirm MED-TECH
    run_steps(&mut mb, 20_000);

    let dash = screen_text(&mb);
    assert!(dash.contains("MED-TECH AI"), "Expected MED-TECH AI header:\n{}", dash);
    assert!(dash.contains("CASH:$50K"), "Expected $50K cash:\n{}", dash);
    assert!(dash.contains("AP:3/3"), "Expected AP:3/3:\n{}", dash);

    // Action 0 (BUILD MVP, 1 AP): users 0 -> 10, AP 3 -> 2
    mb.bus.poll_keyboard(b'z');
    run_steps(&mut mb, 20_000);
    let after_build = screen_text(&mb);
    assert!(after_build.contains("USR:10"), "Expected USR:10 after BUILD:\n{}", after_build);
    assert!(after_build.contains("AP:2/3"), "Expected AP:2/3:\n{}", after_build);

    // Action 1 (MARKETING, 1 AP): moves down, executes -> cash drops, users jump > 100
    mb.bus.poll_keyboard(b's');
    run_steps(&mut mb, 15_000);
    mb.bus.poll_keyboard(b'z');
    run_steps(&mut mb, 20_000);
    let users_after_ads = ((mb.bus.peek_byte(0x300C) as u16) << 8) | (mb.bus.peek_byte(0x300D) as u16);
    assert!(users_after_ads > 100, "Expected >100 users after marketing, got {}", users_after_ads);

    // Action 2 (SALES PUSH, 1 AP): 3rd AP -> generates MRR & advances to Month 2!
    mb.bus.poll_keyboard(b's');
    run_steps(&mut mb, 15_000);
    mb.bus.poll_keyboard(b'z');
    run_steps(&mut mb, 25_000);
    let mo2 = screen_text(&mb);
    assert!(mo2.contains("MO:2"), "Expected Month 2 after spending 3 AP:\n{}", mo2);

    // Move to Action 5 (PITCH VC, 3 AP) and accept term sheet -> cash increases, equity dilutes!
    let cash_before_vc = ((mb.bus.peek_byte(0x3008) as u16) << 8) | (mb.bus.peek_byte(0x3009) as u16);
    for _ in 0..3 {
        mb.bus.poll_keyboard(b's');
        run_steps(&mut mb, 12_000);
    }
    mb.bus.poll_keyboard(b'z');
    run_steps(&mut mb, 20_000);
    assert!(
        screen_text(&mb).contains("VC TERM SHEET OFFER"),
        "Pitch VC screen missing:\n{}",
        screen_text(&mb)
    );

    mb.bus.poll_keyboard(b'z'); // Accept deal
    run_steps(&mut mb, 25_000);
    let cash_after_vc = ((mb.bus.peek_byte(0x3008) as u16) << 8) | (mb.bus.peek_byte(0x3009) as u16);
    let eq_after_vc = ((mb.bus.peek_byte(0x3010) as u16) << 8) | (mb.bus.peek_byte(0x3011) as u16);
    assert!(cash_after_vc > cash_before_vc, "VC cash not added ({} -> {})", cash_before_vc, cash_after_vc);
    assert!(eq_after_vc < 1000, "Equity not diluted ({})", eq_after_vc);

    // Press 'q' to return to BIOS boot menu
    mb.bus.poll_keyboard(b'q');
    run_steps(&mut mb, 25_000);
    assert!(screen_text(&mb).contains("SELECT ROM BANK TO BOOT:"));
}
