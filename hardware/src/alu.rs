use bitflags::bitflags;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct StatusFlags: u8 {
        const ZERO     = 0b0000_0001; // Z Flag: Result is zero
        const CARRY    = 0b0000_0010; // C Flag: Arithmetic carry/borrow
        const SIGN     = 0b0000_0100; // S Flag: Result is negative
        const OVERFLOW = 0b0000_1000; // O Flag: Arithmetic overflow
    }
}

pub fn update_flags(result: u16) -> StatusFlags {
    let mut flags = StatusFlags::empty();
    if result == 0 { flags.insert(StatusFlags::ZERO); }
    if (result & 0x8000) != 0 { flags.insert(StatusFlags::SIGN); }
    flags
}

pub fn add(a: u16, b: u16) -> (u16, StatusFlags) {
    let (res, carry) = a.overflowing_add(b);
    let mut flags = update_flags(res);
    if carry { flags.insert(StatusFlags::CARRY); }
    // Overflow occurs if signs of inputs match, but sign of result is different
    if ((a ^ res) & (b ^ res) & 0x8000) != 0 {
        flags.insert(StatusFlags::OVERFLOW);
    }
    (res, flags)
}

pub fn sub(a: u16, b: u16) -> (u16, StatusFlags) {
    let (res, borrow) = a.overflowing_sub(b);
    let mut flags = update_flags(res);
    if borrow { flags.insert(StatusFlags::CARRY); }
    // Overflow occurs if signs of inputs differ, and sign of result differs from a
    if ((a ^ b) & (a ^ res) & 0x8000) != 0 {
        flags.insert(StatusFlags::OVERFLOW);
    }
    (res, flags)
}

pub fn or(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a | b;
    (res, update_flags(res))
}

pub fn xor(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a ^ b;
    (res, update_flags(res))
}

pub fn shl(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a.wrapping_shl(b as u32);
    let mut flags = update_flags(res);
    if b > 0 {
        let carry_bit = (a >> (16 - b)) & 1;
        if carry_bit == 1 { flags.insert(StatusFlags::CARRY); }
    }
    (res, flags)
}

pub fn shr(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a.wrapping_shr(b as u32);
    let mut flags = update_flags(res);
    if b > 0 {
        let carry_bit = (a >> (b - 1)) & 1;
        if carry_bit == 1 { flags.insert(StatusFlags::CARRY); }
    }
    (res, flags)
}

pub fn cmp(a: u16, b: u16) -> StatusFlags {
    let (_, flags) = sub(a, b);
    flags
}

pub fn mul(a: u16, b: u16) -> (u16, StatusFlags) {
    let (res, overflow) = a.overflowing_mul(b);
    let mut flags = update_flags(res);
    if overflow { flags.insert(StatusFlags::OVERFLOW); }
    (res, flags)
}

pub fn div(a: u16, b: u16) -> (u16, StatusFlags) {
    if b == 0 {
        // Division by zero - hardware specific behavior (we return 0 and set Overflow/Zero)
        let mut flags = StatusFlags::empty();
        flags.insert(StatusFlags::OVERFLOW | StatusFlags::ZERO);
        return (0, flags);
    }
    let res = a.wrapping_div(b);
    (res, update_flags(res))
}
