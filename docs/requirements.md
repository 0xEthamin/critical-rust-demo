# Requirements

**Hazard:** the vessel bursts because nothing cuts off an overpressure.
**Safe state:** valve closed.

| ID | Requirement |
|---|---|
| SR-001 | When at least two of three channels demand a trip, the controller shall close the valve on the same frame. |
| SR-002 | A channel shall demand a trip at 8000 mbar or above, and when its reading exceeds its 10000 mbar range. |
| SR-003 | A single channel that demands a trip shall not close the valve. |
| SR-004 | The controller shall start with the valve closed, keep it closed after a trip, and open it when the reset button goes from released to pressed without a trip demand. |
| SR-005 | A missing, malformed or corrupt frame shall close the valve. |
| SR-006 | No behaviour of the sensor link shall cause a panic. |
| SR-007 | When the valve refuses a command, the controller shall report it and command the valve closed on the next cycle. |

Each requirement needs an implementation, a test and a proof.
`cargo xtask trace` enforces the three links and prints the matrix.

## Assumptions on the integrator

Nothing in this repository checks these points:

- `SensorLink` detects a missing frame in time and returns `LinkError`.
- The valve closes by itself when power is lost.
- The link does not replay old valid frames. The frame has no sequence number.
- The three sensors fail independently.
