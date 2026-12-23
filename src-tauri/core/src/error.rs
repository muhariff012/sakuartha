use serde::Serialize;
use std::fmt;

/// Galat yang dikirim ke frontend sebagai `{ code, message }`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AppError {
    pub code: &'static str,
    pub message: String,
}

pub type Result<T> = std::result::Result<T, AppError>;

impl AppError {
    fn new(code: &'static str, message: impl Into<String>) -> Self { AppError { code, message: message.into() } }
    pub fn validation(m: impl Into<String>) -> Self { Self::new("VALIDATION", m) }
    pub fn not_found(m: impl Into<String>) -> Self { Self::new("NOT_FOUND", m) }
    pub fn constraint(m: impl Into<String>) -> Self { Self::new("CONSTRAINT", m) }
    pub fn locked(m: impl Into<String>) -> Self { Self::new("LOCKED", m) }
    pub fn io(m: impl Into<String>) -> Self { Self::new("IO", m) }
    pub fn backup(m: impl Into<String>) -> Self { Self::new("BACKUP_INVALID", m) }
    pub fn internal(m: impl Into<String>) -> Self { Self::new("INTERNAL", m) }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}: {}", self.code, self.message) }
}
impl std::error::Error for AppError {}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        match &e {
            rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::ConstraintViolation => {
                AppError::constraint("Data ini melanggar aturan penyimpanan. Periksa isian lalu coba lagi.")
            }
            _ => AppError::internal(format!("Kesalahan penyimpanan: {e}")),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self { AppError::io(format!("Kesalahan berkas: {e}")) }
}
