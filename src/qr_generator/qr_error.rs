use std::fmt;

#[derive(Debug, Clone)]
pub struct CapExceededError;

impl fmt::Display for CapExceededError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "qr max capacity exceeded")
    }
}
