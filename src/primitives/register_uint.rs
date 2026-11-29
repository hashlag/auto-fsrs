use std::ops::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, Shl, ShlAssign, Shr, ShrAssign, Sub,
};

pub trait RegisterUInt:
    Sized
    + Copy
    + Shl<Output = Self>
    + Shr<Output = Self>
    + ShlAssign
    + ShrAssign
    + BitAnd<Output = Self>
    + BitOr<Output = Self>
    + BitAndAssign
    + BitOrAssign
    + Sub<Output = Self>
    + PartialEq
    + Ord
    + From<u8>
    + 'static
{
    const BITS: u8;
    const ZERO: Self;
    fn count_ones(self) -> Self;
    fn get_bit(self, index: u8) -> bool;
}

impl RegisterUInt for u16 {
    const BITS: u8 = u16::BITS as u8;
    const ZERO: u16 = 0;

    fn count_ones(self) -> u16 {
        u16::count_ones(self) as u16
    }

    fn get_bit(self, index: u8) -> bool {
        (self & (1u16 << index)) != 0
    }
}

impl RegisterUInt for u32 {
    const BITS: u8 = u32::BITS as u8;
    const ZERO: u32 = 0;

    fn count_ones(self) -> Self {
        u32::count_ones(self)
    }

    fn get_bit(self, index: u8) -> bool {
        (self & (1u32 << index)) != 0
    }
}

impl RegisterUInt for u64 {
    const BITS: u8 = u64::BITS as u8;
    const ZERO: u64 = 0;

    fn count_ones(self) -> Self {
        u64::count_ones(self) as u64
    }

    fn get_bit(self, index: u8) -> bool {
        (self & (1u64 << index)) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u16_test() {
        assert_eq!(16, <u16 as RegisterUInt>::BITS);
        assert_eq!(0, <u16 as RegisterUInt>::ZERO);

        assert_eq!(0, <u16 as RegisterUInt>::count_ones(0u16));
        assert_eq!(1, <u16 as RegisterUInt>::count_ones(1u16));
        assert_eq!(16, <u16 as RegisterUInt>::count_ones(u16::MAX));
    }

    #[test]
    fn u32_test() {
        assert_eq!(32, <u32 as RegisterUInt>::BITS);
        assert_eq!(0, <u32 as RegisterUInt>::ZERO);

        assert_eq!(0, <u32 as RegisterUInt>::count_ones(0u32));
        assert_eq!(1, <u32 as RegisterUInt>::count_ones(1u32));
        assert_eq!(32, <u32 as RegisterUInt>::count_ones(u32::MAX));
    }

    #[test]
    fn u64_test() {
        assert_eq!(64, <u64 as RegisterUInt>::BITS);
        assert_eq!(0, <u64 as RegisterUInt>::ZERO);

        assert_eq!(0, <u64 as RegisterUInt>::count_ones(0u64));
        assert_eq!(1, <u64 as RegisterUInt>::count_ones(1u64));
        assert_eq!(64, <u64 as RegisterUInt>::count_ones(u64::MAX));
    }

    #[test]
    #[allow(clippy::bool_assert_comparison)]
    fn get_bit_test() {
        {
            let value: u16 = 0b1000_0000_0000_0000u16;

            assert_eq!(true, <u16 as RegisterUInt>::get_bit(value, 15));
            assert_eq!(false, <u16 as RegisterUInt>::get_bit(value, 14));
            assert_eq!(false, <u16 as RegisterUInt>::get_bit(value, 1));
            assert_eq!(false, <u16 as RegisterUInt>::get_bit(value, 0));
        }

        {
            let value: u16 = 0b0000_0000_0000_0001u16;

            assert_eq!(false, <u16 as RegisterUInt>::get_bit(value, 15));
            assert_eq!(false, <u16 as RegisterUInt>::get_bit(value, 14));
            assert_eq!(false, <u16 as RegisterUInt>::get_bit(value, 1));
            assert_eq!(true, <u16 as RegisterUInt>::get_bit(value, 0));
        }

        {
            let value: u16 = 0b1000_0000_1000_0001u16;

            assert_eq!(true, <u16 as RegisterUInt>::get_bit(value, 15));
            assert_eq!(false, <u16 as RegisterUInt>::get_bit(value, 8));
            assert_eq!(true, <u16 as RegisterUInt>::get_bit(value, 7));
            assert_eq!(false, <u16 as RegisterUInt>::get_bit(value, 6));
            assert_eq!(true, <u16 as RegisterUInt>::get_bit(value, 0));
        }

        {
            let value: u32 = 0b1000_0000_0000_0000_0000_0000_0000_0000u32;

            assert_eq!(true, <u32 as RegisterUInt>::get_bit(value, 31));
            assert_eq!(false, <u32 as RegisterUInt>::get_bit(value, 30));
            assert_eq!(false, <u32 as RegisterUInt>::get_bit(value, 1));
            assert_eq!(false, <u32 as RegisterUInt>::get_bit(value, 0));
        }

        {
            let value: u32 = 0b0000_0000_0000_0000_0000_0000_0000_0001u32;

            assert_eq!(false, <u32 as RegisterUInt>::get_bit(value, 31));
            assert_eq!(false, <u32 as RegisterUInt>::get_bit(value, 30));
            assert_eq!(false, <u32 as RegisterUInt>::get_bit(value, 1));
            assert_eq!(true, <u32 as RegisterUInt>::get_bit(value, 0));
        }

        {
            let value: u32 = 0b1000_0000_0000_0100_0000_0000_0000_0001u32;

            assert_eq!(true, <u32 as RegisterUInt>::get_bit(value, 31));
            assert_eq!(false, <u32 as RegisterUInt>::get_bit(value, 19));
            assert_eq!(true, <u32 as RegisterUInt>::get_bit(value, 18));
            assert_eq!(false, <u32 as RegisterUInt>::get_bit(value, 17));
            assert_eq!(true, <u32 as RegisterUInt>::get_bit(value, 0));
        }

        {
            let value: u64 = 0b1000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000u64;

            assert_eq!(true, <u64 as RegisterUInt>::get_bit(value, 63));
            assert_eq!(false, <u64 as RegisterUInt>::get_bit(value, 62));
            assert_eq!(false, <u64 as RegisterUInt>::get_bit(value, 1));
            assert_eq!(false, <u64 as RegisterUInt>::get_bit(value, 0));
        }

        {
            let value: u64 = 0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0001u64;

            assert_eq!(false, <u64 as RegisterUInt>::get_bit(value, 63));
            assert_eq!(false, <u64 as RegisterUInt>::get_bit(value, 62));
            assert_eq!(false, <u64 as RegisterUInt>::get_bit(value, 1));
            assert_eq!(true, <u64 as RegisterUInt>::get_bit(value, 0));
        }

        {
            let value: u64 = 0b1000_0000_0000_0000_0000_0000_0100_0000_0000_0000_0000_0000_0000_0000_0000_0001u64;

            assert_eq!(true, <u64 as RegisterUInt>::get_bit(value, 63));
            assert_eq!(false, <u64 as RegisterUInt>::get_bit(value, 39));
            assert_eq!(true, <u64 as RegisterUInt>::get_bit(value, 38));
            assert_eq!(false, <u64 as RegisterUInt>::get_bit(value, 37));
            assert_eq!(true, <u64 as RegisterUInt>::get_bit(value, 0));
        }
    }
}
