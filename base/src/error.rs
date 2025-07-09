use thiserror::Error;

#[derive(Error, Debug)]
pub enum EngineError {
    #[error("out-of-sync: expected id <= {expected}, got {got}")]
    OutOfSync { expected: u64, got: u64 },
}
