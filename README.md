# critical-rust-demo

An overpressure trip in Rust, with the tool chain of a critical project around it.

Three pressure sensors vote. When two of them demand a trip, the valve closes.
It stays closed until an operator releases and presses the reset button.

This is a demonstration. It is not certified and must not protect anything real.

## Where to start reading

1. `docs/requirements.md`: the seven requirements and the assumptions.
2. `crates/trip-core/src/interlock.rs`: the decision, about 80 lines.
3. `crates/trip-core/src/proofs.rs`: the same requirements, proved.
4. `.github/workflows/ci.yml`: one job per question.

## Layout

| Path | Role | Depends on |
|---|---|---|
| `crates/trip-core` | Product. `no_std`, no heap, no `unsafe` | nothing |
| `crates/scenarios` | Simulated bench and acceptance table | `trip-core` |
| `crates/firmware` | Runs the table on a Cortex-M33 | `scenarios`, `cortex-m-rt`, semihosting |
| `fuzz` | Fuzz target, separate workspace | `scenarios`, `libfuzzer-sys` |
| `xtask` | Style and traceability gates | nothing |

```text
SensorLink -> frame -> channel -> interlock -> ValveDriver
 (trait)      parse    2oo3 vote   latch         (trait)
```

The two traits are the only contact with hardware. Tests, proofs and the fuzzer
replace them with mocks.

## What each gate proves

| Question | Tool | Gate |
|---|---|---|
| Does it follow the rules? | `xtask style`, clippy pedantic | no finding |
| Is each requirement covered? | `xtask trace` | code, test and proof for each |
| Does it work? | unit and property tests | 100% lines |
| Do the tests catch bugs? | `cargo-mutants` | no survivor |
| Is it true for all inputs? | Kani | all proofs hold |
| Is it portable? | Miri on 32-bit and big-endian | no undefined behaviour |
| Does it work on the chip? | QEMU Cortex-M33 | same table as the host |
| Does it resist hostile input? | `cargo-fuzz` | no crash |
| Can we trust what we import? | `cargo-deny`, SHA pins, `zizmor` | no finding |
| Is the binary the one we built? | double build, provenance, SBOM | identical bytes |

## Commands

```sh
cargo test                        # fast loop
cargo xtask style                 # Allman, ASCII, comment prose
cargo xtask trace                 # prints the traceability matrix
cargo kani -p trip-core           # proofs, under a minute
cargo mutants -p trip-core        # mutation testing
cargo run --release -p firmware --target thumbv8m.main-none-eabihf   # needs QEMU
cargo +nightly-2026-12-16 fuzz run link
```

`ci.yml` gives the pinned version of each tool.

## Release

Set the version in `Cargo.toml`, then push the matching tag, for example `v0.1.0`.
To check a downloaded binary:

```sh
gh attestation verify firmware.elf --repo OWNER/REPO
```

GitHub offers attestations on public repositories. A private repository needs
GitHub Enterprise Cloud.

## Known limits

- QEMU models the instructions, not the timing or the electronics. A product
  also needs tests on the real board and a worst-case execution time.
- No gate bounds the stack.
- The compiler comes from the Rust project. A certified product needs a
  qualified one, such as Ferrocene.
- Kani checks the source semantics, and it relies on its own correctness.
- The traceability gate checks that the links exist. A reviewer judges whether
  the test matches the requirement.
