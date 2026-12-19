//! Wires the ports to the interlock.

use crate::frame;
use crate::interlock::{Interlock, Valve};
use crate::port::{SensorLink, ValveDriver, ValveError};

/// Receive buffer size. The extra byte exposes frames that are too long.
const BUFFER_LEN: usize = frame::LEN + 1;

/// Runs the protection loop over a sensor link and a valve.
#[derive(Debug)]
pub struct Controller<L, V>
{
    /// Where frames come from.
    link: L,
    /// Where commands go.
    valve: V,
    /// The decision logic.
    interlock: Interlock,
}

impl<L: SensorLink, V: ValveDriver> Controller<L, V>
{
    /// Builds a controller in the tripped state.
    pub const fn new(link: L, valve: V) -> Self
    {
        Self { link, valve, interlock: Interlock::new() }
    }

    /// Receives one frame, decides, drives the valve and returns the command.
    ///
    /// `[impl->SR-005]` `[impl->SR-006]` `[impl->SR-007]`
    ///
    /// # Errors
    ///
    /// Returns [`ValveError`] when the valve refuses the command. The interlock
    /// trips in that case, so the next call commands [`Valve::Closed`].
    pub fn poll(&mut self) -> Result<Valve, ValveError>
    {
        let mut buffer = [0; BUFFER_LEN];
        let command = match self.link.receive_into(&mut buffer)
        {
            // A length beyond the buffer yields an empty frame, which trips.
            Ok(len) => self.interlock.on_frame(buffer.get(..len).unwrap_or_default()),
            Err(_) => self.interlock.trip(),
        };

        if let Err(error) = self.valve.drive(command)
        {
            let _ = self.interlock.trip();
            return Err(error);
        }
        Ok(command)
    }
}
