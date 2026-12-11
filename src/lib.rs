//! false — always fails.
#![forbid(unsafe_code)]

/// Always fails; ignores all arguments.
pub fn run(_args: &[String]) -> i32 {
    1
}
