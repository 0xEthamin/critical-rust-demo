//! Property tests: random histories compared with a naive model.

use std::cell::Cell;

use proptest::prelude::*;
use scenarios::{Bench, Stimulus};
use trip_core::{Controller, LinkError, SensorLink, Valve};

/// Generates one stimulus. Pressures cluster around the two limits.
fn stimulus() -> impl Strategy<Value = Stimulus>
{
    let pressure = prop_oneof![0..=u16::MAX, 7_990..8_010_u16, 9_990..10_010_u16];
    let frame = (any::<bool>(), proptest::array::uniform3(pressure))
        .prop_map(|(reset, pressures)| Stimulus::Frame { reset, pressures });
    prop_oneof!
    [
        12 => frame,
        1 => Just(Stimulus::CorruptFrame),
        1 => Just(Stimulus::Silence),
        1 => Just(Stimulus::JammedValve),
    ]
}

/// Restates the requirements over a whole history and returns the valve position.
fn model(history: &[Stimulus]) -> Valve
{
    let mut position = Valve::Closed;
    let mut latch = Valve::Closed;
    let mut button_released = false;
    for stimulus in history
    {
        match stimulus
        {
            Stimulus::Frame { reset, pressures } =>
            {
                if pressures.iter().filter(|&&pressure| pressure >= 8_000).count() >= 2
                {
                    latch = Valve::Closed;
                }
                else if *reset && button_released
                {
                    latch = Valve::Open;
                }
                button_released = !reset;
                position = latch;
            }
            Stimulus::CorruptFrame | Stimulus::Silence =>
            {
                (position, latch, button_released) = (Valve::Closed, Valve::Closed, false);
            }
            Stimulus::JammedValve => (latch, button_released) = (Valve::Closed, false),
        }
    }
    position
}

/// A link that replays one byte string.
struct RawLink<'a>(&'a Cell<Vec<u8>>);

impl SensorLink for RawLink<'_>
{
    fn receive_into(&mut self, out: &mut [u8]) -> Result<usize, LinkError>
    {
        let bytes = self.0.take();
        out.iter_mut().zip(&bytes).for_each(|(to, from)| *to = *from);
        Ok(bytes.len())
    }
}

proptest!
{
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// `[test->SR-001]` `[test->SR-003]` `[test->SR-004]` `[test->SR-005]` `[test->SR-007]`
    #[test]
    fn behaves_like_the_model(history in proptest::collection::vec(stimulus(), 1..24))
    {
        let bench = Bench::new();
        let mut controller = bench.controller();
        for (i, &stimulus) in history.iter().enumerate()
        {
            prop_assert_eq!(bench.play(&mut controller, stimulus), model(&history[..=i]));
        }
    }

    /// `[test->SR-006]`
    #[test]
    fn arbitrary_bytes_keep_the_valve_closed(bytes in proptest::collection::vec(any::<u8>(), 0..64))
    {
        let wire = Cell::new(bytes);
        let bench = Bench::new();
        prop_assert_eq!(Controller::new(RawLink(&wire), &bench).poll(), Ok(Valve::Closed));
    }
}
