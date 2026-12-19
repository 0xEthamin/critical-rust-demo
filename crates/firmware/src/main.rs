//! Runs the acceptance scenarios on the target and reports through the debugger.
#![no_std]
#![no_main]

use core::fmt::{self, Write};
use core::panic::PanicInfo;

use cortex_m_rt::entry;
use cortex_m_semihosting::debug::{EXIT_FAILURE, EXIT_SUCCESS, exit};
use cortex_m_semihosting::hio;
use scenarios::{SCENARIOS, run};

/// Runs the scenarios and ends the debug session with the verdict.
#[entry]
fn main() -> !
{
    let passed = run(SCENARIOS);
    let printed = print(passed);
    let status = if passed.is_ok() && printed.is_ok() { EXIT_SUCCESS } else { EXIT_FAILURE };
    loop
    {
        exit(status);
    }
}

/// Writes the verdict to the debug console.
///
/// # Errors
///
/// Returns [`fmt::Error`] when no debugger accepts the text.
fn print(passed: Result<usize, &str>) -> fmt::Result
{
    let mut console = hio::hstdout().map_err(|()| fmt::Error)?;
    match passed
    {
        Ok(count) => writeln!(console, "PASS: {count} scenarios on target"),
        Err(name) => writeln!(console, "FAIL: {name}"),
    }
}

/// Reports a panic as a failed run.
#[panic_handler]
fn panic(_: &PanicInfo) -> !
{
    loop
    {
        exit(EXIT_FAILURE);
    }
}
