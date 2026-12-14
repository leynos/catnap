//! UI checks for the public error types.
//!
//! Two `trybuild` modes cover complementary guarantees. Pass fixtures compile
//! and run as external crates so they can observe formatted `Display` output,
//! which Rust only evaluates at runtime. Compile-fail fixtures snapshot the
//! compiler diagnostics that keep the public error enums non-exhaustive.

// trybuild starts nested Cargo builds that reload the development
// configuration from `.cargo/config.toml`. Under coverage they would repeat
// work that CI already gates: it runs these tests separately with
// `netsuke build test-ui` before its coverage step.
/// Compiles and runs every display fixture, pinning public error message text.
#[cfg_attr(
    coverage,
    ignore = "nested trybuild builds run separately with `netsuke build test-ui`"
)]
#[test]
fn public_error_display_output() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/*_display.rs");
}

/// Compiles the public runner contract from an external crate.
#[cfg_attr(
    coverage,
    ignore = "nested trybuild builds run separately with `netsuke build test-ui`"
)]
#[test]
fn public_runner_contract() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/runner_contract.rs");
}

/// Compiles every non-exhaustive fixture, pinning the public matching contract.
#[cfg_attr(
    coverage,
    ignore = "nested trybuild builds run separately with `netsuke build test-ui`"
)]
#[test]
fn public_error_non_exhaustive_matching() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/*_non_exhaustive.rs");
}
