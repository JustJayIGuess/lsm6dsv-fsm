//! Note that this file is incomplete - it will be updated to be similar
//! to thresh.rs eventually.

use modular_bitfield::bitfield;

use crate::resources::{FsmResource, VariableDataSectionError};

/// An axis mask. These control which axes are considered in instructions
/// measuring the input data.\
/// This is not exposed to users as it is annoying to construct using builder
/// patterns.
#[bitfield]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskBitfield {
    pub neg_v: bool,
    pub pos_v: bool,
    pub neg_z: bool,
    pub pos_z: bool,
    pub neg_y: bool,
    pub pos_y: bool,
    pub neg_x: bool,
    pub pos_x: bool,
}

/// An axis mask. These control which axes are considered in instructions
/// measuring the input data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mask {
    /// Enables the positive x-axis.
    pub pos_x: bool,
    /// Enables the negative x-axis.
    pub neg_x: bool,
    /// Enables the positive y-axis.
    pub pos_y: bool,
    /// Enables the negative y-axis.
    pub neg_y: bool,
    /// Enables the positive z-axis.
    pub pos_z: bool,
    /// Enables the negative z-axis.
    pub neg_z: bool,
    /// Enables the positive v-axis.\
    /// For accelerometer data, this is the magnitude of the acceleration
    /// vector.
    pub pos_v: bool,
    /// Enables the negative v-axis.\
    /// For accelerometer data, this is the negative of the magnitude of
    /// the acceleration vector.
    pub neg_v: bool,
}

impl From<Mask> for MaskBitfield {
    fn from(value: Mask) -> Self {
        MaskBitfield::new()
            .with_pos_x(value.pos_x)
            .with_neg_x(value.neg_x)
            .with_pos_y(value.pos_y)
            .with_neg_y(value.neg_y)
            .with_pos_z(value.pos_z)
            .with_neg_z(value.neg_z)
            .with_pos_v(value.pos_v)
            .with_neg_v(value.neg_v)
    }
}

/// A trait implemented by types representing a mask resource.
pub trait AnyMasks: FsmResource {
    /// The number of masks the FSM has
    const NUM: usize;
}
/// A trait implemented by types representing a mask resource with
/// at least one mask.
pub trait HasOneMask: AnyMasks {}
/// A trait implemented by types representing a mask resource with
/// at least two masks.
pub trait HasTwoMasks: HasOneMask {}
/// A trait implemented by types representing a mask resource with
/// at least three masks.s
pub trait HasThreeMasks: HasTwoMasks {}

/// A type representing FSMs with no masks.
pub struct NoMasks;
impl FsmResource for NoMasks {
    const VARIABLE_DATA_SIZE: usize = 0;

    fn write_variable_data(&self, _buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        Ok(())
    }
}
impl AnyMasks for NoMasks {
    const NUM: usize = 0;
}

/// A type representing FSMs with one mask.
pub struct OneMask(pub Mask);
impl FsmResource for OneMask {
    const VARIABLE_DATA_SIZE: usize = 2;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        *buf.get_mut(0).ok_or(VariableDataSectionError)? =
            MaskBitfield::from(self.0).into_bytes()[0];
        Ok(())
    }
}
impl AnyMasks for OneMask {
    const NUM: usize = 1;
}
impl HasOneMask for OneMask {}

/// A type representing FSMs with two masks.
pub struct TwoMasks(pub Mask, pub Mask);
impl FsmResource for TwoMasks {
    const VARIABLE_DATA_SIZE: usize = 4;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        *buf.get_mut(0).ok_or(VariableDataSectionError)? =
            MaskBitfield::from(self.0).into_bytes()[0];
        *buf.get_mut(2).ok_or(VariableDataSectionError)? =
            MaskBitfield::from(self.1).into_bytes()[0];
        Ok(())
    }
}
impl AnyMasks for TwoMasks {
    const NUM: usize = 2;
}
impl HasOneMask for TwoMasks {}
impl HasTwoMasks for TwoMasks {}

/// A type representing FSMs with three masks.
pub struct ThreeMasks(pub Mask, pub Mask, pub Mask);
impl FsmResource for ThreeMasks {
    const VARIABLE_DATA_SIZE: usize = 6;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        *buf.get_mut(0).ok_or(VariableDataSectionError)? =
            MaskBitfield::from(self.0).into_bytes()[0];
        *buf.get_mut(2).ok_or(VariableDataSectionError)? =
            MaskBitfield::from(self.1).into_bytes()[0];
        *buf.get_mut(4).ok_or(VariableDataSectionError)? =
            MaskBitfield::from(self.2).into_bytes()[0];
        Ok(())
    }
}
impl AnyMasks for ThreeMasks {
    const NUM: usize = 3;
}
impl HasOneMask for ThreeMasks {}
impl HasTwoMasks for ThreeMasks {}
impl HasThreeMasks for ThreeMasks {}

impl From<OneMask> for NoMasks {
    fn from(_value: OneMask) -> Self {
        Self
    }
}
impl From<TwoMasks> for NoMasks {
    fn from(_value: TwoMasks) -> Self {
        Self
    }
}
impl From<ThreeMasks> for NoMasks {
    fn from(_value: ThreeMasks) -> Self {
        Self
    }
}
impl From<TwoMasks> for OneMask {
    fn from(value: TwoMasks) -> Self {
        OneMask(value.0)
    }
}
impl From<ThreeMasks> for OneMask {
    fn from(value: ThreeMasks) -> Self {
        OneMask(value.0)
    }
}
impl From<ThreeMasks> for TwoMasks {
    fn from(value: ThreeMasks) -> Self {
        TwoMasks(value.0, value.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Mask {
        fn iter_masks() -> impl Iterator<Item = Mask> {
            (0..u8::MAX).into_iter().map(|bits| Self {
                pos_x: bits & 0b10000000 != 0,
                neg_x: bits & 0b01000000 != 0,
                pos_y: bits & 0b00100000 != 0,
                neg_y: bits & 0b00010000 != 0,
                pos_z: bits & 0b00001000 != 0,
                neg_z: bits & 0b00000100 != 0,
                pos_v: bits & 0b00000010 != 0,
                neg_v: bits & 0b00000001 != 0,
            })
        }
    }

    #[test]
    fn one_mask_variable_data_section() -> Result<(), VariableDataSectionError> {
        for mask in Mask::iter_masks() {
            let one_mask = OneMask(mask);
            let mut buf = [0u8; OneMask::VARIABLE_DATA_SIZE];
            one_mask.write_variable_data(&mut buf)?;
            assert_eq!(buf[0], MaskBitfield::from(mask).into_bytes()[0]);
            assert_eq!(buf[1], 0x00);
        }
        Ok(())
    }

    #[test]
    fn two_mask_variable_data_section() -> Result<(), VariableDataSectionError> {
        let mask = TwoMasks(
            Mask {
                pos_x: true,
                neg_y: true,
                ..Default::default()
            },
            Mask {
                neg_v: true,
                pos_v: true,
                pos_z: true,
                ..Default::default()
            },
        );
        let mut buf = [0u8; TwoMasks::VARIABLE_DATA_SIZE];
        mask.write_variable_data(&mut buf)?;
        assert_eq!(buf[0], 0b10010000);
        assert_eq!(buf[1], 0x00);
        assert_eq!(buf[2], 0b00001011);
        assert_eq!(buf[3], 0x00);
        Ok(())
    }

    #[test]
    fn three_mask_variable_data_section() -> Result<(), VariableDataSectionError> {
        let mask = ThreeMasks(
            Mask {
                pos_x: true,
                neg_y: true,
                ..Default::default()
            },
            Mask {
                neg_z: true,
                neg_x: true,
                pos_y: true,
                ..Default::default()
            },
            Mask {
                pos_z: true,
                pos_v: true,
                neg_v: true,
                ..Default::default()
            },
        );
        let mut buf = [0u8; ThreeMasks::VARIABLE_DATA_SIZE];
        mask.write_variable_data(&mut buf)?;
        assert_eq!(buf[0], 0b10010000);
        assert_eq!(buf[1], 0x00);
        assert_eq!(buf[2], 0b01100100);
        assert_eq!(buf[3], 0x00);
        assert_eq!(buf[4], 0b00001011);
        assert_eq!(buf[5], 0x00);
        Ok(())
    }
}
