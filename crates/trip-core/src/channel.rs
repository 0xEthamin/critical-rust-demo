//! Sensor channels and the two-out-of-three vote.

/// A pressure inside the measuring range of the sensor, in millibar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Millibar(u16);

impl Millibar
{
    /// Highest pressure the sensor can report.
    pub(crate) const MAX: Self = Self(10_000);
    /// Pressure from which a channel demands a trip.
    pub(crate) const SETPOINT: Self = Self(8_000);
}

/// What one sensor reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Channel
{
    /// A reading inside the measuring range.
    Valid(Millibar),
    /// A reading the sensor cannot produce when healthy.
    Faulty,
}

impl Channel
{
    /// Classifies a raw reading. `[impl->SR-002]`
    pub(crate) const fn from_raw(raw: u16) -> Self
    {
        if raw <= Millibar::MAX.0
        {
            Self::Valid(Millibar(raw))
        }
        else
        {
            Self::Faulty
        }
    }

    /// Returns the vote of this channel. `[impl->SR-002]`
    ///
    /// A faulty channel votes for the safe side.
    pub(crate) fn demands_trip(self) -> bool
    {
        match self
        {
            Self::Valid(pressure) => pressure >= Millibar::SETPOINT,
            Self::Faulty => true,
        }
    }
}

/// Returns the two-out-of-three vote. `[impl->SR-001]` `[impl->SR-003]`
#[expect(clippy::nonminimal_bool, reason = "reviewers recognise the textbook 2oo3 formula")]
pub(crate) fn trip_demanded(channels: [Channel; 3]) -> bool
{
    let [a, b, c] = channels.map(Channel::demands_trip);
    (a && b) || (b && c) || (a && c)
}
