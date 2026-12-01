use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;

use crate::board::Position;
use crate::error::StrategyError;
use crate::strategy::Strategy;

impl super::traits::PyWrapped for Py<PyAny> {
    type Language = super::traits::language::PythonForRust;
    type WrappedBy = PyStrategy;
}

impl super::traits::DunderRepr for PyStrategy {
    type Error = PyErr;

    fn repr_helper(&self) -> Result<String, Self::Error> {
        Python::attach(|py| {
            let obj = self.wrapped.bind(py);

            let repr_str = obj
                .call_method0(pyo3::intern!(py, "__repr__"))
                .and_then(|raw_value| raw_value.extract())?;

            Ok(repr_str)
        })
    }
}

// TODO: Use pyprotocol! macro once PyO3 releases 0.31

#[derive(Debug)]
pub struct PyStrategy {
    pub(crate) wrapped: Py<PyAny>, // TODO: this should not be public
}

impl Strategy for PyStrategy {
    fn next_move(&mut self) -> Result<Position, StrategyError> {
        Python::attach(|py| {
            let obj = self.wrapped.bind(py);

            /*
            obj.call_method0(pyo3::intern!(py, "next_move"))
                // .map_err(|_| StrategyError::OutOfMovesError { num_moves: 0 })
                .map_err(|py_err| StrategyError::from(py_err))
                .and_then(|raw_move| Ok(raw_move.extract::<usize>()?.try_into()?))
            */

            let the_move = obj
                .call_method0(pyo3::intern!(py, "next_move"))?
                .extract::<usize>()?
                .try_into()?;

            Ok(the_move)
        })
    }
}

impl<'a, 'py> FromPyObject<'a, 'py> for PyStrategy {
    type Error = PyErr;

    fn extract(strategy: Borrowed<'a, 'py, PyAny>) -> Result<Self, Self::Error> {
        let next_move_func = strategy.getattr("next_move")?;
        if !next_move_func.is_callable() {
            let class_name = strategy.get_type().name()?;
            return Err(PyTypeError::new_err(format!(
                "'{class_name}.next_move' is not callable"
            )));
        }

        let strategy = strategy.to_owned().unbind();
        Ok(PyStrategy::new(strategy))
    }
}

impl PyStrategy {
    pub fn new(strategy: Py<PyAny>) -> Self {
        Self { wrapped: strategy }
    }
}
