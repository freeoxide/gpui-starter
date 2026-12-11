use std::fmt;

#[derive(Debug)]
pub struct GenError {
    pub code: i32,
    pub message: String,
}

pub type GenResult<T> = Result<T, GenError>;

impl GenError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(2, message)
    }
    pub fn resolution(message: impl Into<String>) -> Self {
        Self::new(2, message)
    }
    pub fn blocked(message: impl Into<String>) -> Self {
        Self::new(3, message)
    }
    pub fn io(message: impl Into<String>) -> Self {
        Self::new(1, message)
    }
}

impl fmt::Display for GenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for GenError {}

impl From<std::io::Error> for GenError {
    fn from(value: std::io::Error) -> Self {
        Self::io(value.to_string())
    }
}

impl From<serde_json::Error> for GenError {
    fn from(value: serde_json::Error) -> Self {
        Self::usage(value.to_string())
    }
}

impl From<toml::de::Error> for GenError {
    fn from(value: toml::de::Error) -> Self {
        Self::usage(value.to_string())
    }
}

impl From<toml::ser::Error> for GenError {
    fn from(value: toml::ser::Error) -> Self {
        Self::usage(value.to_string())
    }
}

impl From<serde_yaml::Error> for GenError {
    fn from(value: serde_yaml::Error) -> Self {
        Self::usage(value.to_string())
    }
}
