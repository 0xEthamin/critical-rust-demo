//! Hardware ports. The integrator implements them, tests mock them.

use crate::interlock::Valve;

/// The sensor link delivered no usable frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkError;

/// The valve did not accept a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValveError;

/// Source of sensor frames.
pub trait SensorLink
{
    /// Writes the next frame into `out` and returns its length.
    ///
    /// # Errors
    ///
    /// Returns [`LinkError`] when no frame arrives before the deadline.
    fn receive_into(&mut self, out: &mut [u8]) -> Result<usize, LinkError>;
}

/// Actuator that moves the valve.
pub trait ValveDriver
{
    /// Applies `command` to the valve.
    ///
    /// # Errors
    ///
    /// Returns [`ValveError`] when the valve does not accept the command.
    fn drive(&mut self, command: Valve) -> Result<(), ValveError>;
}
