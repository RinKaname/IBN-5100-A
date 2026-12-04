use bitflags::bitflags;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct StatusFlags: u8 {
        const ZERO     = 0b0000_0001; // Z Flag: Result is zero
        const CARRY    = 0b0000_0010; // C Flag: Arithmetic carry/borrow or shift-out
        const SIGN     = 0b0000_0100; // S Flag: Result is negative (MSB = 1)
        const OVERFLOW = 0b0000_1000; // O Flag: Signed arithmetic overflow or div-by-zero
    }
}

pub fn update_flags(result: u16) -> StatusFlags {
    let mut flags = StatusFlags::empty();
    if result == 0 {
        flags.insert(StatusFlags::ZERO);
    }
    if (result & 0x8000) != 0 {
        flags.insert(StatusFlags::SIGN);
    }
    flags
}

pub fn add(a: u16, b: u16) -> (u16, StatusFlags) {
    let (res, carry) = a.overflowing_add(b);
    let mut flags = update_flags(res);
    if carry {
        flags.insert(StatusFlags::CARRY);
    }
    // Signed overflow occurs if input signs match, but result sign differs
    if ((a ^ res) & (b ^ res) & 0x8000) != 0 {
        flags.insert(StatusFlags::OVERFLOW);
    }
    (res, flags)
}

pub fn sub(a: u16, b: u16) -> (u16, StatusFlags) {
    let (res, borrow) = a.overflowing_sub(b);
    let mut flags = update_flags(res);
    if borrow {
        flags.insert(StatusFlags::CARRY);
    }
    // Signed overflow occurs if input signs differ, and result sign differs from a
    if ((a ^ b) & (a ^ res) & 0x8000) != 0 {
        flags.insert(StatusFlags::OVERFLOW);
    }
    (res, flags)
}

pub fn and(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a & b;
    (res, update_flags(res))
}

pub fn or(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a | b;
    (res, update_flags(res))
}

pub fn xor(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a ^ b;
    (res, update_flags(res))
}

pub fn not(a: u16) -> (u16, StatusFlags) {
    let res = !a;
    (res, update_flags(res))
}

pub fn shl(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a.wrapping_shl(b as u32);
    let mut flags = update_flags(res);
    if b > 0 && b <= 16 {
        let carry_bit = (a >> (16 - b)) & 1;
        if carry_bit == 1 {
            flags.insert(StatusFlags::CARRY);
        }
    }
    (res, flags)
}

pub fn shr(a: u16, b: u16) -> (u16, StatusFlags) {
    let res = a.wrapping_shr(b as u32);
    let mut flags = update_flags(res);
    if b > 0 && b <= 16 {
        let carry_bit = (a >> (b - 1)) & 1;
        if carry_bit == 1 {
            flags.insert(StatusFlags::CARRY);
        }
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
    if overflow {
        flags.insert(StatusFlags::OVERFLOW);
    }
    (res, flags)
}

pub fn div(a: u16, b: u16) -> (u16, StatusFlags) {
    if b == 0 {
        return (0, StatusFlags::OVERFLOW | StatusFlags::ZERO);
    }
    let res = a.wrapping_div(b);
    (res, update_flags(res))
}

pub fn idiv(a: u16, b: u16) -> (u16, StatusFlags) {
    if b == 0 {
        return (0, StatusFlags::OVERFLOW | StatusFlags::ZERO);
    }
    let (res, overflow) = (a as i16).overflowing_div(b as i16);
    let res_u16 = res as u16;
    let mut flags = update_flags(res_u16);
    if overflow {
        flags.insert(StatusFlags::OVERFLOW);
    }
    (res_u16, flags)
}

pub fn rem(a: u16, b: u16) -> (u16, StatusFlags) {
    if b == 0 {
        return (0, StatusFlags::OVERFLOW | StatusFlags::ZERO);
    }
    let res = a.wrapping_rem(b);
    (res, update_flags(res))
}

pub fn irem(a: u16, b: u16) -> (u16, StatusFlags) {
    if b == 0 {
        return (0, StatusFlags::OVERFLOW | StatusFlags::ZERO);
    }
    let (res, overflow) = (a as i16).overflowing_rem(b as i16);
    let res_u16 = res as u16;
    let mut flags = update_flags(res_u16);
    if overflow {
        flags.insert(StatusFlags::OVERFLOW);
    }
    (res_u16, flags)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_and_and_not() {
        let (res, flags) = and(0b1100_1010, 0b1010_1100);
        assert_eq!(res, 0b1000_1000);
        assert_eq!(flags, StatusFlags::empty());

        let (res, flags) = and(0x00FF, 0xFF00);
        assert_eq!(res, 0);
        assert!(flags.contains(StatusFlags::ZERO));

        let (res, flags) = not(0x0000);
        assert_eq!(res, 0xFFFF);
        assert!(flags.contains(StatusFlags::SIGN));
    }

    #[test]
    fn test_idiv_and_irem() {
        // -10 / 2 = -5
        let (res, flags) = idiv((-10i16) as u16, 2);
        assert_eq!(res as i16, -5);
        assert!(flags.contains(StatusFlags::SIGN));
        assert!(!flags.contains(StatusFlags::OVERFLOW));

        // -10 % 3 = -1
        let (res, flags) = irem((-10i16) as u16, 3);
        assert_eq!(res as i16, -1);
        assert!(flags.contains(StatusFlags::SIGN));

        // Division by zero
        let (res, flags) = idiv(10, 0);
        assert_eq!(res, 0);
        assert!(flags.contains(StatusFlags::OVERFLOW | StatusFlags::ZERO));

        // i16::MIN / -1 overflows
        let (res, flags) = idiv(i16::MIN as u16, (-1i16) as u16);
        assert_eq!(res, i16::MIN as u16);
        assert!(flags.contains(StatusFlags::OVERFLOW));
    }

    #[test]
    fn test_unsigned_rem() {
        let (res, flags) = rem(10, 3);
        assert_eq!(res, 1);
        assert_eq!(flags, StatusFlags::empty());

        let (res, flags) = rem(10, 0);
        assert_eq!(res, 0);
        assert!(flags.contains(StatusFlags::OVERFLOW | StatusFlags::ZERO));
    }
}
