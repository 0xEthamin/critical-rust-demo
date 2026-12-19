//! Example-based tests: limits, reference values and port failures.

use crate::channel::{Channel, Millibar, trip_demanded};
use crate::controller::Controller;
use crate::frame::{FrameError, Inputs, crc16, decode};
use crate::interlock::Valve;
use crate::port::{LinkError, SensorLink, ValveDriver, ValveError};

/// Reference frame. Python `binascii.crc_hqx` gives its checksum.
const GOLDEN: [u8; 10] = [0xA5, 0x01, 0x03, 0xE8, 0x1F, 0x40, 0x27, 0x11, 0xFF, 0x4C];

/// The CRC catalogue publishes this check value for CRC-16/IBM-3740.
#[test]
fn crc_matches_the_published_check_value()
{
    assert_eq!(crc16(b"123456789"), 0x29B1);
}

#[test]
fn decodes_the_golden_frame()
{
    let channels = [1_000, 8_000, 10_001].map(Channel::from_raw);
    assert_eq!(decode(&GOLDEN), Ok(Inputs { channels, reset: true }));
}

/// `[test->SR-002]`
#[test]
fn channel_limits()
{
    assert!(!Channel::from_raw(7_999).demands_trip());
    assert!(Channel::from_raw(8_000).demands_trip());
    assert_eq!(Channel::from_raw(10_000), Channel::Valid(Millibar::MAX));
    assert_eq!(Channel::from_raw(10_001), Channel::Faulty);
    assert!(Channel::Faulty.demands_trip());
}

/// `[test->SR-001]` `[test->SR-003]`
#[test]
fn vote_truth_table()
{
    let (lo, hi) = (Channel::from_raw(0), Channel::Faulty);
    let table =
    [
        ([lo, lo, lo], false),
        ([hi, lo, lo], false),
        ([lo, hi, lo], false),
        ([lo, lo, hi], false),
        ([hi, hi, lo], true),
        ([lo, hi, hi], true),
        ([hi, lo, hi], true),
        ([hi, hi, hi], true),
    ];
    for (channels, expected) in table
    {
        assert_eq!(trip_demanded(channels), expected, "{channels:?}");
    }
}

/// `[test->SR-005]`
#[test]
fn decoder_names_each_defect()
{
    assert_eq!(decode(&[]), Err(FrameError::Length));
    assert_eq!(decode(&[0; 11]), Err(FrameError::Length));
    assert_eq!(decode(&[0; 10]), Err(FrameError::Sync));

    let mut corrupt = GOLDEN;
    corrupt[3] ^= 0x10;
    assert_eq!(decode(&corrupt), Err(FrameError::Checksum));

    let mut reserved = GOLDEN;
    reserved[1] = 0x80;
    let crc = crc16(&reserved[..8]).to_be_bytes();
    reserved[8..].copy_from_slice(&crc);
    assert_eq!(decode(&reserved), Err(FrameError::ReservedFlag));
}

/// A link that reports a fixed length and writes nothing.
struct FixedLength(usize);

impl SensorLink for FixedLength
{
    fn receive_into(&mut self, _: &mut [u8]) -> Result<usize, LinkError>
    {
        Ok(self.0)
    }
}

/// A valve with a fixed answer.
struct FixedAnswer(Result<(), ValveError>);

impl ValveDriver for FixedAnswer
{
    fn drive(&mut self, _: Valve) -> Result<(), ValveError>
    {
        self.0
    }
}

/// `[test->SR-006]`
#[test]
fn false_length_trips()
{
    let mut controller = Controller::new(FixedLength(usize::MAX), FixedAnswer(Ok(())));
    assert_eq!(controller.poll(), Ok(Valve::Closed));
}

/// `[test->SR-007]`
#[test]
fn valve_failure_reaches_the_caller()
{
    let mut controller = Controller::new(FixedLength(0), FixedAnswer(Err(ValveError)));
    assert_eq!(controller.poll(), Err(ValveError));
}

/// A link that fills the buffer and drops the bytes that do not fit.
struct TruncatingLink<'a>(&'a [&'a [u8]]);

impl SensorLink for TruncatingLink<'_>
{
    fn receive_into(&mut self, out: &mut [u8]) -> Result<usize, LinkError>
    {
        let (frame, rest) = self.0.split_first().ok_or(LinkError)?;
        self.0 = rest;
        let len = frame.len().min(out.len());
        out[..len].copy_from_slice(&frame[..len]);
        Ok(len)
    }
}

/// `[test->SR-005]` The first ten bytes form a valid reset frame. The extra one spoils it.
#[test]
fn overlong_frame_trips()
{
    let mut released = [0xA5, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let crc = crc16(&released[..8]).to_be_bytes();
    released[8..].copy_from_slice(&crc);
    let mut pressed = [0xA5, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let crc = crc16(&pressed[..8]).to_be_bytes();
    pressed[8..10].copy_from_slice(&crc);

    let exact = [&released[..], &pressed[..10]];
    let mut controller = Controller::new(TruncatingLink(&exact), FixedAnswer(Ok(())));
    assert_eq!((controller.poll(), controller.poll()), (Ok(Valve::Closed), Ok(Valve::Open)));

    let overlong = [&released[..], &pressed[..]];
    let mut controller = Controller::new(TruncatingLink(&overlong), FixedAnswer(Ok(())));
    assert_eq!((controller.poll(), controller.poll()), (Ok(Valve::Closed), Ok(Valve::Closed)));
}
