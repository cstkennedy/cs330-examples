use pyo3::prelude::PyErr;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum PositionError {
    #[error("'{0}' is not between 0 and 10, exclusive")]
    ValueError(usize),
}

#[derive(Debug, Error, PartialEq)]
pub enum StrategyCreationError {
    #[error("None of '{0:?}' are between 0 and 10, exclusive")]
    NoValidPositions(Vec<usize>),

    #[error("One of '{0:?}' is not between 0 and 10, exclusive")]
    BatchValueError(Vec<usize>),
}

#[derive(Debug, Error, PartialEq)]
pub enum StrategyError {
    #[error("{:?}", .0)]
    PyCatchAllError(#[from] PyCatchAllError),

    #[error("{:?}", .0)]
    IOError(#[from] IOCatchAllError),

    #[error("{:?}", .0)]
    ParseError(#[from] std::num::ParseIntError),

    #[error("{:?}", .0)]
    PositionError(#[from] PositionError),

    #[error("Exhausted all prepared moves")]
    OutOfMovesError { num_moves: Option<usize> }, // Fixed
}

#[derive(Debug, Error)]
#[error(transparent)]
pub struct IOCatchAllError {
    wrapped: std::io::Error,
}

impl From<std::io::Error> for IOCatchAllError {
    fn from(err: std::io::Error) -> Self {
        IOCatchAllError { wrapped: err }
    }
}

impl From<std::io::Error> for StrategyError {
    fn from(err: std::io::Error) -> Self {
        err.into()
    }
}

impl PartialEq for IOCatchAllError {
    fn eq(&self, rhs: &Self) -> bool {
        false
    }
}

#[derive(Debug, Error)]
#[error(transparent)]
pub struct PyCatchAllError {
    wrapped: PyErr,
}

impl From<PyErr> for PyCatchAllError {
    fn from(py_err: PyErr) -> Self {
        PyCatchAllError { wrapped: py_err }
    }
}

impl From<PyErr> for StrategyError {
    fn from(py_err: PyErr) -> Self {
        py_err.into()
    }
}

impl PartialEq for PyCatchAllError {
    fn eq(&self, rhs: &Self) -> bool {
        false
    }
}

impl From<StrategyCreationError> for PyErr {
    fn from(error: StrategyCreationError) -> Self {
        pyo3::exceptions::PyValueError::new_err(error.to_string())
    }
}
