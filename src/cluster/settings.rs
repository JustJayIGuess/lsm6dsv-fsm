use arbitrary_int::u15;
use lsm6dsv_registers::{self, FsmOdr};

use crate::fsm::FsmProgram;

/// A trait implemented by types routing events to interrupt pins.
pub trait InterruptRoute {
    /// Does this route output to the `INT1` pin?
    fn int1(&self) -> bool;
    /// Does this route output to the `INT2` pin?
    fn int2(&self) -> bool;
}

/// Enum representing the routing of the two interrupts on the LSM6DSV,
/// `INT1` and `INT2`, to the eight possible FSM programs.
#[derive(Debug, Clone, Copy)]
pub enum FsmRoute<'a> {
    /// No routing
    None(&'a FsmProgram),
    /// Route to the interrupt on the `INT1` pin.
    Int1(&'a FsmProgram),
    /// Route to the interrupt on the `INT2` pin.
    Int2(&'a FsmProgram),
    /// Route to both interrupts
    Both(&'a FsmProgram),
}

impl<'a> InterruptRoute for FsmRoute<'a> {
    fn int1(&self) -> bool {
        match self {
            FsmRoute::None(_) => false,
            FsmRoute::Int1(_) => true,
            FsmRoute::Int2(_) => false,
            FsmRoute::Both(_) => true,
        }
    }

    fn int2(&self) -> bool {
        match self {
            FsmRoute::None(_) => false,
            FsmRoute::Int1(_) => false,
            FsmRoute::Int2(_) => true,
            FsmRoute::Both(_) => true,
        }
    }
}

impl<'a> FsmRoute<'a> {
    /// Get a reference to the FSM program that this route points to.
    pub fn program(self) -> &'a FsmProgram {
        match self {
            FsmRoute::None(fsm_program) => fsm_program,
            FsmRoute::Int1(fsm_program) => fsm_program,
            FsmRoute::Int2(fsm_program) => fsm_program,
            FsmRoute::Both(fsm_program) => fsm_program,
        }
    }
}

/// Enum representing the routing of the two interrupts on the LSM6DSV,
/// `INT1` and `INT2`, to the 15-bit FSM long counter. The enclosed [`u15`]
/// is the timeout value of the long counter; when the long counter reaches
/// this value an interrupt will be triggered.
#[derive(Debug, Clone, Copy)]
pub enum LongCounterRoute {
    /// No routing
    None(u15),
    /// Route to the interrupt on the `INT1` pin.
    Int1(u15),
    /// Route to the interrupt on the `INT2` pin.
    Int2(u15),
    /// Route to both interrupts
    Both(u15),
}

impl Default for LongCounterRoute {
    fn default() -> Self {
        Self::None(u15::new(0))
    }
}

impl LongCounterRoute {
    /// Get the timeout value inside this route.
    pub fn timeout(self) -> u15 {
        match self {
            LongCounterRoute::None(n) => n,
            LongCounterRoute::Int1(n) => n,
            LongCounterRoute::Int2(n) => n,
            LongCounterRoute::Both(n) => n,
        }
    }
}

impl InterruptRoute for LongCounterRoute {
    fn int1(&self) -> bool {
        match self {
            LongCounterRoute::None(_) => false,
            LongCounterRoute::Int1(_) => true,
            LongCounterRoute::Int2(_) => false,
            LongCounterRoute::Both(_) => true,
        }
    }

    fn int2(&self) -> bool {
        match self {
            LongCounterRoute::None(_) => false,
            LongCounterRoute::Int1(_) => false,
            LongCounterRoute::Int2(_) => true,
            LongCounterRoute::Both(_) => true,
        }
    }
}

/// The Output Data Rate (ODR) of the FSM. This should be equal to or slower than
/// the ODR of the input data.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Odr {
    /// The slowest setting. Run the FSM at 15 Hz.
    Hertz15,
    /// The default setting. Run the FSM at 30 Hz.
    #[default]
    Hertz30,
    /// Run the FSM at 60 Hz.
    Hertz60,
    /// Run the FSM at 120 Hz.
    Hertz120,
    /// Run the FSM at 240 Hz.
    Hertz240,
    /// Run the FSM at 480 Hz.
    Hertz480,
    /// The fastest setting. Run the FSM at 960 Hz.
    Hertz960,
}

impl From<Odr> for FsmOdr {
    fn from(value: Odr) -> Self {
        FsmOdr::new().with_fsm_odr(match value {
            Odr::Hertz15 => 0,
            Odr::Hertz30 => 1,
            Odr::Hertz60 => 2,
            Odr::Hertz120 => 3,
            Odr::Hertz240 => 4,
            Odr::Hertz480 => 5,
            Odr::Hertz960 => 6,
        })
    }
}

impl Odr {
    /// Convert into bits.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lsm6dsv_fsm::cluster::Odr;
    ///
    /// let odr = Odr::Hertz60;
    /// assert_eq!(odr.into_bits(), 0x53)
    /// ```
    pub fn into_bits(self) -> u8 {
        // lsm6dsv-registers doesn't correctly set unused bits to one.
        FsmOdr::from(self).into_bits() | 0b01000011
    }
}
