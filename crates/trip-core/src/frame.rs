//! Sensor link protocol. This module is the only one that parses untrusted bytes.
//!
//! | Byte | 0      | 1     | 2-3       | 4-5       | 6-7       | 8-9   |
//! |------|--------|-------|-----------|-----------|-----------|-------|
//! |      | `0xA5` | flags | channel A | channel B | channel C | CRC16 |
//!
//! Integers are big-endian. Flag bit 0 carries the reset button. The sender
//! clears the other flags.

use crate::channel::Channel;

/// Size of a frame in bytes.
pub const LEN: usize = 10;
/// First byte of a frame.
pub const SYNC: u8 = 0xA5;
/// Flag the sender sets while the operator presses the reset button.
pub const FLAG_RESET: u8 = 0x01;

/// The content of a valid frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Inputs
{
    /// The three redundant sensors.
    pub(crate) channels: [Channel; 3],
    /// Whether the operator presses the reset button.
    pub(crate) reset: bool,
}

/// Why the decoder rejects a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FrameError
{
    /// The length differs from [`LEN`].
    Length,
    /// The first byte differs from [`SYNC`].
    Sync,
    /// The checksum does not match the content.
    Checksum,
    /// The sender set a reserved flag.
    ReservedFlag,
}

/// Decodes one frame. `[impl->SR-005]` `[impl->SR-006]`
///
/// The conversion to `[u8; LEN]` checks the length once. The destructuring that
/// follows needs no index, so it has no out-of-bounds case.
///
/// # Errors
///
/// Returns the [`FrameError`] of the first check that fails.
pub(crate) fn decode(bytes: &[u8]) -> Result<Inputs, FrameError>
{
    let frame: [u8; LEN] = bytes.try_into().map_err(|_| FrameError::Length)?;
    let [sync, flags, a1, a0, b1, b0, c1, c0, crc1, crc0] = frame;

    if sync != SYNC
    {
        return Err(FrameError::Sync);
    }
    if crc16(&[sync, flags, a1, a0, b1, b0, c1, c0]) != u16::from_be_bytes([crc1, crc0])
    {
        return Err(FrameError::Checksum);
    }
    if flags & !FLAG_RESET != 0
    {
        return Err(FrameError::ReservedFlag);
    }

    let raw = [[a1, a0], [b1, b0], [c1, c0]].map(u16::from_be_bytes);
    Ok(Inputs { channels: raw.map(Channel::from_raw), reset: flags == FLAG_RESET })
}

/// Returns the CRC-16/IBM-3740 of `bytes` (polynomial `0x1021`, initial value `0xFFFF`).
#[must_use]
pub fn crc16(bytes: &[u8]) -> u16
{
    let mut crc = 0xFFFF;
    for &byte in bytes
    {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8
        {
            let carry = crc & 0x8000 != 0;
            crc <<= 1;
            if carry
            {
                crc ^= 0x1021;
            }
        }
    }
    crc
}
