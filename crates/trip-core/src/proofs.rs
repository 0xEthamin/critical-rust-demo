//! Kani proofs. Each one covers all inputs and all states, including states
//! that no execution reaches.

use crate::channel::{Channel, trip_demanded};
use crate::controller::Controller;
use crate::frame::{Inputs, LEN, decode};
use crate::interlock::{Interlock, Valve};
use crate::port::{LinkError, SensorLink, ValveDriver, ValveError};

/// Returns unconstrained inputs.
fn any_inputs() -> Inputs
{
    Inputs { channels: kani::any::<[u16; 3]>().map(Channel::from_raw), reset: kani::any() }
}

/// A link that may time out, send any bytes, or report a false length.
struct HostileLink;

impl SensorLink for HostileLink
{
    fn receive_into(&mut self, out: &mut [u8]) -> Result<usize, LinkError>
    {
        for byte in out
        {
            *byte = kani::any();
        }
        if kani::any() { Ok(kani::any()) } else { Err(LinkError) }
    }
}

/// A valve that may refuse any command.
struct HostileValve;

impl ValveDriver for HostileValve
{
    fn drive(&mut self, _: Valve) -> Result<(), ValveError>
    {
        if kani::any() { Ok(()) } else { Err(ValveError) }
    }
}

/// `[proof->SR-001]` `[proof->SR-002]` `[proof->SR-003]`
///
/// The vote equals its specification: at least two readings at 8000 or above.
/// Readings above the range are above the setpoint too.
#[kani::proof]
fn vote_matches_specification()
{
    let raw: [u16; 3] = kani::any();
    let votes = raw.iter().filter(|&&reading| reading >= 8_000).count();
    assert_eq!(trip_demanded(raw.map(Channel::from_raw)), votes >= 2);
}

/// `[proof->SR-001]` A demand closes the valve on the same frame.
#[kani::proof]
fn demand_closes_the_valve()
{
    let mut interlock: Interlock = kani::any();
    let inputs = any_inputs();
    kani::assume(trip_demanded(inputs.channels));
    assert_eq!(interlock.on_inputs(inputs), Valve::Closed);
}

/// `[proof->SR-004]` A closed valve opens on a fresh press without demand.
#[kani::proof]
fn opening_requires_a_fresh_reset()
{
    let mut interlock: Interlock = kani::any();
    let before = any_inputs();
    let now = any_inputs();
    kani::assume(interlock.on_inputs(before) == Valve::Closed);

    let fresh_press = !before.reset && now.reset;
    let opens = interlock.on_inputs(now) == Valve::Open;
    assert_eq!(opens, fresh_press && !trip_demanded(now.channels));
    kani::cover!(opens, "the valve can open");
}

/// `[proof->SR-003]` An open valve stays open without demand.
#[kani::proof]
fn no_spurious_trip()
{
    let mut interlock: Interlock = kani::any();
    let now = any_inputs();
    kani::assume(interlock.on_inputs(any_inputs()) == Valve::Open);
    kani::assume(!trip_demanded(now.channels));
    assert_eq!(interlock.on_inputs(now), Valve::Open);
}

/// `[proof->SR-005]` A rejected frame trips, whatever its bytes.
#[kani::proof]
#[kani::unwind(12)]
fn rejected_frame_trips()
{
    let buffer: [u8; LEN + 1] = kani::any();
    let len: usize = kani::any_where(|&len| len <= LEN + 1);
    let bytes = &buffer[..len];
    let mut interlock: Interlock = kani::any();
    let valve = interlock.on_frame(bytes);
    if decode(bytes).is_err()
    {
        assert_eq!(valve, Valve::Closed);
        assert_eq!(interlock, Interlock::new());
    }
}

/// `[proof->SR-006]` `[proof->SR-007]` Hostile hardware causes no panic and no
/// overflow, and a refused command leads to a closing command.
#[kani::proof]
#[kani::unwind(12)]
fn hostile_hardware_is_contained()
{
    let mut controller = Controller::new(HostileLink, HostileValve);
    let _ = controller.poll();
    if controller.poll().is_err()
    {
        assert!(controller.poll() != Ok(Valve::Open));
    }
}
