use half::f16;

use crate::resources::{FsmResource, VariableDataSectionError};

/// A trait implemented by types representing threshold resources.
pub trait AnyThreshes: FsmResource {
    /// The number of thresholds the FSM has.
    const NUM: usize;
}
/// A trait implemented by types representing threshold resources where
/// there is at least one threshold value.
pub trait HasOneThresh: AnyThreshes {}
/// A trait implemented by types representing threshold resources where
/// there is at least two threshold values.
pub trait HasTwoThreshes: HasOneThresh {}
/// A trait implemented by types representing threshold resources where
/// there are three threshold values.
pub trait HasThreeThreshes: HasTwoThreshes {}

/// A type representing FSMs without any thresholds.
pub struct NoThreshes;
impl FsmResource for NoThreshes {
    const VARIABLE_DATA_SIZE: usize = 0;

    fn write_variable_data(&self, _buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        Ok(())
    }
}
impl AnyThreshes for NoThreshes {
    const NUM: usize = 0;
}

/// A type representing FSMs with one threshold.
/// Note that the f32 will be internally converted to an f16.
pub struct OneThresh(pub f32);
impl FsmResource for OneThresh {
    const VARIABLE_DATA_SIZE: usize = 2;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        buf.get_mut(..2)
            .ok_or(VariableDataSectionError)?
            .copy_from_slice(&f16::from_f32(self.0).to_le_bytes());
        Ok(())
    }
}
impl AnyThreshes for OneThresh {
    const NUM: usize = 1;
}
impl HasOneThresh for OneThresh {}

/// A type representing FSMs with two thresholds.
/// Note that the f32s will be internally converted to f16s.
pub struct TwoThreshes(pub f32, pub f32);
impl FsmResource for TwoThreshes {
    const VARIABLE_DATA_SIZE: usize = 4;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        buf.get_mut(..2)
            .ok_or(VariableDataSectionError)?
            .copy_from_slice(&f16::from_f32(self.0).to_le_bytes());
        buf.get_mut(2..4)
            .ok_or(VariableDataSectionError)?
            .copy_from_slice(&f16::from_f32(self.1).to_le_bytes());
        Ok(())
    }
}
impl AnyThreshes for TwoThreshes {
    const NUM: usize = 2;
}
impl HasOneThresh for TwoThreshes {}
impl HasTwoThreshes for TwoThreshes {}

/// A type representing FSMs with three thresholds.
/// Note that the f32s will be internally converted to f16s.
pub struct ThreeThreshes(pub f32, pub f32, pub f32);
impl FsmResource for ThreeThreshes {
    const VARIABLE_DATA_SIZE: usize = 6;

    fn write_variable_data(&self, buf: &mut [u8]) -> Result<(), VariableDataSectionError> {
        buf.get_mut(..2)
            .ok_or(VariableDataSectionError)?
            .copy_from_slice(&f16::from_f32(self.0).to_le_bytes());
        buf.get_mut(2..4)
            .ok_or(VariableDataSectionError)?
            .copy_from_slice(&f16::from_f32(self.1).to_le_bytes());
        buf.get_mut(4..6)
            .ok_or(VariableDataSectionError)?
            .copy_from_slice(&f16::from_f32(self.2).to_le_bytes());
        Ok(())
    }
}
impl AnyThreshes for ThreeThreshes {
    const NUM: usize = 3;
}
impl HasOneThresh for ThreeThreshes {}
impl HasTwoThreshes for ThreeThreshes {}
impl HasThreeThreshes for ThreeThreshes {}

impl From<ThreeThreshes> for TwoThreshes {
    fn from(value: ThreeThreshes) -> Self {
        Self(value.0, value.1)
    }
}
impl From<ThreeThreshes> for OneThresh {
    fn from(value: ThreeThreshes) -> Self {
        Self(value.0)
    }
}
impl From<ThreeThreshes> for NoThreshes {
    fn from(_value: ThreeThreshes) -> Self {
        Self
    }
}
impl From<TwoThreshes> for OneThresh {
    fn from(value: TwoThreshes) -> Self {
        Self(value.0)
    }
}
impl From<TwoThreshes> for NoThreshes {
    fn from(_value: TwoThreshes) -> Self {
        Self
    }
}
impl From<OneThresh> for NoThreshes {
    fn from(_value: OneThresh) -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    #[test]
    fn one_thresh_variable_data_section() -> Result<(), VariableDataSectionError> {
        let one_thresh = OneThresh(0.44213867);
        let mut buf = [0u8; OneThresh::VARIABLE_DATA_SIZE];
        one_thresh.write_variable_data(&mut buf)?;

        assert_eq!(buf, [0x13, 0x37]);

        Ok(())
    }

    #[test]
    fn two_thresh_variable_data_section() -> Result<(), VariableDataSectionError> {
        let two_threshes = TwoThreshes(1.0, 0.44213867);
        let mut buf = [0u8; TwoThreshes::VARIABLE_DATA_SIZE];
        two_threshes.write_variable_data(&mut buf)?;

        assert_eq!(buf[..2], [0x00, 0x3c]);
        assert_eq!(buf[2..], [0x13, 0x37]);

        Ok(())
    }

    #[test]
    fn three_thresh_variable_data_section() -> Result<(), VariableDataSectionError> {
        let three_threshes = ThreeThreshes(PI, 1.0, 0.44213867);
        let mut buf = [0u8; ThreeThreshes::VARIABLE_DATA_SIZE];
        three_threshes.write_variable_data(&mut buf)?;

        assert_eq!(buf[..2], [0x48, 0x42]);
        assert_eq!(buf[2..4], [0x00, 0x3c]);
        assert_eq!(buf[4..], [0x13, 0x37]);

        Ok(())
    }
}
