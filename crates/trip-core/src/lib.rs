//! Overpressure protection logic.
//!
//! Three pressure sensors vote. When two of them demand a trip, the valve
//! closes and stays closed until an operator resets the system.
//!
//! Data flows one way: [`SensorLink`] -> `frame` -> `channel` -> `interlock`
//! -> [`ValveDriver`]. [`Controller`] runs that chain. The two traits are the
//! only contact with hardware, so a test replaces both with mocks.
#![no_std]

mod channel;
mod controller;
pub mod frame;
mod interlock;
mod port;
#[cfg(kani)]
mod proofs;
#[cfg(test)]
mod tests;

pub use controller::Controller;
pub use interlock::Valve;
pub use port::{LinkError, SensorLink, ValveDriver, ValveError};
