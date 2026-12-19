//! Runs the acceptance table on the host.

use scenarios::{Bench, SCENARIOS, Scenario, Stimulus, run};
use trip_core::{SensorLink, Valve};

#[test]
fn the_acceptance_table_passes()
{
    assert_eq!(run(SCENARIOS), Ok(SCENARIOS.len()));
}

/// A runner that cannot fail would prove nothing.
#[test]
fn the_runner_reports_a_failure()
{
    let wrong = Scenario { name: "wrong", steps: &[(Stimulus::Silence, Valve::Open)] };
    assert_eq!(run(&[wrong]), Err("wrong"));
}

#[test]
fn a_short_buffer_is_a_link_error()
{
    let bench = Bench::default();
    let mut controller = bench.controller();
    let idle = Stimulus::Frame { reset: false, pressures: [0; 3] };
    let _ = bench.play(&mut controller, idle);
    assert!((&bench).receive_into(&mut [0; 3]).is_err());
}
