//! Acceptance scenarios and the simulated bench that plays them.
//!
//! The host tests, Miri and the microcontroller run the same table, so the
//! evidence does not rest on the host alone.
#![no_std]

mod table;

use core::cell::Cell;

use trip_core::frame::{FLAG_RESET, LEN, SYNC, crc16};
use trip_core::{Controller, LinkError, SensorLink, Valve, ValveDriver, ValveError};

pub use table::SCENARIOS;

/// One event on the bench.
#[derive(Clone, Copy, Debug)]
pub enum Stimulus
{
    /// A well-formed frame.
    Frame
    {
        /// Whether the operator presses the reset button.
        reset: bool,
        /// Raw readings of the three sensors.
        pressures: [u16; 3],
    },
    /// A frame with a wrong checksum.
    CorruptFrame,
    /// A deadline that expires without a frame.
    Silence,
    /// A healthy frame while the valve refuses to move.
    JammedValve,
}

/// A list of events, each with the valve position it must lead to.
#[derive(Debug)]
pub struct Scenario
{
    /// Name reported on failure.
    pub name: &'static str,
    /// Events and expected positions.
    pub steps: &'static [(Stimulus, Valve)],
}

/// Simulated sensor link and valve.
#[derive(Debug)]
pub struct Bench
{
    /// The event in progress.
    stimulus: Cell<Stimulus>,
    /// The physical position of the valve.
    position: Cell<Valve>,
}

impl Bench
{
    /// Builds a silent bench with a closed valve.
    #[must_use]
    pub const fn new() -> Self
    {
        Self { stimulus: Cell::new(Stimulus::Silence), position: Cell::new(Valve::Closed) }
    }

    /// Builds a controller wired to this bench.
    #[must_use]
    pub const fn controller(&self) -> Controller<&Self, &Self>
    {
        Controller::new(self, self)
    }

    /// Plays one event and returns the resulting valve position.
    pub fn play(&self, controller: &mut Controller<&Self, &Self>, stimulus: Stimulus) -> Valve
    {
        self.stimulus.set(stimulus);
        // The bench judges the physical position, whatever the controller reports.
        let _ = controller.poll();
        self.position.get()
    }
}

impl Default for Bench
{
    fn default() -> Self
    {
        Self::new()
    }
}

impl SensorLink for &Bench
{
    fn receive_into(&mut self, out: &mut [u8]) -> Result<usize, LinkError>
    {
        let mut frame = [0; LEN];
        match self.stimulus.get()
        {
            Stimulus::Frame { reset, pressures } => encode_into(reset, pressures, &mut frame),
            Stimulus::JammedValve => encode_into(false, [0; 3], &mut frame),
            // An all-zero frame has no sync byte and no valid checksum.
            Stimulus::CorruptFrame => {}
            Stimulus::Silence => return Err(LinkError),
        }
        out.get_mut(..LEN).ok_or(LinkError)?.copy_from_slice(&frame);
        Ok(LEN)
    }
}

impl ValveDriver for &Bench
{
    fn drive(&mut self, command: Valve) -> Result<(), ValveError>
    {
        if matches!(self.stimulus.get(), Stimulus::JammedValve)
        {
            return Err(ValveError);
        }
        self.position.set(command);
        Ok(())
    }
}

/// Encodes a well-formed frame into `out`.
pub fn encode_into(reset: bool, pressures: [u16; 3], out: &mut [u8; LEN])
{
    let flags = if reset { FLAG_RESET } else { 0 };
    let [[a1, a0], [b1, b0], [c1, c0]] = pressures.map(u16::to_be_bytes);
    let [crc1, crc0] = crc16(&[SYNC, flags, a1, a0, b1, b0, c1, c0]).to_be_bytes();
    *out = [SYNC, flags, a1, a0, b1, b0, c1, c0, crc1, crc0];
}

/// Plays `scenarios` in order and returns how many pass.
///
/// # Errors
///
/// Returns the name of the first scenario that fails.
pub fn run(scenarios: &[Scenario]) -> Result<usize, &'static str>
{
    for scenario in scenarios
    {
        let bench = Bench::new();
        let mut controller = bench.controller();
        for &(stimulus, expected) in scenario.steps
        {
            if bench.play(&mut controller, stimulus) != expected
            {
                return Err(scenario.name);
            }
        }
    }
    Ok(scenarios.len())
}
