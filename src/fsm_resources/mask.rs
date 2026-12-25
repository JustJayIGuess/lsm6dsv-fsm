use modular_bitfield::bitfield;

use crate::fsm_resources::FsmResource;

#[bitfield]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mask {
    pos_x: bool,
    neg_x: bool,
    pos_y: bool,
    neg_y: bool,
    pos_z: bool,
    neg_z: bool,
    pos_v: bool,
    neg_v: bool,
}
pub trait NumMasks: FsmResource {}

pub struct NoMasks;
impl FsmResource for NoMasks {
    const VARIABLE_DATA_SIZE: usize = 0;
}
impl NumMasks for NoMasks {}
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

pub struct OneMask(Mask);
impl FsmResource for OneMask {
    const VARIABLE_DATA_SIZE: usize = 2;
}
impl NumMasks for OneMask {}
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

pub struct TwoMasks(Mask, Mask);
impl FsmResource for TwoMasks {
    const VARIABLE_DATA_SIZE: usize = 4;
}
impl NumMasks for TwoMasks {}
impl From<ThreeMasks> for TwoMasks {
    fn from(value: ThreeMasks) -> Self {
        TwoMasks(value.0, value.1)
    }
}

pub struct ThreeMasks(Mask, Mask, Mask);
impl FsmResource for ThreeMasks {
    const VARIABLE_DATA_SIZE: usize = 6;
}
impl NumMasks for ThreeMasks {}
