//! The latching state machine that decides the valve command.

use crate::channel::trip_demanded;
use crate::frame::{Inputs, decode};

/// Command sent to the valve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
#[must_use = "the valve moves when the caller applies the command"]
pub enum Valve
{
    /// Lets the pressure through.
    Open,
    /// Cuts the pressure off. This is the safe position.
    Closed,
}

/// Latching overpressure interlock.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub(crate) struct Interlock
{
    /// The latched command.
    valve: Valve,
    /// Whether the last frame showed the reset button pressed.
    reset_held: bool,
}

impl Interlock
{
    /// Builds a tripped interlock. `[impl->SR-004]`
    ///
    /// It treats the reset button as stuck until a frame shows it released.
    pub(crate) const fn new() -> Self
    {
        Self { valve: Valve::Closed, reset_held: true }
    }

    /// Decodes one frame and returns the command. Trips on a bad frame. `[impl->SR-005]`
    pub(crate) fn on_frame(&mut self, bytes: &[u8]) -> Valve
    {
        match decode(bytes)
        {
            Ok(inputs) => self.on_inputs(inputs),
            Err(_) => self.trip(),
        }
    }

    /// Returns to the tripped state and returns the command. `[impl->SR-005]`
    pub(crate) const fn trip(&mut self) -> Valve
    {
        *self = Self::new();
        self.valve
    }

    /// Applies valid inputs and returns the command. `[impl->SR-001]` `[impl->SR-004]`
    ///
    /// A trip demand wins over the reset button. The valve opens on the released
    /// to pressed edge, so a stuck button cannot defeat the latch.
    pub(crate) fn on_inputs(&mut self, inputs: Inputs) -> Valve
    {
        let pressed_now = inputs.reset && !self.reset_held;
        self.reset_held = inputs.reset;

        if trip_demanded(inputs.channels)
        {
            self.valve = Valve::Closed;
        }
        else if pressed_now
        {
            self.valve = Valve::Open;
        }
        self.valve
    }
}
