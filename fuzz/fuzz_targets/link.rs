//! Feeds hostile traffic to a controller. `[test->SR-006]`
#![no_main]

use libfuzzer_sys::fuzz_target;
use scenarios::{Bench, Stimulus};
use trip_core::{Controller, LinkError, SensorLink, Valve};

/// A link that delivers the fuzzer input as one frame.
struct RawLink<'a>(&'a [u8]);

impl SensorLink for RawLink<'_>
{
    fn receive_into(&mut self, out: &mut [u8]) -> Result<usize, LinkError>
    {
        out.iter_mut().zip(self.0).for_each(|(to, from)| *to = *from);
        Ok(self.0.len())
    }
}

fuzz_target!(|data: &[u8]|
{
    // Raw bytes reach the rejection paths. One frame cannot open the valve.
    let bench = Bench::new();
    assert_eq!(Controller::new(RawLink(data), &bench).poll(), Ok(Valve::Closed));

    // Frames with a valid checksum reach the state machine.
    let mut controller = bench.controller();
    for &[flags, a1, a0, b1, b0, c1, c0] in data.as_chunks::<7>().0
    {
        let pressures = [[a1, a0], [b1, b0], [c1, c0]].map(u16::from_be_bytes);
        let frame = Stimulus::Frame { reset: flags & 1 == 1, pressures };
        let valve = bench.play(&mut controller, frame);
        let demands = pressures.iter().filter(|&&pressure| pressure >= 8_000).count();
        assert!(demands < 2 || valve == Valve::Closed);
    }
});
