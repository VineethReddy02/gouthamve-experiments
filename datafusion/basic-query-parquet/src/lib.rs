// Library for Parquet and Vortex data format utilities

pub mod error {
    use thiserror::Error;

    #[derive(Error, Debug)]
    pub enum ConversionError {
        #[error("Failed to read Parquet file: {0}")]
        ParquetRead(#[from] parquet::errors::ParquetError),

        #[error("Failed to convert Arrow to Vortex: {0}")]
        VortexConversion(String),

        #[error("Failed to write Vortex file: {0}")]
        VortexWrite(String),

        #[error("I/O error: {0}")]
        Io(#[from] std::io::Error),
    }

    pub type Result<T> = std::result::Result<T, ConversionError>;
}

pub use error::{ConversionError, Result};
