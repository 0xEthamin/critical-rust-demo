//! The acceptance table.

use trip_core::Valve::{Closed, Open};

use crate::{Scenario, Stimulus};

/// Builds a frame event.
const fn frame(reset: bool, pressures: [u16; 3]) -> Stimulus
{
    Stimulus::Frame { reset, pressures }
}

/// Normal pressure, button released.
const IDLE: Stimulus = frame(false, [1_000; 3]);
/// Normal pressure, button pressed.
const RESET: Stimulus = frame(true, [1_000; 3]);

/// Scenarios the product must pass on the host and on the target.
pub const SCENARIOS: &[Scenario] =
&[
    // [test->SR-004]
    Scenario
    {
        name: "starts closed, opens on reset",
        steps: &[(IDLE, Closed), (RESET, Open), (IDLE, Open)],
    },
    // [test->SR-004]
    Scenario
    {
        name: "a stuck reset button does not open the valve",
        steps: &[(RESET, Closed), (RESET, Closed)],
    },
    // [test->SR-001] [test->SR-004]
    Scenario
    {
        name: "overpressure trips and latches",
        steps:
        &[
            (IDLE, Closed),
            (RESET, Open),
            (frame(false, [8_000, 8_000, 0]), Closed),
            (IDLE, Closed),
            (RESET, Open),
        ],
    },
    // [test->SR-001]
    Scenario
    {
        name: "reset does not override a demand",
        steps: &[(IDLE, Closed), (frame(true, [9_000; 3]), Closed)],
    },
    // [test->SR-002] [test->SR-003]
    Scenario
    {
        name: "one broken sensor is tolerated, two are not",
        steps:
        &[
            (IDLE, Closed),
            (RESET, Open),
            (frame(false, [u16::MAX, 1_000, 1_000]), Open),
            (frame(false, [u16::MAX, 1_000, u16::MAX]), Closed),
        ],
    },
    // [test->SR-005]
    Scenario
    {
        name: "a corrupt frame trips",
        steps: &[(IDLE, Closed), (RESET, Open), (Stimulus::CorruptFrame, Closed), (RESET, Closed)],
    },
    // [test->SR-005]
    Scenario
    {
        name: "silence trips",
        steps: &[(IDLE, Closed), (RESET, Open), (Stimulus::Silence, Closed)],
    },
    // [test->SR-007]
    Scenario
    {
        name: "a jammed valve closes as soon as it moves again",
        steps: &[(IDLE, Closed), (RESET, Open), (Stimulus::JammedValve, Open), (IDLE, Closed)],
    },
];
